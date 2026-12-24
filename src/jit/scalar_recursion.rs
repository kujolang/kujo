//! A closed integer expression may recurse without VM stack or object roots.
//! The outer direct-argument frame owns the context. Each inner call consumes
//! one unit of the same depth budget and returns (payload, failure) in registers.
//! Measured and cancellable invocations keep the instrumented generic frames.
use super::*;
use cranelift::codegen::isa::CallConv;
use cranelift::prelude::Value as Reg;

mod precompiled;
pub(super) use precompiled::{plan, run, Plan};

#[derive(Clone, Copy)]
enum Step {
    Argument,
    Second,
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
    if !(1..=2).contains(&chunk.params.len())
        || chunk.params.iter().any(|param| param == name)
        || !chunk.local_names.starts_with(&chunk.params)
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
            LoadLocal(1) if chunk.params.len() == 2 => {
                depth += 1;
                Step::Second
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
                if target == name
                    && depth >= chunk.params.len()
                    && matches!(code.get(pc + 1), Some(Call(n)) if *n == chunk.params.len()) =>
            {
                pc += 1;
                calls += 1;
                depth -= chunk.params.len() - 1;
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
        if chunk.params.len() != 1 {
            return Ok(None);
        }
        let Some(steps) = analyze(chunk, name) else { return Ok(None) };
        Self::lower(module, chunk, name, &steps, false).map(Some)
    }

    fn lower(
        module: &mut JITModule,
        chunk: &BytecodeChunk,
        name: &str,
        steps: &[Step],
        standalone: bool,
    ) -> Result<Self, String> {
        let mut sig = module.make_signature();
        sig.params.extend([AbiParam::new(types::I64); 2]);
        sig.returns.push(AbiParam::new(types::I64));
        sig.call_conv = CallConv::Fast;
        if !standalone || chunk.params.len() == 2 {
            sig.params.push(AbiParam::new(types::I64));
        }
        sig.returns.push(AbiParam::new(types::I64));
        let body = module
            .declare_function(
                &format!("kujo_scalar_{}_{}", chunk.code_identity(), u8::from(standalone)),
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

            let error = if standalone {
                None
            } else {
                Some(JitCompiler::declare_arithmetic_error(module, &mut b)?)
            };
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let offset = usize::from(!standalone);
            let ctx = (!standalone).then(|| b.block_params(entry)[0]);
            let arg = b.block_params(entry)[offset];
            let second = (chunk.params.len() == 2).then(|| b.block_params(entry)[offset + 1]);
            let remaining = b.block_params(entry)[offset + chunk.params.len()];
            let zero = b.ins().iconst(types::I64, 0);
            let one = b.ins().iconst(types::I64, 1);
            let failed = b.create_block();
            let exhausted = b.create_block();
            let start = b.create_block();
            let enough = b.ins().icmp_imm(IntCC::SignedGreaterThan, remaining, 0);
            b.ins().brif(enough, start, &[], exhausted, &[]);
            b.switch_to_block(exhausted);
            b.set_cold_block(exhausted);
            if let Some(ctx) = ctx {
                let exhausted_budget = b.ins().iconst(types::I64, -1);
                b.ins().store(
                    MemFlags::new(),
                    exhausted_budget,
                    ctx,
                    std::mem::offset_of!(VMContext, scalar_budget) as i32,
                );
            }
            b.ins().jump(failed, &[]);
            b.switch_to_block(failed);
            b.set_cold_block(failed);
            b.ins().return_(&[zero, one]);
            b.switch_to_block(start);
            Expression { steps, this, error, ctx, exhausted, failed, zero }
                .emit(&mut b, arg, second, remaining, None, 0);
            b.seal_all_blocks();
            b.finalize();
        }
        if let Ok(level) = std::env::var("DEBUG_JIT_IR") {
            context.set_disasm(level == "asm");
            eprintln!("JIT IR for '{name}' (integer recursion):\n{}", context.func.display());
        }
        module.define_function(body, &mut context).map_err(|e| e.to_string())?;
        print_machine_code(&context, name);
        Ok(Self { body })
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

// An unsigned offset in 0..=1 recognizes exactly two consecutive
// signed inputs. The offset is compiler-internal, never guest arithmetic.
// Keep the general equality pair for nonadjacent keys (including MIN/MAX).
fn literal_pair(
    b: &mut FunctionBuilder,
    input: Reg,
    a: i64,
    x: i64,
    other: i64,
    y: i64,
) -> (Reg, Reg) {
    if a.abs_diff(other) == 1 {
        let (low, first, last) = if a < other { (a, x, y) } else { (other, y, x) };
        let offset = b.ins().iadd_imm(input, low.wrapping_neg());
        let matched = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, offset, 1);
        // Only matched offsets reach the join. Equal or consecutive
        // results need no select. No off-range value can be observed.
        let result = match last.wrapping_sub(first) {
            0 => b.ins().iconst(types::I64, first),
            1 => b.ins().iadd_imm(offset, first),
            -1 => {
                let base = b.ins().iconst(types::I64, first);
                b.ins().isub(base, offset)
            }
            _ => {
                let nonzero = b.ins().icmp_imm(IntCC::NotEqual, offset, 0);
                let first = b.ins().iconst(types::I64, first);
                let last = b.ins().iconst(types::I64, last);
                b.ins().select(nonzero, last, first)
            }
        };
        return (matched, result);
    }
    let matches = b.ins().icmp_imm(IntCC::Equal, input, a);
    let other_match = b.ins().icmp_imm(IntCC::Equal, input, other);
    let first = b.ins().iconst(types::I64, x);
    let last = b.ins().iconst(types::I64, y);
    (b.ins().bor(matches, other_match), b.ins().select(matches, first, last))
}

struct Expression<'a> {
    steps: &'a [Step],
    this: FuncRef,
    error: Option<FuncRef>,
    ctx: Option<Reg>,
    exhausted: Block,
    failed: Block,
    zero: Reg,
}

impl Expression<'_> {
    fn emit(
        &self,
        b: &mut FunctionBuilder,
        arg: Reg,
        second: Option<Reg>,
        remaining: Reg,
        join_exit: Option<Block>,
        level: usize,
    ) {
        let Self { steps, this, error, ctx, exhausted, failed, zero } = *self;
        let next = b.ins().iadd_imm(remaining, -1);
        let mut stack: Vec<Reg> = Vec::new();
        let mut otherwise = None;
        // Inline only an inexpensive, side-effect-free first return in
        // branching recursion. Single-call chains rarely hit a leaf.
        let leaf = match steps {
            [Step::Argument, Step::Constant(limit), Step::Branch(cc), result @ (Step::Argument | Step::Second | Step::Constant(_)), Step::Return, ..]
                if steps.iter().filter(|s| matches!(s, Step::Recur)).count() > 1 =>
            {
                Some((*limit, *cc, *result))
            }
            _ => None,
        };
        // Two disjoint literal returns can share a child selection.
        // Keep ordered tests for other predicates and nonliteral arms.
        let pair = match steps {
            [Step::Argument, Step::Constant(a), Step::Branch(IntCC::Equal), Step::Constant(x), Step::Return, Step::Argument, Step::Constant(b), Step::Branch(IntCC::Equal), Step::Constant(y), Step::Return, ..]
                if ctx.is_none() && leaf.is_some() && a != b =>
            {
                Some((*b, *x, *y))
            }
            _ => None,
        };
        let prefix = if pair.is_some() { 10 } else { 5 };
        // The complete terminal prefix dominates every child of this
        // straight-line expression. Check its shared depth budget once
        // at the first call, after evaluating that argument. No sibling
        // can consume depth while a previous call is still active.
        let straight =
            leaf.is_some() && !steps[prefix..].iter().any(|s| matches!(s, Step::Branch(_)));
        let mut checked = false;
        // At most two extra levels for small two-way expression trees. The
        // caller selects the terminal result before entering a nested body.
        let expand = ctx.is_none()
            && level < 2
            && straight
            && steps.len() - prefix <= 19
            && steps.iter().filter(|s| matches!(s, Step::Recur)).count() == 2;
        for (pc, &step) in
            steps.iter().enumerate().skip(if join_exit.is_some() { prefix } else { 0 })
        {
            match step {
                Step::Argument => stack.push(arg),
                Step::Second => stack.push(second.unwrap()),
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
                    let other = second.map(|_| stack.pop().unwrap());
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
                        let (matches, value) =
                            if let Some((second, first_result, second_result)) = pair {
                                literal_pair(b, input, limit, first_result, second, second_result)
                            } else {
                                let matches = b.ins().icmp_imm(cc, input, limit);
                                let value = match result {
                                    Step::Constant(n) => b.ins().iconst(types::I64, n),
                                    Step::Second => other.unwrap(),
                                    _ => input,
                                };
                                (matches, value)
                            };
                        let skip = if straight {
                            matches
                        } else {
                            let enough = b.ins().icmp_imm(IntCC::SignedGreaterThan, next, 0);
                            b.ins().band(enough, matches)
                        };
                        let join = b.create_block();
                        b.append_block_param(join, types::I64);
                        let recurse = b.create_block();
                        b.ins().brif(skip, join, &[value], recurse, &[]);
                        b.switch_to_block(recurse);
                        join
                    });
                    if expand {
                        let done = join.expect("inlined child has a guarded base case");
                        self.emit(b, input, other, next, Some(done), level + 1);
                        b.switch_to_block(done);
                        stack.push(b.block_params(done)[0]);
                        continue;
                    }
                    let call = match ctx {
                        Some(ctx) => b.ins().call(this, &[ctx, input, next]),
                        None => {
                            if let Some(other) = other {
                                b.ins().call(this, &[input, other, next])
                            } else {
                                b.ins().call(this, &[input, next])
                            }
                        }
                    };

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
                    if let (Some(ctx), Some(error)) = (ctx, error) {
                        let opcode = b.ins().iconst(types::I64, op);
                        b.ins().call(error, &[ctx, opcode, left, right]);
                    }
                    b.ins().jump(failed, &[]);
                    b.switch_to_block(ok);
                    stack.push(result);
                }
                Step::Return => {
                    let result = stack.pop().unwrap();
                    if let Some(done) = join_exit {
                        b.ins().jump(done, &[result]);
                    } else {
                        b.ins().return_(&[result, zero]);
                    }
                    if let Some(block) = otherwise.take() {
                        b.switch_to_block(block);
                    }
                }
            }
        }
    }
}

