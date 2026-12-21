//! Precompiled cyclic updates of a private integer array, followed by a
//! reduction of the written cell or a pair of cells. There is no native
//! pointer or caller-owned storage in a plan. Every failed proof is a clean
//! decline before any observable operation.
use super::{eligible, induction, BytecodeBindingKind, BytecodeChunk, Constant, OpCode, Value};
use std::sync::atomic::AtomicBool;

enum Seed {
    Arg(usize),
    Literal(i64),
}

pub(in crate::jit) struct Plan {
    arity: usize,
    initial: Box<[Seed]>,
    limit: usize,
    start: i64,
    sum: i64,
    stride: i64,
    scale: i64,
    modulus: i64,
    multiplier: u64,
    mirror: bool,
}

pub(in crate::jit) fn plan(chunk: &BytecodeChunk) -> Option<Plan> {
    use OpCode::*;
    if !eligible(chunk) {
        return None;
    }
    let code = &chunk.instructions;
    let arity = chunk.params.len();
    let literal = |k: usize| match chunk.constants.get(k)? {
        Constant::Int(n) => Some(*n),
        _ => None,
    };
    let mutable = |i| chunk.local_binding_kinds.get(i) == Some(&BytecodeBindingKind::Mutable);
    let width = code.iter().position(|op| matches!(op, MakeArray(_)))?;
    if !(1..=128).contains(&width) {
        return None;
    }
    let (seeds, prefix) = code.split_at(width);
    let [MakeArray(n), DefineLocal(array), Pop, LoadConst(total), DefineLocal(sum), Pop, LoadConst(first), DefineLocal(counter), Pop, LoadLocal(i), LoadLocal(limit), LessThan, JumpIfFalse(exit), Pop, body @ ..] =
        prefix
    else {
        return None;
    };
    let start_pc = width + 9;
    let back = exit.checked_sub(1)?;
    let (induction_slot, _) = induction(chunk, start_pc, back)?;
    if *n != width
        || *limit >= arity
        || *i != *counter
        || induction_slot != *counter
        || !mutable(*array)
        || !mutable(*sum)
        || !mutable(*counter)
    {
        return None;
    }
    let [LoadLocal(i), index @ ..] = body else { return None };
    if i != counter {
        return None;
    }
    let (stride, index) = match index {
        [LoadConst(s), Mul, tail @ ..] => (literal(*s)?, tail),
        _ => (1, index),
    };
    let [LoadConst(size), Mod, DefineLocal(key), Pop, LoadLocal(k), IndexGetInPlace(a), update @ ..] =
        index
    else {
        return None;
    };
    if stride < 1 || literal(*size)? != width as i64 || k != key || a != array {
        return None;
    }
    // No slot can overwrite a parameter or capture another binding.
    let slots = [*array, *sum, *counter, *key];
    for (j, slot) in slots.iter().enumerate() {
        if *slot < arity || *slot >= chunk.local_names.len() || slots[..j].contains(slot) {
            return None;
        }
    }
    let (scale, update) = match update {
        [LoadConst(s), Mul, tail @ ..] => (literal(*s)?, tail),
        _ => (1, update),
    };
    let [LoadLocal(i), Add, LoadConst(d), Mod, LoadLocal(k), IndexSetInPlace(a), Pop, LoadLocal(acc), LoadLocal(read), IndexGetInPlace(src), fold @ ..] =
        update
    else {
        return None;
    };
    let modulus = literal(*d)?;
    if i != counter
        || k != key
        || a != array
        || acc != sum
        || read != key
        || src != array
        || scale < 1
        || modulus < 2
    {
        return None;
    }
    let (mirror, fold) = match fold {
        [LoadConst(max), LoadLocal(k), Sub, IndexGetInPlace(a), Add, tail @ ..]
            if literal(*max)? == width as i64 - 1 && k == key && a == array =>
        {
            (true, tail)
        }
        _ => (false, fold),
    };
    let [Add, StoreLocal(dest), Pop, LoadLocal(i), LoadConst(unit), Add, StoreLocal(next), Pop, JumpBack(head), Pop, LoadLocal(result), Return, rest @ ..] =
        fold
    else {
        return None;
    };
    if dest != sum
        || i != counter
        || literal(*unit)? != 1
        || next != counter
        || *head != start_pc
        || back != code.len() - rest.len() - 4
        || result != sum
        || !matches!(rest, [] | [ReturnNone])
    {
        return None;
    }
    let initial = seeds
        .iter()
        .map(|op| match op {
            LoadLocal(slot) if *slot < arity => Some(Seed::Arg(*slot)),
            LoadConst(k) => Some(Seed::Literal(literal(*k)?)),
            _ => None,
        })
        .collect::<Option<Box<[_]>>>()?;

    Some(Plan {
        arity,
        initial,
        limit: *limit,
        start: literal(*first)?,
        sum: literal(*total)?,
        stride,
        scale,
        modulus,
        multiplier: u64::MAX / modulus as u64 + 1,
        mirror,
    })
}

