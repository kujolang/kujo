//! Strength reduction for counted loops with a single private accumulator.
//! Decode on a taken back edge. On any guard miss the whole remaining
//! loop is still executable at the original test, with no partial writes.
use super::{
    int, Builtins, BytecodeBindingKind, BytecodeChunk, CallFrame, Compare, Constant, Globals,
    LocalOp, OpCode,
};

fn literal(chunk: &BytecodeChunk, index: usize) -> Option<i64> {
    match chunk.constants.get(index)? {
        Constant::Int(n) => Some(*n),
        _ => None,
    }
}

// Compose x -> a*x+b modulo m by squaring. Only use this identity when
// every original multiply and add fits i64 and remainder agrees with mod.
// The transformed products fit i128 even when m approaches i64::MAX.
fn advance(x: i64, a: i64, b: i64, m: i64, mut steps: u64) -> Option<i64> {
    if m <= 0 || !(0..m).contains(&x) || a < 0 || b < 0 {
        return None;
    }
    (m - 1).checked_mul(a)?.checked_add(b)?;
    let (mut x, mut a, mut b, m) = (i128::from(x), i128::from(a), i128::from(b), i128::from(m));
    while steps != 0 {
        if steps & 1 == 1 {
            x = (a * x + b) % m;
        }
        b = ((a + 1) * b) % m;
        a = (a * a) % m;
        steps >>= 1;
    }
    Some(x as i64)
}

pub(super) fn run(
    chunk: &BytecodeChunk,
    plan: &[LocalOp],
    pc: usize,
    frame: &mut CallFrame,
    globals: &mut Globals,
    interpreter_globals: &mut Option<Globals>,
) -> Option<u64> {
    use OpCode::*;
    let (counter, limit, bound) = match *plan.get(pc)? {
        LocalOp::CompareConst(i, n, Compare::Less, _) => (i, n, None),
        LocalOp::Compare(i, j, Compare::Less, _) => (i, int(frame, j)?, Some(j)),
        _ => return None,
    };
    let start = int(frame, counter)?;
    if start >= limit || bound == Some(counter) {
        return None;
    }
    let mutable = |slot| {
        frame.local_slot_binding_kinds.get(slot) == Some(&BytecodeBindingKind::Mutable)
            && frame.local_slot_initialized.get(slot) == Some(&true)
    };
    let body = chunk.instructions.get(pc + 5..)?;
    let LoadLocal(acc) = *body.first()? else { return None };
    if acc == counter || bound == Some(acc) || !mutable(acc) || !mutable(counter) {
        return None;
    }
    let x = int(frame, acc)?;
    let steps = limit.abs_diff(start);
    let matches_tail = |offset: usize| {
        matches!(plan.get(pc + 5 + offset), Some(LocalOp::Update(i, 1, false)) if *i == counter)
            && matches!(body.get(offset + 5), Some(JumpBack(target)) if *target == pc)
    };
    let (value, calls) = match body {
        [LoadLocal(_), LoadConst(a), Mul, LoadConst(b), Add, LoadConst(m), Mod, StoreLocal(to), Pop, ..]
            if *to == acc && matches_tail(9) =>
        {
            (advance(x, literal(chunk, *a)?, literal(chunk, *b)?, literal(chunk, *m)?, steps)?, 0)
        }
        [LoadLocal(_), LoadLocal(array), LoadVar(name), Call(1), Add, StoreLocal(to), Pop, ..]
            if *to == acc && name == "sum" && matches_tail(7) =>
        {
            let data = frame.packed.get(*array)?;
            let mut builtins = Builtins::default();
            if !builtins.resolve(frame, globals, interpreter_globals, name) || !builtins.sum {
                return None;
            }
            // Nonnegative addends make the final value an upper bound
            // for every omitted addition. Preserve sum's own overflow.
            let sum = data.iter().try_fold(0i64, |s, &n| s.checked_add(i64::from(n)))?;
            let result = i128::from(x) + i128::from(sum) * i128::from(steps);
            (i64::try_from(result).ok()?, steps)
        }
        _ => return None,
    };
    frame.local_slots[acc] = super::Value::Int(value);
    frame.local_slots[counter] = super::Value::Int(limit);
    Some(calls)
}

#[test]
fn affine_proof_rejects_unsafe_arithmetic_and_matches_scalar_steps() {
    for (x, a, b, m) in [(0, 0, 9, 1), (1, 3, 5, 97), (42, 1103515245, 12345, 2147483648)] {
        let mut expected = x;
        for n in 0..300 {
            assert_eq!(advance(x, a, b, m, n), Some(expected));
            expected = (expected * a + b) % m;
        }
    }
    assert_eq!(advance(1, i64::MAX, 1, 2, 10), None);
    assert_eq!(advance(-1, 2, 3, 5, 10), None);
    assert_eq!(advance(0, 2, 3, 0, 10), None);
}
