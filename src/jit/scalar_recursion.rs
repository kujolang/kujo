//! A closed integer expression may recurse without VM stack or object roots.
//! The outer direct-argument frame owns the context. Each inner call consumes
//! one unit of the same depth budget and returns (payload, failure) in registers.
//! Measured and cancellable invocations keep the instrumented generic frames.
use super::*;
use cranelift::codegen::isa::CallConv;
use cranelift::prelude::Value as Reg;

#[derive(Clone, Copy)]
enum Step {
    Argument,
    Constant(i64),
    Add,
    Sub,
    Mul,
    Recur,
    Branch(IntCC),
    Return,
}

// Recognize a sequence of early returns followed by a terminal expression.
// Accept only single-entry arms and empty stacks at joins. In particular,
// a name load is legal only as the immediate callee of an existing direct
// self call. No values can escape, alias, change kind or observe a frame.
fn analyze(chunk: &BytecodeChunk, name: &str) -> Option<Vec<Step>> {
    use OpCode::*;
    if chunk.params.len() != 1
        || chunk.params[0] == name
        || chunk.local_names.first() != chunk.params.first()
        || chunk.name.as_deref() != Some(name)
        || chunk.lexical_self.is_some()
        || chunk.is_generator
        || chunk.is_async
        || !chunk.upvalues.is_empty()
        || chunk.instructions.len() > 128
    {
        return None;
    }
    let code = chunk.instructions.strip_suffix(&[ReturnNone]).unwrap_or(&chunk.instructions);
    let mut steps = Vec::new();
    let mut pc = 0;
    let mut depth = 0usize;
    let mut otherwise = None;
    let mut calls = 0;
    while let Some(op) = code.get(pc) {
        let step = match op {
            LoadLocal(0) => {
                depth += 1;
                Step::Argument
            }
            LoadConst(index) => {
                let Constant::Int(value) = chunk.constants.get(*index)? else { return None };
                depth += 1;
                Step::Constant(*value)
            }
            Add | Sub | Mul if depth >= 2 => {
                depth -= 1;
                match op {
                    Add => Step::Add,
                    Sub => Step::Sub,
                    _ => Step::Mul,
                }
            }
            LoadVar(target)
                if target == name && depth > 0 && matches!(code.get(pc + 1), Some(Call(1))) =>
            {
                pc += 1;
                calls += 1;
                Step::Recur
            }
            LessThan | LessEqual | GreaterThan | GreaterEqual | Equal | NotEqual
                if depth == 2 && otherwise.is_none() =>
            {
                let JumpIfFalse(dest) = code.get(pc + 1)? else { return None };
                if *dest <= pc + 3
                    || !matches!(code.get(*dest), Some(Pop))
                    || !matches!(code.get(pc + 2), Some(Pop))
                {
                    return None;
                }
                otherwise = Some(*dest);
                pc += 2;
                depth = 0;
                Step::Branch(match op {
                    LessThan => IntCC::SignedLessThan,
                    LessEqual => IntCC::SignedLessThanOrEqual,
                    GreaterThan => IntCC::SignedGreaterThan,
                    GreaterEqual => IntCC::SignedGreaterThanOrEqual,
                    Equal => IntCC::Equal,
                    _ => IntCC::NotEqual,
                })
            }
            Return if depth == 1 => {
                depth = 0;
                if let Some(dest) = otherwise.take() {
                    // An if without else still emits an unreachable jump after
                    // its returning arm. Accept only the canonical skip target.
                    if dest == pc + 2
                        && matches!(code.get(pc + 1), Some(Jump(end)) if *end == dest + 1)
                    {
                        pc += 1;
                    }
                    if dest != pc + 1 {
                        return None;
                    }
                    pc += 1;
                } else if pc + 1 != code.len() {
                    return None;
                }
                Step::Return
            }
            _ => return None,
        };
        steps.push(step);
        pc += 1;
    }
    (calls > 0 && otherwise.is_none() && matches!(steps.last(), Some(Step::Return)))
        .then_some(steps)
}

fn nonoverflowing_sub(bound: i64, cc: IntCC, delta: i64) -> bool {
    let range = match cc {
        IntCC::SignedLessThan => bound..=i64::MAX,
        IntCC::SignedLessThanOrEqual => bound.saturating_add(1)..=i64::MAX,
        IntCC::SignedGreaterThan => i64::MIN..=bound,
        IntCC::SignedGreaterThanOrEqual => i64::MIN..=bound.saturating_sub(1),
        _ => return false,
    };
    range.start().checked_sub(delta).is_some() && range.end().checked_sub(delta).is_some()
}

