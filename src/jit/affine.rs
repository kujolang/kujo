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
    // (a², ab+b, ac+bw+c). They fit i128 for i64 inputs and w <= 256.
    // Reduction commutes with composition for nonnegative guest values.
    // One composed block per existing cancellation interval.
    const WIDTH: i64 = 256;

    fn compose(m: i64, d: i64) -> Self {
        let (mut a, mut b, mut c) = (i128::from(m), 1, 0);
        let d = i128::from(d);
        let mut w = 1;
        while w < i128::from(Self::WIDTH) {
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
    seed: usize,
    start: i64,
    scale: i64,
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

fn expression(chunk: &BytecodeChunk, code: &[OpCode], x: usize, i: usize) -> Option<(i64, i64)> {
    use OpCode::*;
    let [LoadLocal(a), LoadConst(m), Mul, LoadLocal(b), Add, LoadConst(d), Mod] = code else {
        return None;
    };
    if (*a, *b) != (x, i) {
        return None;
    }
    Some((integer(chunk, *m)?, integer(chunk, *d)?))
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
    let (scale, modulus) = if let [LoadLocal(a), LoadLocal(b), .., Call(2)] = expr {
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
    if modulus <= 1 || scale < 0 {
        return None;
    }
    Some(Plan {
        block: Block::compose(scale, modulus),
        seed,
        start: integer(chunk, initial)?,
        scale,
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
    let small = x >= 0
        && i >= 0
        && x.max(plan.modulus - 1)
            .checked_mul(plan.scale)
            .and_then(|v| v.checked_add(n - 1))
            .is_some_and(|upper| (upper as u64).checked_mul(plan.modulus as u64).is_some());
    // Independently prove all original checked guest operations above
    // and all composed operations below. Each block equals
    // the corresponding serial guest steps, and no intermediate value can escape.
    let fold = small && plan.block.fits(x.max(plan.modulus - 1), n - 1, plan.modulus);
    let reduce = |y: i64| {
        let q = ((u128::from(y as u64) * u128::from(plan.reciprocal)) >> 64) as i64;
        y - q * plan.modulus
    };
    while i < n {
        if cancel.is_some_and(|flag| flag.load(Ordering::Acquire)) {
            return None;
        }
        let stop = n.min(i.saturating_add(256));
        if small {
            if fold {
                let f = plan.block;
                while stop - i >= Block::WIDTH {
                    x = reduce(f.factor * x + f.slope * i + f.bias);
                    i += Block::WIDTH;
                }
            }
            while i < stop {
                x = reduce(x * plan.scale + i);
                i += 1;
            }
        } else {
            while i < stop {
                x = x.checked_mul(plan.scale)?.checked_add(i)? % plan.modulus;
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
                let p = Plan {
                    block: Block::compose(scale, d),
                    seed: 0,
                    start,
                    scale,
                    modulus: d,
                    reciprocal: u64::MAX / d as u64 + 1,
                    leaf: None,
                };
                let expected =
                    (start..n).try_fold(x, |a, i| Some(a.checked_mul(scale)?.checked_add(i)? % d));
                assert_eq!(run(&p, &[Value::Int(x), Value::Int(n)], 2, None, &globals), expected);
            }
        }
    }
}
