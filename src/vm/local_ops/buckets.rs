//! Counted integer histogram and stable bucket distribution loops.
//!
//! Decode only straight-line local operations. The caller enters at a taken
//! backedge, so definitions have already run once. Commit whole iterations,
//! leaving the PC at the comparison for any short batch or guard miss.
use super::{int, BytecodeBindingKind, BytecodeChunk, CallFrame, Constant, OpCode, Value};
use std::sync::Arc;
mod parallel;

#[derive(Clone, Copy)]
struct Key {
    slot: usize,
    divisor: Divider,
    modulus: Divider,
}

// Precompute each projection's two multipliers. For u32 x,d, rounding
// 2^64/d up adds less than 2^-32 to x/d and cannot cross an integer.
// Handle d=1 as the identity. For d>u32::MAX the quotient is zero.
#[derive(Clone, Copy)]
struct Divider {
    d: u64,
    factor: u64,
}
impl Divider {
    fn new(d: i64) -> Self {
        let d = d as u64;
        let factor = if d > 1 && d <= u32::MAX as u64 { u64::MAX / d + 1 } else { 0 };
        Self { d, factor }
    }
    #[inline]
    fn quotient(self, x: u32) -> u64 {
        let x = u64::from(x);
        if self.d == 1 {
            x
        } else {
            ((x as u128 * self.factor as u128) >> 64) as u64
        }
    }
}
impl Key {
    #[inline]
    fn digit(self, x: u32) -> usize {
        let q = self.divisor.quotient(x);
        (q - self.modulus.quotient(q as u32) * self.modulus.d) as usize
    }
    #[inline]
    fn index(self, value: i64) -> Option<usize> {
        let x = u64::try_from(value).ok()?;
        if x > u32::MAX as u64 {
            return usize::try_from((x / self.divisor.d) % self.modulus.d).ok();
        }
        let q = self.divisor.quotient(x as u32);
        usize::try_from(q - self.modulus.quotient(q as u32) * self.modulus.d).ok()
    }
}

fn positive(chunk: &BytecodeChunk, k: usize) -> Option<i64> {
    match chunk.constants.get(k)? {
        Constant::Int(v) if *v > 0 => Some(*v),
        _ => None,
    }
}

fn key(chunk: &BytecodeChunk, pc: &mut usize, value: usize) -> Option<Key> {
    use OpCode::*;
    let (slot, divisor, modulus, width) = match chunk.instructions.get(*pc..)? {
        [LoadLocal(v), LoadConst(m), Mod, DefineLocal(slot), Pop, ..] if *v == value => {
            (*slot, 1, *m, 5)
        }
        [LoadLocal(v), LoadConst(d), Div, LoadConst(m), Mod, DefineLocal(slot), Pop, ..]
            if *v == value =>
        {
            (*slot, positive(chunk, *d)?, *m, 7)
        }
        _ => return None,
    };
    *pc += width;
    Some(Key {
        slot,
        divisor: Divider::new(divisor),
        modulus: Divider::new(positive(chunk, modulus)?),
    })
}

fn increment(chunk: &BytecodeChunk, pc: &mut usize, key: Key) -> Option<usize> {
    use OpCode::*;
    let [LoadLocal(i), IndexGetInPlace(a), LoadConst(k), Add, LoadLocal(j), IndexSetInPlace(b), Pop, ..] =
        chunk.instructions.get(*pc..)?
    else {
        return None;
    };
    if i != j || *i != key.slot || a != b || positive(chunk, *k)? != 1 {
        return None;
    }
    *pc += 7;
    Some(*a)
}

#[derive(Clone, Copy)]
enum Action {
    Count(Key, usize, usize),
    Scatter(usize, usize, usize),
}

trait Integer {
    fn read(&self) -> Option<i64>;
    fn write(&mut self) -> Option<&mut i64>;
}
impl Integer for Value {
    fn read(&self) -> Option<i64> {
        if let Value::Int(x) = self {
            Some(*x)
        } else {
            None
        }
    }
    fn write(&mut self) -> Option<&mut i64> {
        if let Value::Int(x) = self {
            Some(x)
        } else {
            None
        }
    }
}
impl Integer for i64 {
    fn read(&self) -> Option<i64> {
        Some(*self)
    }
    fn write(&mut self) -> Option<&mut i64> {
        Some(self)
    }
}