pub(in crate::jit) fn run(
    p: &Plan,
    args: &[Value],
    remaining: usize,
    cancel: Option<&AtomicBool>,
) -> Option<i64> {
    // Keep the same conservative depth and task policy as GuardedLoop.
    if remaining < 2 || cancel.is_some() || args.len() != p.arity {
        return None;
    }
    let mut integers = [0; 4];
    for (out, arg) in integers.iter_mut().zip(args) {
        let Value::Int(x) = arg else { return None };
        *out = *x;
    }
    let end = integers[p.limit];
    if end <= p.start {
        return Some(p.sum);
    }
    let mut cells = [0i64; 128];
    let mut upper = p.modulus - 1;
    for (cell, seed) in cells.iter_mut().zip(p.initial.iter()) {
        let value = match seed {
            Seed::Arg(slot) => integers[*slot],
            Seed::Literal(v) => *v,
        };
        if value < 0 {
            return None;
        }
        *cell = value;
        upper = upper.max(value);
    }
    // Prove the original signed stride, every update and every running
    // sum fit before substituting an incremental residue for i*stride.
    let last = end - 1;
    last.checked_mul(p.stride)?;
    let bound = upper.checked_mul(p.scale)?.checked_add(last)?;
    // ceil(2^64 / d) adds less than x / 2^64 to x / d. With x*d
    // bounded below 2^64, that error cannot reach the next integer.
    (bound as u64).checked_mul(p.modulus as u64)?;
    let increment = if p.mirror { (p.modulus - 1).checked_add(upper)? } else { p.modulus - 1 };
    p.sum.checked_add(increment.checked_mul(end - p.start)?)?;
    let width = p.initial.len();

    let mut sum = p.sum;
    if !p.mirror && p.stride == 1 && p.scale == 1 && width.is_power_of_two() {
        // Run complete aligned cycles without masking every index.
        // Narrow aligned rings have a statically bounded inner cycle.
        let mut i = p.start;
        if width >= 32 && (i as usize) & (width - 1) == 0 {
            while end - i >= width as i64 {
                for cell in &mut cells[..width] {
                    *cell = p.remainder(*cell + i);
                    sum += *cell;
                    i += 1;
                }
            }
        }
        // Two paired campaigns favored full cycles on ARM64. On x64 the
        // mask loop retained better throughput across the three host OSes.
        #[cfg(target_arch = "aarch64")]
        if i & (width as i64 - 1) == 0 {
            match width {
                4 => narrow::<4>(p, &mut cells, &mut i, end, &mut sum),
                8 => narrow::<8>(p, &mut cells, &mut i, end, &mut sum),
                16 => narrow::<16>(p, &mut cells, &mut i, end, &mut sum),
                _ => {}
            }
        }
        for i in i..end {
            let index = (i as usize) & (width - 1);
            let value = p.remainder(cells[index] + i);
            cells[index] = value;
            sum += value;
        }
        return Some(sum);
    }
    // (i+width)*stride has the same residue as i*stride, even for
    // non-coprime strides. Precompute one cycle and consume its prefix
    // on the last partial trip. Repeated indices retain guest order.
    let stride = (p.stride % width as i64) as usize;
    let mut index = ((p.start * p.stride) % width as i64) as usize;
    let mut order = [0u8; 128];
    for slot in &mut order[..width] {
        *slot = index as u8;
        index += stride;
        if index >= width {
            index -= width;
        }
    }
    let mut i = p.start;
    while i < end {
        for &key in &order[..(end - i).min(width as i64) as usize] {
            let index = usize::from(key);
            let value = p.remainder(cells[index] * p.scale + i);
            cells[index] = value;
            sum += value;
            if p.mirror {
                sum += cells[width - 1 - index];
            }
            i += 1;
        }
    }
    Some(sum)
}

