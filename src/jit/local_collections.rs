//! Scalar replacement for closed, single-loop functions. All state is private
//! until the terminal integer return. A failed guard can therefore restart the
//! generic entry without replaying an effect or restoring a VM stack window.
mod cyclic;
pub(super) use cyclic::{plan, run, Plan};

use super::*;
use cranelift::prelude::Value as Reg;

#[derive(Clone)]
enum Item<'a> {
    Int(Reg, Option<i64>),
    // Selector and finite set of immutable UTF-8 alternatives. Selectors are
    // always bounds checked at the original array access.
    Text(Reg, Vec<&'a str>),
    Parts(Reg, Vec<&'a str>, &'a str),
    Strings(Vec<&'a str>),
    Vector(StackSlot, usize),
    Map(StackSlot, Vec<&'a str>),
    JsonLength(Reg),
    Predicate(Reg),
}

impl<'a> Item<'a> {
    fn int(&self) -> Option<Reg> {
        match self {
            Self::Int(x, _) => Some(*x),
            _ => None,
        }
    }
    fn literal(&self) -> Option<&'a str> {
        match self {
            Self::Text(_, t) if t.len() == 1 => Some(t[0]),
            _ => None,
        }
    }
}

// A compact JSON integer has one decimal digit for zero, no leading zeroes,
// and an optional sign. unsigned_abs handles i64::MIN without overflow.
pub(super) extern "C" fn decimal_width(x: i64) -> i64 {
    // At the lower bound of a bit-length bucket, 1233/4096 gives
    // floor(log10(2^bit)) for every bit in 0..=63. A bucket crosses
    // at most one decimal boundary, so a single comparison suffices.
    const NEXT: [u64; 19] = {
        let mut powers = [10; 19];
        let mut i = 1;
        while i < powers.len() {
            powers[i] = powers[i - 1] * 10;
            i += 1;
        }
        powers
    };
    let abs = x.unsigned_abs();
    let bit = (abs | 1).ilog2();
    let lower = (bit * 1233) >> 12;
    i64::from(lower) + 1 + i64::from(abs >= NEXT[lower as usize]) + i64::from(x < 0)
}

fn guard(b: &mut FunctionBuilder, failure: Block, bad: Reg) {
    let ok = b.create_block();
    b.ins().brif(bad, failure, &[], ok, &[]);
    b.switch_to_block(ok);
}

fn choose(b: &mut FunctionBuilder, index: Reg, values: impl Iterator<Item = i64>) -> Option<Reg> {
    let mut options = values.enumerate();
    let mut result = b.ins().iconst(types::I64, options.next()?.1);
    for (i, value) in options {
        let matched = b.ins().icmp_imm(IntCC::Equal, index, i as i64);
        let val = b.ins().iconst(types::I64, value);
        result = b.ins().select(matched, val, result);
    }
    Some(result)
}

// A bound belongs to exactly one SSA value. Rebinding an integer produces a
// different register. Separate checks remain for other indices and lengths.
#[derive(Default)]
struct IndexBound(Option<(Reg, u64)>);

impl IndexBound {
    fn nonnegative(reg: Reg) -> Self {
        Self(Some((reg, 1u64 << 63)))
    }

    fn end(&self, reg: Reg) -> Option<u64> {
        self.0.filter(|(value, _)| *value == reg).map(|(_, end)| end)
    }
    fn check(&mut self, b: &mut FunctionBuilder, failure: Block, index: Reg, len: usize) {
        if self.end(index).is_some_and(|end| end <= len as u64) {
            return;
        }
        // A negative index also takes the generic path, including any language
        // normalization and exact out-of-range diagnostics.
        let bad = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, index, len as i64);
        guard(b, failure, bad);
        self.0 = Some((index, len as u64));
    }
}

fn address(
    b: &mut FunctionBuilder,
    failure: Block,
    container: &Item,
    key: Item,
    bound: &mut IndexBound,
) -> Option<Reg> {
    let (slot, i) = match container {
        Item::Vector(slot, len) => {
            let i = key.int()?;
            bound.check(b, failure, i, *len);
            (*slot, i)
        }
        Item::Map(slot, keys) => {
            let Item::Text(index, domain) = key else { return None };
            // A checked selector already indexes an identical ordered domain.
            // Otherwise every possible key must map to an existing position.
            let position = if domain == *keys {
                index
            } else {
                let indices = domain
                    .iter()
                    .map(|k| keys.iter().position(|s| s == k).map(|i| i as i64))
                    .collect::<Option<Vec<_>>>()?;
                choose(b, index, indices.into_iter())?
            };
            (*slot, position)
        }
        _ => return None,
    };
    // i is strictly below the exact allocation length, either by unsigned
    // comparison or by construction from a position in the unique key list.
    let base = b.ins().stack_addr(types::I64, slot, 0);
    let offset = b.ins().ishl_imm(i, 3);
    Some(b.ins().iadd(base, offset))
}

