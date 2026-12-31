//! Execute bounded spans of byte operations at a taken back edge. Validate
//! before publishing any writes so a miss can replay at the loop test.
use super::{
    int, measurement, Builtins, BytecodeBindingKind, BytecodeChunk, CallFrame, Constant, Globals,
    LocalOp, OpCode, Value,
};
use std::sync::Arc;

const BATCH: i64 = 1 << 20;

fn mutable(f: &CallFrame, s: usize) -> bool {
    f.local_slot_initialized.get(s) == Some(&true)
        && f.local_slot_binding_kinds.get(s) == Some(&BytecodeBindingKind::Mutable)
}

// Some dynamically typed additions have a string reuse probe. Both
// operands are proven integers before we skip it.
fn addition(chunk: &BytecodeChunk, plan: &[LocalOp], pos: usize) -> Option<(usize, usize, usize)> {
    use OpCode::*;
    if let LocalOp::AddLocal(a, b) = *plan.get(pos)? {
        return Some((a, b, pos + 5));
    }
    let [LoadLocal(a), LoadLocal(b), TryStringAppendAssign(crate::bytecode::MutationBinding::Local(s), to), Add, StoreLocal(dst), Pop, ..] =
        chunk.instructions.get(pos..)?
    else {
        return None;
    };
    (a == s && a == dst && *to == pos + 6).then_some((*a, *b, pos + 6))
}