pub(super) fn run(chunk: &BytecodeChunk, start: usize, frame: &mut CallFrame) -> Option<()> {
    use OpCode::*;
    let code = &chunk.instructions;
    let [LoadLocal(i), LoadLocal(n), LessThan, JumpIfFalse(exit), Pop, LoadLocal(j), IndexGetInPlace(src), DefineLocal(v), Pop, ..] =
        code.get(start..)?
    else {
        return None;
    };
    if i != j {
        return None;
    }
    let mut pc = start + 9;
    let first = key(chunk, &mut pc, *v)?;
    let action = if let Some(second) = key(chunk, &mut pc, *v) {
        Action::Count(second, increment(chunk, &mut pc, first)?, increment(chunk, &mut pc, second)?)
    } else {
        let [LoadLocal(k), IndexGetInPlace(offsets), DefineLocal(pos), Pop, LoadLocal(item), LoadLocal(to), IndexSetInPlace(dest), Pop, LoadLocal(cursor), LoadConst(one), Add, LoadLocal(index), IndexSetInPlace(updated), Pop, ..] =
            code.get(pc..)?
        else {
            return None;
        };
        if *k != first.slot
            || k != index
            || offsets != updated
            || pos != to
            || pos != cursor
            || v != item
            || positive(chunk, *one)? != 1
        {
            return None;
        }
        pc += 14;
        Action::Scatter(*pos, *offsets, *dest)
    };
    if !matches!(code.get(pc..)?,
        [LoadLocal(counter), LoadConst(one), Add, StoreLocal(to), Pop, JumpBack(back), Pop,..]
        if counter == i && to == i && positive(chunk,*one)? == 1 && *back == start && *exit == pc+6)
    {
        return None;
    }
    let (extra, a, b) = match action {
        Action::Count(k, a, b) => (k.slot, a, b),
        Action::Scatter(pos, a, b) => (pos, a, b),
    };
    let slots = [*i, *n, *src, *v, first.slot, extra, a, b];
    for (p, s) in slots.iter().enumerate() {
        if slots[..p].contains(s) || frame.local_slot_initialized.get(*s) != Some(&true) {
            return None;
        }
    }
    for s in [*i, a, b] {
        if frame.local_slot_binding_kinds.get(s) != Some(&BytecodeBindingKind::Mutable) {
            return None;
        }
    }
    let from = usize::try_from(int(frame, *i)?).ok()?;
    let limit = usize::try_from(int(frame, *n)?).ok()?;
    let [input, left, right, Value::Int(counter), Value::Int(item), Value::Int(index), Value::Int(other)] =
        frame.local_slots.get_disjoint_mut([*src, a, b, *i, *v, first.slot, extra]).ok()?
    else {
        return None;
    };
    let (done, x, k, aux) = if let Some((src, l, r)) = frame.packed.three([*src, a, b]) {
        packed_batch(src, l, r, from, limit, first, action)?
    } else {
        match (input, left, right) {
            (Value::Array(src), Value::Array(a), Value::Array(b)) => batch(
                src,
                Arc::get_mut(a)?.as_mut_slice(),
                Arc::get_mut(b)?.as_mut_slice(),
                from,
                limit,
                first,
                action,
            )?,
            (
                Value::DenseIntDictIntFull(src),
                Value::DenseIntDictIntFull(a),
                Value::DenseIntDictIntFull(b),
            ) if !super::super::hashmap_profile_enabled() => batch(
                src,
                Arc::get_mut(a)?.as_mut_slice(),
                Arc::get_mut(b)?.as_mut_slice(),
                from,
                limit,
                first,
                action,
            )?,
            _ => return None,
        }
    };
    *item = x;
    *index = k;
    *other = aux;
    *counter += done;
    Some(())
}