// The emitter permits only a single, straight-line body. Prove a counted
// loop with a nonnegative seed and exactly one write, counter += 1.
// The true edge of counter < limit implies counter + 1 fits in i64.
fn induction(chunk: &BytecodeChunk, start: usize, back: usize) -> Option<(usize, usize)> {
    use OpCode::*;
    let code = &chunk.instructions;
    let [LoadLocal(slot), LoadLocal(_), LessThan, JumpIfFalse(_), Pop, ..] =
        code.get(start..back)?
    else {
        return None;
    };
    let mut seed = false;
    let mut increment = None;
    for (pc, op) in code.iter().enumerate().take(back) {
        match op {
            DefineLocal(i) if i == slot => {
                if seed
                    || pc >= start
                    || !matches!(code.get(pc.checked_sub(1)?), Some(LoadConst(k))
                    if matches!(chunk.constants.get(*k), Some(Constant::Int(x)) if *x >= 0))
                {
                    return None;
                }
                seed = true;
            }
            StoreLocal(i) if i == slot => {
                if increment.is_some()
                    || pc < start + 8
                    || !matches!(&code[pc-3..pc], [LoadLocal(j), LoadConst(k), Add]
                        if j == slot && matches!(chunk.constants.get(*k), Some(Constant::Int(1))))
                {
                    return None;
                }
                increment = Some(pc - 1);
            }
            _ => {}
        }
    }
    seed.then_some((*slot, increment?))
}

// A common arithmetic expression after a private array read is
// (value * scale + induction) % modulus. Combine the two overflow checks
// and the sign test on the common path. Full-width and negative inputs
// stay native with the original checked arithmetic in evaluation order.
fn scaled_remainder(
    b: &mut FunctionBuilder,
    failure: Block,
    x: Reg,
    i: Reg,
    scale: i64,
    modulus: i64,
) -> Reg {
    let normal = b.create_block();
    let slow = b.create_block();
    let join = b.create_block();
    b.append_block_param(join, types::I64);

    // An unsigned check of the OR proves both operands are nonnegative
    // and <= i32::MAX. With scale in 1..=i32::MAX both the product and
    // the sum then fit in a signed 64-bit integer.
    let bits = b.ins().bor(x, i);
    let wide = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, bits, i64::from(i32::MAX));
    b.ins().brif(wide, slow, &[], normal, &[]);
    b.switch_to_block(normal);
    let product = b.ins().imul_imm(x, scale);
    let total = b.ins().iadd(product, i);
    let fast = constant_division::nonnegative_remainder(b, total, modulus);
    b.ins().jump(join, &[fast]);

    b.switch_to_block(slow);
    b.set_cold_block(slow);
    let factor = b.ins().iconst(types::I64, scale);
    let (product, bad) = b.ins().smul_overflow(x, factor);
    guard(b, failure, bad);
    let (total, bad) = b.ins().sadd_overflow(product, i);
    guard(b, failure, bad);
    let signed = constant_division::lower(b, total, modulus, true);
    b.ins().jump(join, &[signed]);
    b.switch_to_block(join);
    b.block_params(join)[0]
}

fn scaled_operands(chunk: &BytecodeChunk, ops: &[OpCode], counter: usize) -> Option<(i64, i64)> {
    use OpCode::*;
    let [LoadConst(m), Mul, LoadLocal(slot), Add, LoadConst(d), Mod, ..] = ops else {
        return None;
    };
    let Constant::Int(scale) = chunk.constants.get(*m)? else { return None };
    let Constant::Int(modulus) = chunk.constants.get(*d)? else { return None };
    (*slot == counter && (1..=i64::from(i32::MAX)).contains(scale) && *modulus > 0)
        .then_some((*scale, *modulus))
}

