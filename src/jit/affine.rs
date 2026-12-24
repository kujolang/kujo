//! Precompiled worker for a closed modular recurrence. Recognition consumes
//! the entire function including both control edges, the increment and the
//! return. A decline leaves all guest inputs untouched for ordinary execution.
use crate::bytecode::{BytecodeBindingKind, BytecodeChunk, Constant, OpCode};
use crate::interpreter::{Environment, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[derive(Clone, Copy)]
struct Block {
    factor: i64,
    slope: i64,
    bias: i64,
}

impl Block {
    // Combine a block with itself at successively doubled offsets.
    // If B(x,i) = ax + bi + c, then B(B(x,i),i+w) has coefficients
    // (a², ab+b, ac+bw+c). They fit i128 for i64 inputs and w <= 16384.
    // Reduction commutes with composition for nonnegative guest values.
    // One composed block per existing cancellation interval.
    const WIDTH: i64 = 256;

    const LARGE: i64 = 16384;
    const TAIL: i64 = 16;

    fn compose(self, d: i64, start: i64, end: i64) -> Self {
        let (mut a, mut b, mut c) =
            (i128::from(self.factor), i128::from(self.slope), i128::from(self.bias));
        let d = i128::from(d);
        let mut w = i128::from(start);
        while w < i128::from(end) {
            (a, b, c) = ((a * a) % d, (a * b + b) % d, (a * c + b * w + c) % d);
            w *= 2;
        }
        Self { factor: a as i64, slope: b as i64, bias: c as i64 }
    }

    fn fits(self, x: i64, i: i64, d: i64) -> bool {
        self.factor
            .checked_mul(x)
            .and_then(|v| v.checked_add(self.slope.checked_mul(i)?))
            .and_then(|v| v.checked_add(self.bias))
            .is_some_and(|v| (v as u64).checked_mul(d as u64).is_some())
    }
}

pub(super) struct Plan {
    block: Block,
    large: Block,
    tail: Block,
    seed: usize,
    start: i64,
    step: Block,
    modulus: i64,
    reciprocal: u64,
    leaf: Option<(String, u64)>,
}

fn integer(chunk: &BytecodeChunk, k: usize) -> Option<i64> {
    match chunk.constants.get(k)? {
        Constant::Int(x) => Some(*x),
        _ => None,
    }
}

/// Lower exactly one checked guest step. Each product is independent.
/// Do not flatten arbitrary additions: signed overflow and operand order
/// must still agree with the original bytecode on the scalar path.
fn expression(chunk: &BytecodeChunk, code: &[OpCode], x: usize, i: usize) -> Option<(Block, i64)> {
    use OpCode::*;
    let [LoadLocal(a), terms @ .., Add, LoadConst(d), Mod] = code else { return None };
    if *a != x {
        return None;
    }
    let (factor, rhs) = match terms {
        [LoadConst(m), Mul, rest @ ..] => (integer(chunk, *m)?, rest),
        _ => (1, terms),
    };
    let (slope, bias) = match rhs {
        [LoadLocal(b)] if *b == i => (1, 0),
        [LoadLocal(b), LoadConst(k), Mul] if *b == i => (integer(chunk, *k)?, 0),
        [LoadConst(k)] => (0, integer(chunk, *k)?),
        _ => return None,
    };
    if factor < 0 || slope < 0 || bias < 0 {
        return None;
    }
    Some((Block { factor, slope, bias }, integer(chunk, *d)?))
}

// Recheck the visible leaf even on a cache hit. A captured,
// replaced or shadowed callable must go through ordinary dispatch.
fn leaf<'a>(env: &'a Environment, name: &str) -> Option<&'a BytecodeChunk> {
    if env.has_live_capture()
        || env.pending_visible(name)
        || env.scopes.iter().skip(1).any(|scope| scope.contains_key(name))
    {
        return None;
    }
    match env.scopes.first()?.get(name)? {
        Value::BytecodeFunction { chunk, captured, .. } if captured.is_empty() => Some(chunk),
        _ => None,
    }
}