pub(super) fn run(
    chunk: &BytecodeChunk,
    plan: &[LocalOp],
    pc: usize,
    f: &mut CallFrame,
    globals: &mut Globals,
    interpreter: &mut Option<Globals>,
) -> Option<()> {
    use LocalOp::*;
    let (i, limit, bound) = match *plan.get(pc)? {
        CompareConst(i, n, super::Compare::Less, _) => (i, n, None),
        Compare(i, b, super::Compare::Less, _) if i != b => (i, int(f, b)?, Some(b)),
        _ => return None,
    };
    let body = pc + 5;
    let tail = |pos: usize| {
        matches!(plan.get(pos),Some(Update(j,1,false)) if *j==i)
            && matches!(chunk.instructions.get(pos+5),Some(OpCode::JumpBack(dest)) if *dest==pc)
    };
    let start = int(f, i)?;
    if start < 0 || start >= limit || !mutable(f, i) || measurement::is_enabled() {
        return None;
    }
    let end = limit.min(start.saturating_add(BATCH));
    let invariant = |s| s != i && Some(s) != bound;
    let next = match *plan.get(body)? {
        WriteConst(a, j, x) if j == i && mutable(f, a) => {
            let (step, back) = match *plan.get(body + 4)? {
                Update(k, d, false) if k == i => (d, body + 9),
                _ => {
                    let (k, s, back) = addition(chunk, plan, body + 4)?;
                    if k != i || s == i {
                        return None;
                    }
                    (int(f, s)?, back)
                }
            };
            if !matches!(chunk.instructions.get(back),Some(OpCode::JumpBack(dest)) if *dest==pc) {
                return None;
            }
            if step <= 0 {
                return None;
            }
            let byte = u8::try_from(x).ok()?;
            let count = ((limit - start - 1) / step + 1).min(BATCH);
            let next = start.checked_add(count.checked_mul(step)?)?;
            let last = usize::try_from(next - step).ok()?;
            let stride = usize::try_from(step).ok()?;
            let Value::Bytes(data) = f.local_slots.get_mut(a)? else { return None };
            if last >= data.len() {
                return None;
            }
            let region = &mut Arc::make_mut(data)[start as usize..=last];
            if stride == 1 {
                region.fill(byte);
            } else {
                for dest in region.iter_mut().step_by(stride) {
                    *dest = byte;
                }
            }
            next
        }
        Test(a, j, x, no) if j == i => {
            // if data[i] == x { count += 1; sum += i }
            let mut pos = body + 6;
            let count = match *plan.get(pos)? {
                Update(c, 1, false) if invariant(c) && mutable(f, c) => {
                    pos += 5;
                    Some(c)
                }
                _ => None,
            };
            let sum = match addition(chunk, plan, pos) {
                Some((s, k, after)) if k == i && invariant(s) && mutable(f, s) => {
                    pos = after;
                    Some(s)
                }
                _ => None,
            };
            if count == sum
                || no != pos + 2
                || !matches!(chunk.instructions.get(pos),Some(OpCode::Jump(to)) if *to==no)
                || !tail(no)
            {
                return None;
            }
            let Value::Bytes(data) = f.local_slots.get(a)? else { return None };
            let bytes = data.get(start as usize..usize::try_from(end).ok()?)?;
            let target = u8::try_from(x).ok()?;
            // Both deltas are monotone. Prove all intermediate sums fit.
            (end - 1).checked_mul(end - start)?;
            let mut hits = 0i64;
            let mut offsets = 0i64;
            for (offset, &byte) in bytes.iter().enumerate() {
                let hit = i64::from(byte == target);
                hits += hit;
                offsets += hit * (start + offset as i64);
            }
            let update = |slot: Option<usize>, delta| match slot {
                Some(s) => Some(Some((s, Value::Int(int(f, s)?.checked_add(delta)?)))),
                None => Some(None),
            };
            for (s, value) in [update(count, hits)?, update(sum, offsets)?].into_iter().flatten() {
                f.local_slots[s] = value;
            }
            end
        }
        _ if tail(body + 18) => {
            use OpCode::*;
            let [LoadLocal(crc), LoadConst(m), Mod, LoadLocal(j), IndexGetInPlace(data), LoadVar(x), Call(2), DefineLocal(slot), Pop, LoadLocal(c), LoadConst(d), Div, LoadLocal(k), IndexGetInPlace(table), LoadVar(y), Call(2), StoreLocal(dst), Pop] =
                chunk.instructions.get(body..body + 18)?
            else {
                return None;
            };
            if *j != i
                || c != crc
                || dst != crc
                || k != slot
                || crc == slot
                || table == slot
                || table == crc
                || *table == i
                || !invariant(*crc)
                || !invariant(*slot)
                || !mutable(f, *crc)
                || !matches!(chunk.constants.get(*m), Some(Constant::Int(256)))
                || !matches!(chunk.constants.get(*d), Some(Constant::Int(256)))
                || x != "bit_xor"
                || y != x
                || f.local_slot_initialized.get(*slot) != Some(&true)
            {
                return None;
            }
            int(f, *slot)?;
            let initial = u32::try_from(int(f, *crc)?).ok()?;
            let Value::Bytes(bytes) = f.local_slots.get(*data)? else { return None };
            let input = bytes.get(start as usize..usize::try_from(end).ok()?)?;
            let mut builtins = Builtins::default();
            if !builtins.resolve(f, globals, interpreter, x) || !builtins.bit_xor {
                return None;
            }
            let mut scratch = [0u32; 256];
            let cells = if let Some(packed) = f.packed.get(*table) {
                <&[u32; 256]>::try_from(packed).ok()?
            } else {
                let Value::Array(values) = f.local_slots.get(*table)? else { return None };
                if values.len() != 256 {
                    return None;
                }
                for (cell, v) in scratch.iter_mut().zip(values.iter()) {
                    let Value::Int(n) = v else { return None };
                    *cell = u32::try_from(*n).ok()?;
                }
                &scratch
            };
            let (state, index) = fold(cells, initial, input)?;
            f.local_slots[*slot] = Value::Int(i64::from(index));
            f.local_slots[*crc] = Value::Int(i64::from(state));
            end
        }
        _ => return None,
    };
    f.local_slots[i] = Value::Int(next);
    #[cfg(test)]
    COMMITS.with(|n| n.set(n.get() + 1));
    Some(())
}

// Reflected byte recurrence. Never infer the polynomial from a prefix.
const CASTAGNOLI: [u32; 256] = {
    let mut cells = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut v = i as u32;
        let mut j = 0;
        while j < 8 {
            v = (v >> 1) ^ if v & 1 == 1 { 0x82f63b78 } else { 0 };
            j += 1;
        }
        cells[i] = v;
        i += 1;
    }
    cells
};