fn emit<'a>(
    b: &mut FunctionBuilder,
    chunk: &'a BytecodeChunk,
    width: Option<FuncRef>,
    allow_scalar: bool,
) -> Option<Vec<&'static str>> {
    use OpCode::*;
    let code = &chunk.instructions;
    let mut builtins = Vec::new();
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let ctx = b.block_params(entry)[0];
    let zero = b.ins().iconst(types::I64, 0);
    let failure = b.create_block();
    let head = b.create_block();
    let exit = b.create_block();
    let mut locals = vec![None; chunk.local_names.len()];
    let mut stack: Vec<Item<'a>> = Vec::new();
    let mut vars = Vec::new();
    for i in 0..locals.len() {
        let v = Variable::from_u32(i as u32);
        b.declare_var(v, types::I64);
        vars.push(v);
    }
    for (i, offset) in [
        std::mem::offset_of!(VMContext, arg0),
        std::mem::offset_of!(VMContext, arg1),
        std::mem::offset_of!(VMContext, arg2),
        std::mem::offset_of!(VMContext, arg3),
    ]
    .into_iter()
    .take(chunk.params.len())
    .enumerate()
    {
        let x = b.ins().load(types::I64, MemFlags::new(), ctx, offset as i32);
        b.def_var(vars[i], x);
        locals[i] = Some(Item::Int(x, None));
    }
    let (back, start) = code.iter().enumerate().find_map(|(i, op)| {
        if let JumpBack(s) = op {
            Some((i, *s))
        } else {
            None
        }
    })?;
    if start >= back || !matches!(code.get(back + 1), Some(Pop)) {
        return None;
    }
    let counted = induction(chunk, start, back);
    let mut bound = IndexBound::default();
    let mut pc = 0;
    let mut branched = false;
    let mut preheader = None;
    let mut useful = allow_scalar;
    let mut allocation = 0;
    let mutable =
        |i: usize| matches!(chunk.local_binding_kinds.get(i), Some(BytecodeBindingKind::Mutable));
    while pc < code.len() {
        if pc == start {
            if !stack.is_empty() {
                return None;
            }
            preheader = Some(locals.clone());
            b.ins().jump(head, &[]);
            b.switch_to_block(head);
        }
        match &code[pc] {
            LoadConst(idx) => stack.push(match chunk.constants.get(*idx)? {
                Constant::Int(x) => Item::Int(b.ins().iconst(types::I64, *x), Some(*x)),
                Constant::String(s) if s.len() <= 1024 => Item::Text(zero, vec![s]),
                _ => return None,
            }),
            LoadLocal(i) => {
                let value = match locals.get(*i)?.as_ref()? {
                    Item::Int(x, _) if !mutable(*i) => Item::Int(*x, None),
                    Item::Int(..) => Item::Int(b.use_var(vars[*i]), None),
                    v @ (Item::Text(..) | Item::JsonLength(..)) => v.clone(),
                    _ => return None, // no first-class container aliases
                };
                if branched && pc < back && counted.is_some_and(|(slot, _)| slot == *i) {
                    bound = IndexBound::nonnegative(value.int()?);
                }
                stack.push(value);
            }
            // A last-use marker can only discard a private integer here.
            // Refuse any later read of the discarded slot.
            ReleaseDeadLocal(i) if allow_scalar && pc < start => {
                locals.get_mut(*i)?.take()?.int()?;
            }
            StoreLocal(i) | DefineLocal(i) => {
                let binding = locals.get_mut(*i)?;
                let v = stack.last()?;
                if matches!(code[pc], StoreLocal(_)) {
                    if !mutable(*i) || binding.as_ref()?.int().is_none() || v.int().is_none() {
                        return None;
                    }
                } else if binding.is_some() {
                    return None;
                }
                if let Some(x) = v.int() {
                    b.def_var(vars[*i], x);
                }
                *binding = Some(v.clone());
                if !matches!(code.get(pc + 1), Some(Pop)) {
                    return None;
                }
            }
            Pop => {
                stack.pop()?;
            }
            Add if counted.is_some_and(|(_, update)| update == pc) => {
                let y = stack.pop()?.int()?;
                let x = stack.pop()?.int()?;
                stack.push(Item::Int(b.ins().iadd(x, y), None));
            }
            Add | Sub | Mul => {
                let Item::Int(y, right) = stack.pop()? else { return None };
                let Item::Int(x, left) = stack.pop()? else { return None };
                if matches!(code[pc], Sub) {
                    if let Some(top) = left.and_then(|n| u64::try_from(n).ok()) {
                        // If 0 <= y <= top <= MAX, the same holds for top - y.
                        if bound.end(y).is_some_and(|end| end <= top + 1) {
                            let value = b.ins().isub(x, y);
                            bound = IndexBound(Some((value, top + 1)));
                            stack.push(Item::Int(value, None));
                            pc += 1;
                            continue;
                        }
                    }
                }
                let (val, overflow) = match code[pc] {
                    Add => b.ins().sadd_overflow(x, y),
                    Sub => b.ins().ssub_overflow(x, y),
                    _ => b.ins().smul_overflow(x, y),
                };
                guard(b, failure, overflow);
                if matches!(code[pc], Add | Mul)
                    && right.is_some_and(|n| n >= 0)
                    && bound.end(x).is_some()
                {
                    // Only the checked, non-overflowing result reaches this path.
                    bound = IndexBound::nonnegative(val);
                }
                stack.push(Item::Int(val, None));
            }
            Mod | Div => {
                let Item::Int(y, literal) = stack.pop()? else { return None };
                let x = stack.pop()?.int()?;
                let remainder = matches!(code[pc], Mod);
                let val = match literal {
                    Some(0 | -1) => return None,
                    Some(d)
                        if remainder
                            && d > 0
                            && branched
                            && pc < back
                            && bound.end(x).is_some() =>
                    {
                        let value = constant_division::nonnegative_remainder(b, x, d);
                        bound = IndexBound(Some((value, d as u64)));
                        value
                    }
                    Some(d) => constant_division::lower(b, x, d, remainder),
                    None if allow_scalar => {
                        // Never let an arithmetic trap escape generated code.
                        // Retry the private loop in the VM for language diagnostics.
                        let invalid = b.ins().icmp_imm(IntCC::Equal, y, 0);
                        let minus_one = b.ins().icmp_imm(IntCC::Equal, y, -1);
                        let min = b.ins().icmp_imm(IntCC::Equal, x, i64::MIN);
                        let overflow = b.ins().band(min, minus_one);
                        let bad = b.ins().bor(invalid, overflow);
                        guard(b, failure, bad);
                        if remainder {
                            b.ins().srem(x, y)
                        } else {
                            b.ins().sdiv(x, y)
                        }
                    }
                    None => return None,
                };

                stack.push(Item::Int(val, None));
            }
            LessThan | LessEqual | GreaterThan | GreaterEqual => {
                let y = stack.pop()?.int()?;
                let x = stack.pop()?.int()?;
                let cc = match code[pc] {
                    LessThan => IntCC::SignedLessThan,
                    LessEqual => IntCC::SignedLessThanOrEqual,
                    GreaterThan => IntCC::SignedGreaterThan,
                    _ => IntCC::SignedGreaterThanOrEqual,
                };
                stack.push(Item::Predicate(b.ins().icmp(cc, x, y)));
            }
            JumpIfFalse(end) if pc >= start && pc < back && *end == back + 1 && !branched => {
                let Item::Predicate(cond) = stack.pop()? else { return None };
                if !stack.is_empty() || !matches!(code.get(pc + 1), Some(Pop)) {
                    return None;
                }
                branched = true;
                let body = b.create_block();
                b.ins().brif(cond, body, &[], exit, &[]);
                b.switch_to_block(body);
                pc += 1;
            }
            JumpBack(_) if pc == back && branched && stack.is_empty() => {
                b.ins().jump(head, &[]);
                b.switch_to_block(exit);
                // A body-local value cannot escape a possibly empty loop.
                // A successful check in the body does not dominate the exit.
                bound = IndexBound::default();
                locals = preheader.take()?;
                pc += 1;
            }
            TryStringAppendAssign(..)
                if stack.len() >= 2 && stack.iter().rev().take(2).all(|v| v.int().is_some()) => {}
            MakeArray(_) | MakeDictWithKeys(_) => {
                let n = match &code[pc] {
                    MakeArray(n) => *n,
                    MakeDictWithKeys(keys) => keys.len(),
                    _ => return None,
                };
                if !(1..=128).contains(&n) {
                    return None;
                }
                let values = stack.split_off(stack.len().checked_sub(n)?);
                // Larger numeric arrays fit the existing aggregate stack cap.
                // Keep finite selectors and unrolled JSON helpers small.
                if n > 32
                    && (!matches!(code[pc], MakeArray(_))
                        || values[0].int().is_none()
                        || matches!(code.get(pc+1),Some(LoadVar(s)) if s=="to_json"))
                {
                    return None;
                }
                useful = true;
                if matches!(code[pc], MakeArray(_))
                    && matches!(code.get(pc+1),Some(LoadVar(s)) if s=="to_json")
                    && matches!(code.get(pc + 2), Some(Call(1)))
                {
                    // Materialization is elided only if all consumers accept a
                    // length-only string. Every other use rejects the function.
                    builtins.push("to_json");
                    let mut len = b.ins().iconst(types::I64, (n + 1) as i64);
                    for v in values {
                        let call = b.ins().call(width?, &[v.int()?]);
                        let digits = b.inst_results(call)[0];
                        len = b.ins().iadd(len, digits);
                    }
                    stack.push(Item::JsonLength(len));
                    pc += 2;
                } else if matches!(code[pc], MakeArray(_)) && values[0].literal().is_some() {
                    stack.push(Item::Strings(
                        values.iter().map(Item::literal).collect::<Option<_>>()?,
                    ));
                } else {
                    allocation += n;
                    if allocation > 128 {
                        return None;
                    }
                    let slot = b.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        (n * 8) as u32,
                        3,
                    ));
                    for (i, x) in values.iter().enumerate() {
                        b.ins().stack_store(x.int()?, slot, (i * 8) as i32);
                    }
                    stack.push(if let MakeDictWithKeys(keys) = &code[pc] {
                        let keys: Vec<&str> = keys.iter().map(|k| k.as_ref()).collect();
                        if keys.iter().any(|k| k.len() > 1024)
                            || keys.iter().collect::<HashSet<_>>().len() != n
                        {
                            return None;
                        }
                        Item::Map(slot, keys)
                    } else {
                        Item::Vector(slot, n)
                    });
                }
            }
            IndexGetInPlace(i) => {
                let key = stack.pop()?;
                let item = locals.get(*i)?.as_ref()?;
                let v = match item {
                    Item::Strings(strings) => {
                        let index = key.int()?;
                        bound.check(b, failure, index, strings.len());
                        Item::Text(index, strings.clone())
                    }
                    Item::Parts(index, strings, delimiter) => {
                        let Item::Int(_, Some(k)) = key else { return None };
                        let k = usize::try_from(k).ok()?;
                        Item::Text(
                            *index,
                            strings
                                .iter()
                                .map(|s| s.split(*delimiter).nth(k))
                                .collect::<Option<_>>()?,
                        )
                    }
                    _ => {
                        let addr = address(b, failure, item, key, &mut bound)?;
                        Item::Int(b.ins().load(types::I64, MemFlags::new(), addr, 0), None)
                    }
                };
                if branched && pc < back && matches!(item, Item::Vector(..)) {
                    if let Some((slot, _)) = counted {
                        if let Some((scale, modulus)) =
                            scaled_operands(chunk, &code[pc + 1..back], slot)
                        {
                            let counter = b.use_var(vars[slot]);
                            let result =
                                scaled_remainder(b, failure, v.int()?, counter, scale, modulus);
                            stack.push(Item::Int(result, None));
                            pc += 7;
                            continue;
                        }
                    }
                }
                stack.push(v);
            }
            IndexSetInPlace(i) if mutable(*i) && matches!(code.get(pc + 1), Some(Pop)) => {
                let key = stack.pop()?;
                let x = stack.pop()?.int()?;
                let addr = address(b, failure, locals.get(*i)?.as_ref()?, key, &mut bound)?;
                b.ins().store(MemFlags::new(), x, addr, 0);
                pc += 1;
            }
            LoadVar(name) => {
                let Some(Call(argc)) = code.get(pc + 1) else { return None };
                match (name.as_str(), *argc) {
                    ("len", 1) => {
                        builtins.push("len");
                        let len = match stack.pop()? {
                            Item::Text(idx, strings) => {
                                choose(b, idx, strings.iter().map(|s| s.chars().count() as i64))?
                            }
                            Item::JsonLength(len) => len,
                            _ => return None,
                        };
                        stack.push(Item::Int(len, None));
                    }
                    ("contains", 2) | ("split", 2) => {
                        let pattern = stack.pop()?.literal()?;
                        let Item::Text(idx, strings) = stack.pop()? else { return None };
                        if name == "split" {
                            builtins.push("split");
                            stack.push(Item::Parts(idx, strings, pattern));
                        } else {
                            builtins.push("contains");
                            let hit = choose(
                                b,
                                idx,
                                strings.iter().map(|s| i64::from(s.contains(pattern))),
                            )?;
                            stack.push(Item::Int(hit, None));
                        }
                    }
                    _ => return None,
                }
                pc += 1;
            }
            Return
                if pc > back
                    && stack.len() == 1
                    && useful
                    && (pc + 1 == code.len() || matches!(&code[pc + 1..], [ReturnNone])) =>
            {
                let result = stack.pop()?.int()?;
                // The same live exclusive VMContext used to load scalar
                // arguments remains valid until the audited call returns.
                // Only terminal integer successes reach these stores. Write
                // the one-byte bool last. A decline publishes no payload.
                let flags = MemFlags::new();
                let yes = b.ins().iconst(types::I8, 1);
                b.ins().store(
                    flags,
                    result,
                    ctx,
                    std::mem::offset_of!(VMContext, return_value) as i32,
                );
                b.ins().store(
                    flags,
                    zero,
                    ctx,
                    std::mem::offset_of!(VMContext, return_value_kind) as i32,
                );
                b.ins().store(
                    flags,
                    yes,
                    ctx,
                    std::mem::offset_of!(VMContext, has_return_value) as i32,
                );
                b.ins().return_(&[zero]);
                b.switch_to_block(failure);
                b.set_cold_block(failure);
                let retry = b.ins().iconst(types::I64, -1);
                b.ins().return_(&[retry]);
                b.seal_all_blocks();
                builtins.sort_unstable();
                builtins.dedup();
                if builtins.iter().any(|s| chunk.local_names.iter().any(|n| n == *s)) {
                    return None;
                }
                return Some(builtins);
            }
            _ => return None,
        }
        pc += 1;
    }
    None
}