#[test]
fn fallthrough_bound_must_protect_both_endpoints() {
    use IntCC::*;
    assert!(nonoverflowing_sub(0, SignedLessThan, 12));
    assert!(!nonoverflowing_sub(i64::MIN + 1, SignedLessThan, 2));
    assert!(!nonoverflowing_sub(0, SignedLessThan, -1));
    assert!(nonoverflowing_sub(i64::MIN, SignedLessThanOrEqual, 1));
    assert!(!nonoverflowing_sub(i64::MAX, SignedGreaterThan, -1));
    assert!(nonoverflowing_sub(i64::MAX, SignedGreaterThanOrEqual, -1));
    assert!(!nonoverflowing_sub(5, Equal, 1));
}

pub(super) struct Worker {
    body: FuncId,
}

impl Worker {
    pub(super) fn compile(
        module: &mut JITModule,
        chunk: &BytecodeChunk,
        name: &str,
    ) -> Result<Option<Self>, String> {
        let Some(steps) = analyze(chunk, name) else { return Ok(None) };
        let mut sig = module.make_signature();
        sig.params.extend([AbiParam::new(types::I64); 2]);
        sig.returns.push(AbiParam::new(types::I64));
        sig.call_conv = CallConv::Fast;
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        let body = module
            .declare_function(
                &format!("kujo_scalar_{}", chunk.code_identity()),
                Linkage::Local,
                &sig,
            )
            .map_err(|e| e.to_string())?;
        let mut context = module.make_context();
        context.func.signature = sig;
        {
            let mut fc = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut fc);
            let this = module.declare_func_in_func(body, b.func);

            let error = JitCompiler::declare_arithmetic_error(module, &mut b)?;
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let ctx = b.block_params(entry)[0];
            let arg = b.block_params(entry)[1];
            let remaining = b.block_params(entry)[2];
            let zero = b.ins().iconst(types::I64, 0);
            let one = b.ins().iconst(types::I64, 1);
            let failed = b.create_block();
            let exhausted = b.create_block();
            let start = b.create_block();
            let enough = b.ins().icmp_imm(IntCC::SignedGreaterThan, remaining, 0);
            b.ins().brif(enough, start, &[], exhausted, &[]);
            b.switch_to_block(exhausted);
            b.set_cold_block(exhausted);
            let exhausted_budget = b.ins().iconst(types::I64, -1);
            b.ins().store(
                MemFlags::new(),
                exhausted_budget,
                ctx,
                std::mem::offset_of!(VMContext, scalar_budget) as i32,
            );
            b.ins().jump(failed, &[]);
            b.switch_to_block(failed);
            b.set_cold_block(failed);
            b.ins().return_(&[zero, one]);
            b.switch_to_block(start);
            let next = b.ins().iadd_imm(remaining, -1);
            let mut stack: Vec<Reg> = Vec::new();
            let mut otherwise = None;
            // Inline only an inexpensive, side-effect-free first return in
            // branching recursion. Single-call chains rarely hit a leaf.
            let leaf = match steps.as_slice() {
                [Step::Argument, Step::Constant(limit), Step::Branch(cc), result @ (Step::Argument | Step::Constant(_)), Step::Return, ..]
                    if steps.iter().filter(|s| matches!(s, Step::Recur)).count() > 1 =>
                {
                    Some((*limit, *cc, *result))
                }
                _ => None,
            };
            // A single terminal guard dominates every child of this
            // straight-line expression. Check its shared depth budget once
            // at the first call, after evaluating that argument. No sibling
            // can consume depth while a previous call is still active.
            let straight =
                leaf.is_some() && !steps[5..].iter().any(|s| matches!(s, Step::Branch(_)));
            let mut checked = false;
            for (pc, &step) in steps.iter().enumerate() {
                match step {
                    Step::Argument => stack.push(arg),
                    Step::Constant(n) => stack.push(b.ins().iconst(types::I64, n)),
                    Step::Branch(cc) => {
                        let right = stack.pop().unwrap();
                        let left = stack.pop().unwrap();
                        let cond = b.ins().icmp(cc, left, right);
                        let yes = b.create_block();
                        let no = b.create_block();
                        b.ins().brif(cond, yes, &[], no, &[]);
                        b.switch_to_block(yes);
                        otherwise = Some(no);
                    }
                    Step::Recur => {
                        let input = stack.pop().unwrap();
                        if straight && !checked {
                            let enough = b.ins().icmp_imm(IntCC::SignedGreaterThan, next, 0);
                            let ok = b.create_block();
                            b.ins().brif(enough, ok, &[], exhausted, &[]);
                            b.switch_to_block(ok);
                            checked = true;
                        }
                        let join = leaf.map(|(limit, cc, result)| {
                            // Even a terminal child consumes one logical frame.
                            // Exhaustion must reach the normal error path.
                            let matches = b.ins().icmp_imm(cc, input, limit);
                            let skip = if straight {
                                matches
                            } else {
                                let enough = b.ins().icmp_imm(IntCC::SignedGreaterThan, next, 0);
                                b.ins().band(enough, matches)
                            };
                            let value = match result {
                                Step::Constant(n) => b.ins().iconst(types::I64, n),
                                _ => input,
                            };
                            let join = b.create_block();
                            b.append_block_param(join, types::I64);
                            let recurse = b.create_block();
                            b.ins().brif(skip, join, &[value], recurse, &[]);
                            b.switch_to_block(recurse);
                            join
                        });
                        let call = b.ins().call(this, &[ctx, input, next]);

                        let value = b.inst_results(call)[0];
                        let status = b.inst_results(call)[1];
                        let resume = b.create_block();
                        b.ins().brif(status, failed, &[], resume, &[]);
                        b.switch_to_block(resume);
                        if let Some(join) = join {
                            b.ins().jump(join, &[value]);
                            b.switch_to_block(join);
                            stack.push(b.block_params(join)[0]);
                        } else {
                            stack.push(value);
                        }
                    }
                    Step::Add | Step::Sub | Step::Mul => {
                        let right = stack.pop().unwrap();
                        let left = stack.pop().unwrap();
                        // A direct argument and literal in the fallthrough
                        // arm inherit the inverse of the terminal comparison.
                        if pc >= 7 && matches!(step, Step::Sub) {
                            if let (Some((bound, cc, _)), [Step::Argument, Step::Constant(delta)]) =
                                (leaf, &steps[pc - 2..pc])
                            {
                                if nonoverflowing_sub(bound, cc, *delta) {
                                    stack.push(b.ins().isub(left, right));
                                    continue;
                                }
                            }
                        }
                        let ((result, overflow), op) = match step {
                            Step::Add => (b.ins().sadd_overflow(left, right), 0),
                            Step::Sub => (b.ins().ssub_overflow(left, right), 1),
                            _ => (b.ins().smul_overflow(left, right), 2),
                        };
                        let bad = b.create_block();
                        let ok = b.create_block();
                        b.ins().brif(overflow, bad, &[], ok, &[]);
                        b.switch_to_block(bad);
                        b.set_cold_block(bad);
                        let opcode = b.ins().iconst(types::I64, op);
                        b.ins().call(error, &[ctx, opcode, left, right]);
                        b.ins().jump(failed, &[]);
                        b.switch_to_block(ok);
                        stack.push(result);
                    }
                    Step::Return => {
                        b.ins().return_(&[stack.pop().unwrap(), zero]);
                        if let Some(block) = otherwise.take() {
                            b.switch_to_block(block);
                        }
                    }
                }
            }
            b.seal_all_blocks();
            b.finalize();
        }
        if let Ok(level) = std::env::var("DEBUG_JIT_IR") {
            context.set_disasm(level == "asm");
            eprintln!("JIT IR for '{name}' (integer recursion):\n{}", context.func.display());
        }
        module.define_function(body, &mut context).map_err(|e| e.to_string())?;
        print_machine_code(&context, name);
        Ok(Some(Self { body }))
    }

    pub(super) fn dispatch(
        &self,
        module: &mut JITModule,
        b: &mut FunctionBuilder,
        translator: &BytecodeTranslator,
        entry: Block,
        ctx: Reg,
        arg: Reg,
    ) -> Block {
        let body = module.declare_func_in_func(self.body, b.func);
        let fast = b.create_block();
        let generic = b.create_block();
        let zero = b.ins().iconst(types::I64, 0);
        let depth = b.ins().load(
            types::I64,
            MemFlags::new(),
            ctx,
            std::mem::offset_of!(VMContext, scalar_budget) as i32,
        );
        b.ins().brif(depth, fast, &[], generic, &[]);
        b.seal_block(entry);
        b.switch_to_block(fast);
        b.seal_block(fast);
        let call = b.ins().call(body, &[ctx, arg, depth]);
        let result = b.inst_results(call)[0];
        let status = b.inst_results(call)[1];
        let failure = b.create_block();
        let success = b.create_block();
        b.ins().brif(status, failure, &[], success, &[]);
        b.switch_to_block(failure);
        b.seal_block(failure);
        b.set_cold_block(failure);
        translator.emit_return(b, zero);
        b.switch_to_block(success);
        b.seal_block(success);
        b.ins().call(translator.scalar_return_func.unwrap(), &[ctx, result, zero]);
        translator.emit_return(b, result);
        b.switch_to_block(generic);
        generic
    }
}