fn fold(table: &[u32; 256], initial: u32, input: &[u8]) -> Option<(u32, u8)> {
    // Keep the final lookup explicit to publish the loop-local index too.
    let (&last, prefix) = input.split_last()?;
    let state = if *table == CASTAGNOLI {
        // The library complements its input and output; the VM stores raw state.
        !crc32c::crc32c_append(!initial, prefix)
    } else {
        prefix.iter().fold(initial, |crc, &b| (crc >> 8) ^ table[(crc as u8 ^ b) as usize])
    };
    let index = state as u8 ^ last;
    Some(((state >> 8) ^ table[index as usize], index))
}

#[cfg(test)]
thread_local! { static COMMITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compiler::Compiler, lexer::tokenize, parser::Parser, vm::VM};

    fn run(source: &str) -> usize {
        let ast = Parser::new(tokenize(source).unwrap()).parse();
        COMMITS.with(|n| n.set(0));
        VM::new_for_script().execute(Compiler::new().compile(&ast).unwrap()).unwrap();
        COMMITS.with(|n| n.get())
    }

    #[test]
    fn strided_stores_and_scan_preserve_aliases_and_overshoot() {
        assert!(
            run(r#"
            func inspect(n, step) {
                mut b := utf8_encode("aaaaaaaaaaaa")
                let copy := b
                mut i := 1
                while i < n { b[i] = 42; i += step }
                assert_equal(i,13)
                assert_equal(utf8_decode(copy),"aaaaaaaaaaaa")
                assert_equal(utf8_decode(b),"a*aa*aa*aa*a")
                mut count := -1
                mut total := 5
                i = 0
                while i < n {
                    if b[i] == 42 { count += 1; total += i }
                    i += 1
                }
                assert_equal(count,3)
                assert_equal(total,27)
                assert_equal(i,12)
            }
            inspect(12,3)
        "#) >= 2
        );
    }

    #[test]
    fn changing_bound_stride_and_out_of_range_writes_replay() {
        run(r#"
            func inspect() {
                mut b := utf8_encode("aaaaaaaa")
                mut i := 1
                while i < 8 { b[i] = 98; i += i }
                assert_equal(utf8_decode(b),"abbabaaa")
                mut n := 3
                i = 0
                while i < n { if b[i] == 98 { n += 1 }; i += 1 }
                assert_equal(n,6)
                i = 0
                try { while i < 10 { b[i] = 99; i += 1 } } except err {}
                assert_equal(i,8)
                assert_equal(utf8_decode(b),"cccccccc")
            }
            inspect()
        "#);
    }

    #[test]
    fn raw_crc_matches_scalar_across_boundaries() {
        let mut custom = CASTAGNOLI;
        custom[255] ^= 1;
        let data: Vec<u8> = (0..BATCH + 9).map(|i| (i * 37) as u8).collect();
        for table in [&CASTAGNOLI, &custom] {
            for n in [1, 7, 64, 8193, data.len()] {
                let mut state = 0x12345678u32;
                let mut index = 0;
                for &b in &data[..n] {
                    index = state as u8 ^ b;
                    state = (state >> 8) ^ table[index as usize];
                }
                assert_eq!(fold(table, 0x12345678, &data[..n]), Some((state, index)));
            }
        }
        assert_eq!(!fold(&CASTAGNOLI, u32::MAX, b"123456789").unwrap().0, 0xe3069283);
    }

    #[test]
    fn crc_requires_builtin_and_valid_table() {
        let source = r#"
            func work() {
                let table := range(0,256)
                let data := bytes([1,2,3,4])
                mut i := 0
                mut crc := 0
                while i < 4 {
                    let slot := bit_xor(crc % 256,data[i])
                    crc = bit_xor(crc / 256,table[slot])
                    i += 1
                }
                return crc
            }
        "#;
        assert!(run(&format!("{source} assert_equal(work(),4)")) > 0);
        assert_eq!(
            run(&format!("func bit_xor(a,b) {{ return 0 }} {source} assert_equal(work(),0)")),
            0
        );
        assert_eq!(run(&format!("{} assert_equal(work(),4)", source.replace("0,256", "0,8"))), 0);
    }
}