pub(super) fn compile(
    compiler: &mut JitCompiler,
    chunk: &BytecodeChunk,
) -> Option<(CompiledFn, Vec<&'static str>)> {
    compile_worker(compiler, chunk, false)
}

fn eligible(chunk: &BytecodeChunk) -> bool {
    (1..=4).contains(&chunk.params.len())
        && !chunk.is_generator
        && !chunk.is_async
        && chunk.lexical_self.is_none()
        && chunk.upvalues.is_empty()
        && chunk.exception_handlers.is_empty()
        && !chunk.call_metadata().requires_closure_vm
        && chunk.call_metadata().has_loop
        && chunk.local_names.len() <= 64
        && chunk.instructions.len() <= 256
        && chunk.local_names.starts_with(&chunk.params)
        && chunk.local_names.iter().collect::<HashSet<_>>().len() == chunk.local_names.len()
}

// Automatic tiering can omit the generic entry for a completely closed
// scalar or aggregate loop. Its only side exit is a clean VM retry.
pub(super) fn compile_worker(
    compiler: &mut JitCompiler,
    chunk: &BytecodeChunk,
    allow_scalar: bool,
) -> Option<(CompiledFn, Vec<&'static str>)> {
    let module = &mut compiler.module;
    if !eligible(chunk)
        || !allow_scalar
            && !chunk
                .instructions
                .iter()
                .any(|op| matches!(op, OpCode::MakeArray(_) | OpCode::MakeDictWithKeys(_)))
    {
        return None;
    }
    let diagnostics = diagnostics::Mode::from_env();
    let stamp = diagnostics.mark("worker_start", diagnostics.start());
    let mut sig = module.make_signature();
    sig.params.push(AbiParam::new(types::I64));
    sig.returns.push(AbiParam::new(types::I64));
    // Decimal rendering is the only remaining import for this emitter.
    // Never activate call lowering or symbol resolution for pure arithmetic.
    let width =
        if chunk.instructions.iter().any(|op| matches!(op, OpCode::LoadVar(n) if n == "to_json")) {
            Some(module.declare_function("kujo_decimal_width", Linkage::Import, &sig).ok()?)
        } else {
            None
        };
    let mut context = module.make_context();
    context.func.signature = sig;
    let stamp = diagnostics.mark("context_ready", stamp);
    let mut fc = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut fc);
    let width = width.map(|id| module.declare_func_in_func(id, b.func));
    let guards = emit(&mut b, chunk, width, allow_scalar)?;
    b.finalize();
    drop(fc);
    let prefix = if allow_scalar { "closed" } else { "collections" };
    let name = format!("kujo_{prefix}_{}", chunk.code_identity());
    let id = module.declare_function(&name, Linkage::Local, &context.func.signature).ok()?;
    if let Ok(level) = std::env::var("DEBUG_JIT_IR") {
        context.set_disasm(level == "asm");
        eprintln!("JIT IR {name}:\n{}", context.func.display());
    }
    let stamp = diagnostics.mark("ir_ready", stamp);
    module.define_function(id, &mut context).ok()?;
    let stamp = diagnostics.mark("code_ready", stamp);
    print_machine_code(&context, &name);
    // define_function has copied the body and relocations into the module.
    drop(context);
    module.finalize_definitions().ok()?;
    diagnostics.mark("finalized", stamp);
    Some((CompiledFn { code: module.get_finalized_function(id), owner: compiler.id }, guards))
}