pub(super) fn plan(chunk: &BytecodeChunk, globals: &Mutex<Environment>) -> Option<Plan> {
    use OpCode::*;
    if chunk.params.len() != 2
        || chunk.params[0] == chunk.params[1]
        || !chunk.local_names.starts_with(&chunk.params)
        || chunk.local_names.len() != 4
        || chunk.call_metadata().requires_closure_vm
        || !chunk.exception_handlers.is_empty()
    {
        return None;
    }
    let code = chunk.instructions.strip_suffix(&[ReturnNone]).unwrap_or(&chunk.instructions);
    let [.., JumpBack(start), Pop, LoadLocal(result), Return] = code else { return None };
    let (seed, state, initial, index) = match code.get(..*start)? {
        [LoadLocal(s), ReleaseDeadLocal(r), DefineLocal(x), Pop, LoadConst(k), DefineLocal(i), Pop]
            if r == s =>
        {
            (*s, *x, *k, *i)
        }
        [LoadLocal(s), DefineLocal(x), Pop, LoadConst(k), DefineLocal(i), Pop]
        | [LoadConst(k), DefineLocal(i), Pop, LoadLocal(s), DefineLocal(x), Pop] => {
            (*s, *x, *k, *i)
        }
        _ => return None,
    };
    if seed > 1
        || !matches!((state, index), (2, 3) | (3, 2))
        || state != *result
        || ![state, index]
            .iter()
            .all(|slot| chunk.local_binding_kinds.get(*slot) == Some(&BytecodeBindingKind::Mutable))
    {
        return None;
    }
    let [LoadLocal(counter), LoadLocal(bound), LessThan, JumpIfFalse(exit), Pop, expr @ .., StoreLocal(dst), Pop, LoadLocal(lhs), LoadConst(one), Add, StoreLocal(rhs), Pop, JumpBack(_), Pop, LoadLocal(_), Return] =
        &code[*start..]
    else {
        return None;
    };
    if (*counter, *bound, *exit, *dst, *lhs, *rhs)
        != (index, 1 - seed, code.len() - 3, state, index, index)
        || integer(chunk, *one)? != 1
    {
        return None;
    }
    let mut binding = None;
    let (step, modulus) = if let [LoadLocal(a), LoadLocal(b), .., Call(2)] = expr {
        let (load, name) = super::leaf_loop::callee(chunk, *start + 5 + expr.len() - 1, 2)?;
        if (*a, *b, load) != (state, index, *start + 7) {
            return None;
        }
        let env = globals.lock().ok()?;
        let helper = leaf(&env, name)?;
        if helper.name.as_ref() != Some(name)
            || helper.params.len() != 2
            || helper.params[0] == helper.params[1]
            || helper.local_names != helper.params
            || helper.call_metadata().requires_closure_vm
            || !helper.exception_handlers.is_empty()
        {
            return None;
        }
        let body = helper.instructions.strip_suffix(&[ReturnNone]).unwrap_or(&helper.instructions);
        binding = Some((name.clone(), helper.code_identity()));
        expression(helper, body.strip_suffix(&[Return])?, 0, 1)?
    } else {
        expression(chunk, expr, state, index)?
    };
    if modulus <= 1 {
        return None;
    }
    let tail = step.compose(modulus, 1, Block::TAIL);
    let block = tail.compose(modulus, Block::TAIL, Block::WIDTH);
    Some(Plan {
        block,
        tail,
        large: block.compose(modulus, Block::WIDTH, Block::LARGE),
        seed,
        start: integer(chunk, initial)?,
        step,
        modulus,
        reciprocal: u64::MAX / (modulus as u64) + 1,
        leaf: binding,
    })
}