fn batch<T: Integer>(
    input: &[T],
    left: &mut [T],
    right: &mut [T],
    from: usize,
    limit: usize,
    first: Key,
    action: Action,
) -> Option<(i64, i64, i64, i64)> {
    let end = limit.min(input.len()).min(from.saturating_add(4096));
    let input = input.get(from..end)?;

    // Guard both destinations before committing either write.
    let mut done = 0;
    let mut last = None;
    for value in input {
        let Some(x) = value.read() else { break };
        let Some(k) = first.index(x) else { break };
        let Some(l) = left.get_mut(k).and_then(Integer::write) else { break };
        let Some(next) = l.checked_add(1) else { break };
        let aux = match action {
            Action::Count(second, ..) => {
                let Some(j) = second.index(x) else { break };
                let Some(r) = right.get_mut(j).and_then(Integer::write) else { break };
                let Some(new) = r.checked_add(1) else { break };
                *r = new;
                j as i64
            }
            Action::Scatter(..) => {
                let Ok(j) = usize::try_from(*l) else { break };
                let Some(r) = right.get_mut(j).and_then(Integer::write) else { break };
                *r = x;
                *l
            }
        };
        *l = next;
        last = Some((x, k as i64, aux));
        done += 1;
    }
    let (x, k, aux) = last?;
    Some((done, x, k, aux))
}