#[cfg(test)]
mod tests {
    #[test]
    fn closed_integer_result_is_published_only_after_success() {
        use super::*;
        let src =
            "func advance(n,x) { mut i := 0 mut y := x while i < n { y += 3 i += 1 } return y }";
        let tokens = crate::lexer::tokenize(src).unwrap();
        let ast = crate::parser::Parser::new(tokens).parse();
        let script = crate::compiler::Compiler::new().compile(&ast).unwrap();
        let chunk = script
            .constants
            .iter()
            .find_map(|c| match c {
                Constant::Function(f) => Some(&**f),
                _ => None,
            })
            .unwrap();
        let mut compiler = JitCompiler::new().unwrap();
        let (entry, guards) = compile_worker(&mut compiler, chunk, true).unwrap();
        assert!(guards.is_empty());
        for (n, x, expected) in
            [(0, i64::MIN, Some(i64::MIN)), (6, -7, Some(11)), (1, i64::MAX, None), (1, 0, Some(3))]
        {
            let mut stack = Vec::new();
            let mut locals = HashMap::new();
            let mut globals = HashMap::new();
            let mut ctx = VMContext::new(Some(&mut stack), Some(&mut locals), Some(&mut globals));
            ctx.arg_count = 2;
            ctx.arg0 = n;
            ctx.arg1 = x;
            ctx.return_value_kind = crate::native_scalar::BOOLEAN;
            let status = invoke_compiled_fn(entry, &mut ctx);
            assert_eq!(status == 0, expected.is_some());
            assert_eq!(ctx.has_return_value, expected.is_some());
            if let Some(v) = expected {
                assert_eq!(ctx.return_value, v);
                assert_eq!(ctx.return_value_kind, crate::native_scalar::INTEGER);
            }
            assert!(stack.is_empty());
        }
    }
    #[test]
    fn only_a_dominating_strict_limit_and_single_unit_update_prove_the_counter() {
        use super::{induction, BytecodeChunk, Constant, OpCode::*};
        let mut c = BytecodeChunk::new();
        c.constants = vec![Constant::Int(0), Constant::Int(1)];
        c.instructions = vec![
            LoadConst(0),
            DefineLocal(1),
            Pop,
            LoadLocal(1),
            LoadLocal(0),
            LessThan,
            JumpIfFalse(14),
            Pop,
            LoadLocal(1),
            LoadConst(1),
            Add,
            StoreLocal(1),
            Pop,
            JumpBack(3),
            Pop,
        ];
        assert_eq!(induction(&c, 3, 13), Some((1, 10)));
        for (at, replacement) in [
            (5, LessEqual),
            (8, LoadLocal(0)),
            (9, LoadConst(0)),
            (10, Sub),
            (11, StoreLocal(0)),
            (12, StoreLocal(1)),
        ] {
            let mut changed = c.clone();
            changed.instructions[at] = replacement;
            assert_eq!(induction(&changed, 3, 13), None);
        }
        c.constants[0] = Constant::Int(-1);
        assert_eq!(induction(&c, 3, 13), None);
    }
    #[test]
    fn decimal_boundaries_and_binary_buckets_match_rendering() {
        for value in (0..=63).map(|n| 1u64 << n).chain((0..=18).map(|n| 10u64.pow(n))) {
            for n in [value - 1, value, value + 1] {
                for signed in [n as i64, (n as i64).wrapping_neg()] {
                    assert_eq!(super::decimal_width(signed), signed.to_string().len() as i64);
                }
            }
        }
    }
}