// A private wrapper bridges the target C ABI to the two-result Fast ABI.
// The worker takes no VM pointer. A failed checked operation returns only
// a status, so the VM can reconstruct the actual error and stack itself.
type Globals = std::sync::Mutex<crate::interpreter::Environment>;

pub(super) fn same_binding(chunk: &BytecodeChunk, globals: &Globals) -> bool {
    let Some(name) = chunk.name.as_ref() else { return false };
    let Ok(env) = globals.lock() else { return false };
    !env.has_live_capture()
        && !env.pending_visible(name)
        && matches!(env.scopes.first().and_then(|scope|scope.get(name)),
        Some(Value::BytecodeFunction{chunk: current, captured,..}) if captured.is_empty() && current.code_identity()==chunk.code_identity())
        && !env.scopes.iter().skip(1).any(|scope| scope.contains_key(name))
}

// Both the Rust worker and generated worker require a pure, closed body.
// A separate live binding check is mandatory on every dispatch.
fn private_steps(chunk: &BytecodeChunk, name: &str) -> Option<Vec<Step>> {
    if chunk.call_metadata().has_loop
        || name.contains('.')
        || chunk.call_metadata().requires_closure_vm
        || !chunk.exception_handlers.is_empty()
        || chunk.parameter_bindings().len() != chunk.params.len()
        || chunk.parameter_bindings().iter().enumerate().any(|(i, b)| *b != (Some(i), false))
    {
        return None;
    }
    analyze(chunk, name)
}