// For common adjacent digits, compute the quotient once for both histograms.
// Prove counts fit before entering the loop. Bounds on each digit follow
// from its modulus. Other projections retain the checked scalar path.
fn packed_batch(
    input: &[u32],
    left: &mut [u32],
    right: &mut [u32],
    from: usize,
    limit: usize,
    first: Key,
    action: Action,
) -> Option<(i64, i64, i64, i64)> {
    let remaining = input.get(from..limit.min(input.len()))?;
    if let Some(result) = parallel::run(remaining, left, right, first, action) {
        return Some(result);
    }
    let end = limit.min(input.len()).min(from.saturating_add(262144));
    let input = input.get(from..end)?;
    let base = u32::try_from(first.modulus.d).ok()?;
    if input.is_empty() || base < 2 || base as usize > left.len() {
        return None;
    }
    let scale = first.modulus.factor;
    let div = |v: u32| ((v as u128 * scale as u128) >> 64) as u32;
    let rem = |v: u32| (v - div(v) * base) as usize;
    let mut done = 0usize;
    match action {
        Action::Count(second, ..) => {
            if first.divisor.d != 1
                || second.divisor.d != first.modulus.d
                || second.modulus.d != first.modulus.d
                || base as usize > right.len()
            {
                return None;
            }
            let max = u32::MAX - input.len() as u32;
            if left[..base as usize].iter().chain(&right[..base as usize]).any(|&n| n > max) {
                return None;
            }
            for &v in input {
                let q = div(v);
                left[(v - q * base) as usize] += 1;
                right[rem(q)] += 1;
            }
            done = input.len();
        }
        Action::Scatter(..) => {
            if right.len() > u32::MAX as usize {
                return None;
            }
            if first.divisor.d == 1 {
                for &v in input {
                    let x = &mut left[rem(v)];
                    let Some(dest) = right.get_mut(*x as usize) else { break };
                    *dest = v;
                    *x += 1;
                    done += 1;
                }
            } else {
                let factor = first.divisor.factor;
                for &v in input {
                    let q = ((v as u128 * factor as u128) >> 64) as u32;
                    let x = &mut left[rem(q)];
                    let Some(dest) = right.get_mut(*x as usize) else { break };
                    *dest = v;
                    *x += 1;
                    done += 1;
                }
            }
        }
    }
    let &last = input.get(done.checked_sub(1)?)?;
    let key = first.digit(last);
    let aux = match action {
        Action::Count(second, ..) => second.digit(last) as i64,
        Action::Scatter(..) => i64::from(left[key]) - 1,
    };
    Some((done as i64, i64::from(last), key as i64, aux))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotient_is_exact_at_multiples_and_word_boundaries() {
        for d in [1, 2, 3, 7, 257, 65537, u32::MAX as i64, 1 << 32, i64::MAX] {
            let div = Divider::new(d);
            for x in [0, 1, d - 1, d, d.saturating_add(1), u32::MAX as i64, 1 << 32, i64::MAX] {
                if let Ok(n) = u32::try_from(x) {
                    assert_eq!(div.quotient(n), (x / d) as u64);
                }
                for m in [1, 2, 301, i64::MAX] {
                    let key = Key { slot: 0, divisor: div, modulus: Divider::new(m) };
                    assert_eq!(key.index(x), usize::try_from((x / d) % m).ok());
                }
            }
        }
    }

    #[test]
    fn skip_incomplete_iterations_on_overflow_and_invalid_destination() {
        let key = Key { slot: 0, divisor: Divider::new(1), modulus: Divider::new(2) };
        let mut first = vec![0_i64, 0];
        let mut second = vec![2, i64::MAX];
        assert_eq!(
            batch(&[0, 1], &mut first, &mut second, 0, 2, key, Action::Count(key, 0, 1)),
            Some((1, 0, 0, 0))
        );
        assert_eq!(first, [1, 0]);
        assert_eq!(second, [3, i64::MAX]);
        let mut offsets = vec![0_i64, 2];
        let mut output = vec![0, 0];
        assert_eq!(
            batch(&[4, 3], &mut offsets, &mut output, 0, 2, key, Action::Scatter(0, 1, 2)),
            Some((1, 4, 0, 0))
        );
        assert_eq!(offsets, [1, 2]);
        assert_eq!(output, [4, 0]);
    }

    #[test]
    fn compiled_scatter_requires_private_writable_output_and_commits_locals() {
        let source = r#"
            func group(src, n) {
                mut i := 0
                mut cursor := [0, 2]
                mut dst := [0, 0, 0, 0]
                while i < n {
                    let v := src[i]
                    let k := v % 2
                    let pos := cursor[k]
                    dst[pos] = v
                    cursor[k] = pos + 1
                    i += 1
                }
                return dst
            }
        "#;
        let tokens = crate::lexer::tokenize(source).unwrap();
        let ast = crate::parser::Parser::new(tokens).parse();
        let program = crate::compiler::Compiler::new().compile(&ast).unwrap();
        let chunk = program
            .constants
            .iter()
            .find_map(|c| match c {
                Constant::Function(f) => Some(f.as_ref()),
                _ => None,
            })
            .unwrap();
        let pc = chunk
            .instructions
            .iter()
            .find_map(|op| match op {
                OpCode::JumpBack(target) => Some(*target),
                _ => None,
            })
            .unwrap();
        let slot = |name: &str| chunk.local_names.iter().position(|s| s == name).unwrap();
        let mut frame = CallFrame {
            return_ip: 0,
            stack_offset: 0,
            locals: Default::default(),
            locals_binding_kinds: Default::default(),
            local_slots: vec![Value::Int(0); chunk.local_names.len()],
            local_slot_binding_kinds: chunk.local_binding_kinds.clone(),
            local_slot_initialized: vec![true; chunk.local_names.len()],
            captured: Default::default(),
            captured_binding_kinds: Default::default(),
            packed: Default::default(),
            captured_slots: vec![],
            prev_chunk: None,
        };
        let array = |items: &[i64]| Value::array(items.iter().copied().map(Value::Int).collect());
        frame.local_slots[slot("src")] = array(&[2, 5, 8, 7]);
        frame.local_slots[slot("n")] = Value::Int(4);
        frame.local_slots[slot("i")] = Value::Int(1);
        frame.local_slots[slot("cursor")] = array(&[1, 2]);
        frame.local_slots[slot("dst")] = array(&[2, 0, 0, 0]);
        let snapshot = frame.local_slots[slot("dst")].clone();
        assert!(run(chunk, pc, &mut frame).is_none());
        drop(snapshot);
        frame.local_slot_binding_kinds[slot("dst")] = BytecodeBindingKind::LetImmutable;
        assert!(run(chunk, pc, &mut frame).is_none());
        assert_eq!(int(&frame, slot("i")), Some(1));
        frame.local_slot_binding_kinds[slot("dst")] = BytecodeBindingKind::Mutable;
        assert!(run(chunk, pc, &mut frame).is_some());
        assert_eq!(int(&frame, slot("i")), Some(4));
        assert_eq!(int(&frame, slot("pos")), Some(3));
        assert_eq!(int(&frame, slot("v")), Some(7));
        assert_eq!(int(&frame, slot("k")), Some(1));
        assert!(Value::equals(&frame.local_slots[slot("dst")], &array(&[2, 8, 5, 7])));
        assert!(Value::equals(&frame.local_slots[slot("cursor")], &array(&[2, 4])));
    }
}