pub(super) fn run(
    plan: &Plan,
    args: &[Value],
    remaining: usize,
    cancel: Option<&AtomicBool>,
    globals: &Mutex<Environment>,
) -> Option<i64> {
    if remaining < 2 || args.len() != 2 {
        return None;
    }
    if let Some((name, identity)) = &plan.leaf {
        if leaf(&*globals.lock().ok()?, name)?.code_identity() != *identity {
            return None;
        }
    }
    let Value::Int(mut x) = args[plan.seed] else { return None };
    let Value::Int(n) = args[1 - plan.seed] else { return None };
    let mut i = plan.start;
    if i >= n {
        return Some(x);
    }
    // At every iteration 0 <= x <= max(seed,d-1). Bound the exact
    // multiply and add before specializing. ceil(2^64 / d) contributes
    // less than y / 2^64 error to y/d. If y*d fits u64 this is <1/d,
    // so taking the high half of y*reciprocal gives exactly floor(y/d).
    let small = x >= 0 && i >= 0 && plan.step.fits(x.max(plan.modulus - 1), n - 1, plan.modulus);
    // Independently prove all original checked guest operations above
    // and all composed operations below. Each block equals
    // the corresponding serial guest steps, and no intermediate value can escape.
    let fold = small && plan.block.fits(x.max(plan.modulus - 1), n - 1, plan.modulus);
    let reduce = |y: i64| {
        let q = ((u128::from(y as u64) * u128::from(plan.reciprocal)) >> 64) as i64;
        y - q * plan.modulus
    };
    // An interruptible worker must poll every 256 steps. Only an execution
    // with no cancellation source may combine several of those intervals.
    // Both the serial proof and the larger intermediate bound are required.
    if fold
        && cancel.is_none()
        && n - i >= Block::LARGE
        && plan.large.fits(x.max(plan.modulus - 1), n - 1, plan.modulus)
    {
        let f = plan.large;
        while n - i >= Block::LARGE {
            x = reduce(f.factor * x + f.slope * i + f.bias);
            i += Block::LARGE;
        }
    }
    while i < n {
        if cancel.is_some_and(|flag| flag.load(Ordering::Acquire)) {
            return None;
        }
        let stop = if cancel.is_none() && fold { n } else { n.min(i.saturating_add(Block::WIDTH)) };
        if small {
            if fold {
                let f = plan.block;
                while stop - i >= Block::WIDTH {
                    x = reduce(f.factor * x + f.slope * i + f.bias);
                    i += Block::WIDTH;
                }
                if stop - i >= Block::TAIL
                    && plan.tail.fits(x.max(plan.modulus - 1), stop - 1, plan.modulus)
                {
                    let f = plan.tail;
                    while stop - i >= Block::TAIL {
                        x = reduce(f.factor * x + f.slope * i + f.bias);
                        i += Block::TAIL;
                    }
                }
            }
            while i < stop {
                x = reduce(x * plan.step.factor + i * plan.step.slope + plan.step.bias);
                i += 1;
            }
        } else {
            while i < stop {
                x = x
                    .checked_mul(plan.step.factor)?
                    .checked_add(i.checked_mul(plan.step.slope)?)?
                    .checked_add(plan.step.bias)?
                    % plan.modulus;
                i += 1;
            }
        }
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile(source: &str) -> BytecodeChunk {
        let tokens = crate::lexer::tokenize(source).unwrap();
        let ast = crate::parser::Parser::new(tokens).parse();
        let chunk = crate::compiler::Compiler::new().compile(&ast).unwrap();
        chunk
            .constants
            .iter()
            .find_map(|k| match k {
                Constant::Function(f) => Some((**f).clone()),
                _ => None,
            })
            .unwrap()
    }

    #[test]
    fn recognized_integer_steps_preserve_guards_and_signed_remainders() {
        let globals = Mutex::new(Environment::new());
        for (expr, m, b, c) in
            [("v+i", 1, 1, 0), ("v*3+i*7", 3, 7, 0), ("v*5+9", 5, 0, 9), ("v+i*12", 1, 12, 0)]
        {
            let code=compile(&format!("func walk(n,x) {{ mut v := x mut i := 3 while i < n {{ v = ({expr})%113 i += 1 }} return v }}"));
            let p =
                plan(&code, &globals).unwrap_or_else(|| panic!("{expr}: {:?}", code.instructions));
            for seed in [-231, 0, 19, i64::MAX] {
                for n in [0, 4, 258, 259, 260, 2001, 16386, 16387, 16388, 33123] {
                    let expected = (3..n).try_fold(seed, |v, i| {
                        Some(v.checked_mul(m)?.checked_add(i * b + c)? % 113)
                    });
                    assert_eq!(
                        run(&p, &[Value::Int(n), Value::Int(seed)], 2, None, &globals),
                        expected
                    );
                }
            }
        }
        for expr in ["v*v+i", "v*3+i*i", "v*3-i", "v*3+i+1", "v*3+i*0.5"] {
            let code=compile(&format!("func walk(n,x) {{ mut v := x mut i := 3 while i < n {{ v = ({expr})%113 i += 1 }} return v }}"));
            assert!(plan(&code, &globals).is_none(), "{expr}");
        }
    }

    #[test]
    fn larger_blocks_preserve_cancellation_and_signed_fallback() {
        let globals = Mutex::new(Environment::new());
        let code=compile("func walk(n,x) { mut v := x mut i := 3 while i < n { v = (v*17+i*7)%65521 i += 1 } return v }");
        let p = plan(&code, &globals).unwrap();
        for n in [16386, 16387, 16388, 32771, 80000, 1000000] {
            for x in [-7, 0, 137] {
                let expected = (3..n).fold(x, |v, i| (v * 17 + i * 7) % 65521);
                let args = [Value::Int(n), Value::Int(x)];
                assert_eq!(run(&p, &args, 2, None, &globals), Some(expected));
                assert_eq!(
                    run(&p, &args, 2, Some(&AtomicBool::new(false)), &globals),
                    Some(expected)
                );
                assert_eq!(run(&p, &args, 2, Some(&AtomicBool::new(true)), &globals), None);
            }
        }
    }

    #[test]
    fn guards_are_required_even_after_recognition() {
        let globals = Mutex::new(Environment::new());
        let mut code=compile("func walk(n,x) { mut v := x mut i := 3 while i < n { v = (v*19+i)%67 i += 1 } return v }");
        let p = plan(&code, &globals).unwrap();
        for n in [258, 259, 260, 514, 515, 516] {
            let expected = (3..n).fold(11, |v, i| (v * 19 + i) % 67);
            assert_eq!(
                run(&p, &[Value::Int(n), Value::Int(11)], 2, None, &globals),
                Some(expected)
            );
        }
        let args = [Value::Int(2000), Value::Int(11)];
        assert_eq!(run(&p, &args, 1, None, &globals), None);
        assert_eq!(run(&p, &args, 2, Some(&AtomicBool::new(true)), &globals), None);
        assert_eq!(run(&p, &[Value::Int(4), Value::Int(i64::MAX)], 2, None, &globals), None);
        assert_eq!(
            run(&p, &[Value::Int(3), Value::Int(i64::MAX)], 2, None, &globals),
            Some(i64::MAX)
        );
        assert_eq!(run(&p, &[Value::Int(4), Value::Bool(false)], 2, None, &globals), None);
        code.local_binding_kinds[2] = BytecodeBindingKind::LetImmutable;
        assert!(plan(&code, &globals).is_none());
        code.local_binding_kinds[2] = BytecodeBindingKind::Mutable;
        let jump =
            code.instructions.iter_mut().find(|op| matches!(op, OpCode::JumpIfFalse(_))).unwrap();
        *jump = OpCode::JumpIfFalse(0);
        assert!(plan(&code, &globals).is_none());
    }

    #[test]
    fn bounded_and_signed_paths_match_checked_recurrences() {
        let globals = Mutex::new(Environment::new());
        for weighted in [false, true] {
            let mut seed = 0x665a_7064_f55b_9917_u64;
            let mut draw = || {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                seed.rotate_left(29)
            };
            for d in [2, 3, 4, 7, 11, 16, 97, 65537, 134217727, 1 << 31, i64::MAX] {
                for _ in 0..128 {
                    let scale = (draw() % 100) as i64;
                    let start = (draw() % 20) as i64;
                    let n = (draw() % 3000) as i64;
                    let x = match draw() % 4 {
                        0 => draw() as i64,
                        1 => -(draw() as i64 & 4095),
                        _ => (draw() % 10000) as i64,
                    };
                    let step = Block {
                        factor: scale,
                        slope: if weighted { (draw() % 37) as i64 } else { 1 },
                        bias: 0,
                    };
                    let p = Plan {
                        block: step.compose(d, 1, Block::WIDTH),
                        tail: step.compose(d, 1, Block::TAIL),
                        large: step.compose(d, 1, Block::LARGE),
                        seed: 0,
                        start,
                        step,
                        modulus: d,
                        reciprocal: u64::MAX / d as u64 + 1,
                        leaf: None,
                    };
                    let expected = (start..n).try_fold(x, |a, i| {
                        Some(a.checked_mul(scale)?.checked_add(i * step.slope)? % d)
                    });
                    assert_eq!(
                        run(&p, &[Value::Int(x), Value::Int(n)], 2, None, &globals),
                        expected
                    );
                }
            }
        }
    }
}