impl JitCompiler {
    fn recursive_entry(
        &mut self,
        chunk: &BytecodeChunk,
        name: &str,
        steps: &[Step],
    ) -> Result<CompiledFnWithArg, String> {
        let worker = Worker::lower(&mut self.module, chunk, name, steps, true)?;
        let mut context = self.module.make_context();
        let mut sig = self.module.make_signature();
        sig.params.extend([AbiParam::new(types::I64); 2]);
        sig.returns.push(AbiParam::new(types::I64));
        let symbol = format!("kujo_private_recursion_{}", chunk.code_identity());
        let entry = self
            .module
            .declare_function(&symbol, Linkage::Local, &sig)
            .map_err(|e| e.to_string())?;
        context.func.signature = sig;
        let mut fc = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut fc);
        let body = self.module.declare_func_in_func(worker.body, b.func);
        let block = b.create_block();
        b.append_block_params_for_function_params(block);
        b.switch_to_block(block);
        let ctx = b.block_params(block)[0];
        let arg = b.block_params(block)[1];
        let offset = std::mem::offset_of!(VMContext, scalar_budget) as i32;
        let depth = b.ins().load(types::I64, MemFlags::new(), ctx, offset);
        let call = if chunk.params.len() == 2 {
            // The owned boundary resets return slots before invoking this wrapper.
            let other = b.ins().load(
                types::I64,
                MemFlags::new(),
                ctx,
                std::mem::offset_of!(VMContext, scalar_second) as i32,
            );
            b.ins().call(body, &[arg, other, depth])
        } else {
            b.ins().call(body, &[arg, depth])
        };
        let result = b.inst_results(call)[0];
        let failed = b.inst_results(call)[1];
        b.ins().store(MemFlags::new(), failed, ctx, offset);
        b.ins().return_(&[result]);
        b.seal_all_blocks();
        b.finalize();
        self.module.define_function(entry, &mut context).map_err(|e| e.to_string())?;
        print_machine_code(&context, &symbol);
        self.module.finalize_definitions().map_err(|e| e.to_string())?;
        Ok(CompiledFnWithArg { code: self.module.get_finalized_function(entry), owner: self.id })
    }

    pub(crate) fn compile_private_recursion(
        &mut self,
        chunk: &BytecodeChunk,
        globals: &Globals,
    ) -> bool {
        let Some(name) = chunk.name.as_deref() else { return false };
        if self.cancellation_checks || self.recursive_entries.contains_key(&chunk.code_identity()) {
            return false;
        }
        let Some(steps) = private_steps(chunk, name) else { return false };
        if !same_binding(chunk, globals) || !self.admission.reserve(chunk.instructions.len()) {
            return false;
        }
        match self.recursive_entry(chunk, name, &steps) {
            Ok(entry) => {
                self.recursive_entries.insert(chunk.code_identity(), entry);
                if std::env::var_os("DEBUG_JIT").is_some() {
                    eprintln!("JIT: Successfully compiled function '{name}' (private recursion, VM fallback)");
                }
                true
            }
            Err(e) => {
                if std::env::var_os("DEBUG_JIT").is_some() {
                    eprintln!("JIT: declined private recursion: {e}");
                }
                false
            }
        }
    }

    pub(crate) fn run_private_recursion(
        &mut self,
        chunk: &BytecodeChunk,
        args: &[Value],
        globals: &Globals,
        depth: usize,
    ) -> Option<i64> {
        if args.len() != chunk.params.len() {
            return None;
        }
        let (arg, other) = match args {
            [Value::Int(a)] => (a, 0),
            [Value::Int(a), Value::Int(b)] => (a, *b),
            _ => return None,
        };
        let entry = *self.recursive_entries.get(&chunk.code_identity())?;
        if depth == 0 || !same_binding(chunk, globals) {
            return None;
        }
        let mut stack = Vec::new();
        let mut locals = HashMap::new();
        let mut values = HashMap::new();
        let mut ctx = VMContext::new(Some(&mut stack), Some(&mut locals), Some(&mut values));
        ctx.scalar_budget = depth as i64;
        ctx.scalar_second = other;
        let value = invoke_compiled_fn_with_arg(entry, &mut ctx, *arg);
        if ctx.scalar_budget == 0 && ctx.runtime_error.is_none() {
            return Some(value);
        }
        // Disable selection before retrying the original call. No generated
        // code is freed and no child repeats the speculative failure.
        self.recursive_entries.remove(&chunk.code_identity());
        if std::env::var_os("DEBUG_JIT").is_some() {
            eprintln!("JIT: private recursion declined, retrying in VM");
        }
        None
    }
}