#[inline(always)]
#[cfg(target_arch = "aarch64")]
fn narrow<const N: usize>(p: &Plan, cells: &mut [i64; 128], i: &mut i64, end: i64, sum: &mut i64) {
    while end - *i >= N as i64 {
        for c in &mut cells[..N] {
            *c = p.remainder(*c + *i);
            *sum += *c;
            *i += 1;
        }
    }
}
impl Plan {
    #[inline]
    fn remainder(&self, x: i64) -> i64 {
        let high = ((u128::from(x as u64) * u128::from(self.multiplier)) >> 64) as u64;
        x - (high as i64) * self.modulus
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligned_cycles_and_partial_tails_match_serial_updates() {
        for w in [1, 2, 4, 8, 16, 32, 64, 128] {
            for start in [0, 1, w, w + 1, 2 * w] {
                let p = Plan {
                    arity: 1,
                    initial: (0..w).map(Seed::Literal).collect(),
                    limit: 0,
                    start,
                    sum: 0,
                    stride: 1,
                    scale: 1,
                    modulus: 101,
                    multiplier: u64::MAX / 101 + 1,
                    mirror: false,
                };
                for n in
                    [start, start + 1, start + w - 1, start + w, start + 3 * w + 1, start + 257]
                {
                    let mut a: Vec<_> = (0..w).collect();
                    let mut expected = 0;
                    for i in start..n {
                        let x = &mut a[(i % w) as usize];
                        *x = (*x + i) % 101;
                        expected += *x;
                    }
                    assert_eq!(run(&p, &[Value::Int(n)], 2, None), Some(expected));
                }
            }
        }
    }

    #[test]
    fn reciprocal_matches_remainder_through_the_guard_boundary() {
        let mut p = Plan {
            arity: 1,
            initial: vec![Seed::Literal(1)].into_boxed_slice(),
            limit: 0,
            start: 0,
            sum: 0,
            stride: 1,
            scale: 1,
            modulus: 2,
            multiplier: 0,
            mirror: false,
        };
        let mut state = 0x23ac_571b_993e_5721u64;
        for d in (2..=1024).chain([65521, 1000003, i64::MAX]) {
            p.modulus = d;
            p.multiplier = u64::MAX / d as u64 + 1;
            let bound = (u64::MAX / d as u64) as i64;
            for x in [0, 1, bound - 1, bound] {
                assert_eq!(p.remainder(x), x % d);
            }
            for _ in 0..128 {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let x = (state % (bound as u64 + 1)) as i64;
                assert_eq!(p.remainder(x), x % d);
            }
        }
        p.modulus = 7;
        p.multiplier = u64::MAX / 7 + 1;
        let args = [Value::Int(17)];
        assert_eq!(run(&p, &args, 1, None), None);
        assert_eq!(run(&p, &args, 2, Some(&AtomicBool::new(true))), None);
        assert_eq!(run(&p, &[Value::Int(i64::MAX)], 2, None), None);
        p.sum = i64::MAX;
        assert_eq!(run(&p, &args, 2, None), None);
    }
}
