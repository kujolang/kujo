//! Stack-neutral integer expressions over private packed arrays. Decode each
//! statement independently, so failures resume before the first load and the
//! original VM remains responsible for negative indices and diagnostics.
use super::{int, put, BytecodeChunk, CallFrame, Compare, Constant, OpCode};

// Keep the counter and accumulator in registers across a bounded span of
// packed cells. A failing operation leaves the current iteration untouched.
// Resume at the original loop test, including on an early comparison hit.
pub(super) fn span(plan: &[super::LocalOp], pc: usize, frame: &mut CallFrame) -> Option<()> {
    use super::{BytecodeBindingKind, Index, LocalOp, Value};
    let LocalOp::CompareConst(i, limit, Compare::Less, _) = *plan.get(pc)? else { return None };
    let start = usize::try_from(int(frame, i)?).ok()?;
    let end = usize::try_from(limit).ok()?.min(start.saturating_add(65536));
    if start >= end {
        return None;
    }
    let (guard, body) = match *plan.get(pc + 5)? {
        LocalOp::Adjacent(g) if usize::from(g.index) == i => (Some(g), usize::from(g.no)),
        _ => (None, pc + 5),
    };
    let LocalOp::MultiplyAdd(op) = *plan.get(body)? else { return None };
    let acc = usize::from(op.acc);
    let mutable = |s| {
        frame.local_slot_initialized.get(s) == Some(&true)
            && frame.local_slot_binding_kinds.get(s) == Some(&BytecodeBindingKind::Mutable)
    };
    if acc == i || !mutable(i) || !mutable(acc) {
        return None;
    }
    let mut x = int(frame, acc)?;
    let tail = body
        + match op.addend {
            Addend::Literal(_) => 13,
            Addend::Cell(..) => 10,
        };
    if !matches!(plan.get(tail), Some(LocalOp::Update(s,1,false)) if *s==i)
        || !matches!(plan.get(tail+5),Some(LocalOp::Jump(back)) if *back==pc)
    {
        return None;
    }
    let mut done = start;
    match op.addend {
        Addend::Literal(b) if guard.is_none() => {
            let LocalOp::Write(a, Index::Slot(index), source) = *plan.get(body + 9)? else {
                return None;
            };
            if index != i || source != acc {
                return None;
            }
            let cells = frame.packed_mut(a)?.get_mut(start..end)?;
            for cell in cells {
                let Some(next) = op.step(x, b) else { break };
                let Ok(value) = u32::try_from(next) else { break };
                *cell = value;
                x = next;
                done += 1;
            }
        }
        Addend::Cell(a, index) if usize::from(index) == i => {
            if guard.is_some_and(|g| g.array != a) {
                return None;
            }
            let cells = frame.packed.get(a.into())?.get(..end)?;
            for pos in start..end {
                let b = i64::from(cells[pos]);
                if pos > 0 && guard.is_some_and(|g| g.comparison.test(cells[pos - 1].into(), b)) {
                    break;
                }
                let Some(next) = op.step(x, b) else { break };
                x = next;
                done += 1;
            }
        }
        _ => return None,
    }
    if done == start {
        return None;
    }
    frame.local_slots[acc] = Value::Int(x);
    frame.local_slots[i] = Value::Int(done as i64);
    Some(())
}

impl MultiplyAdd {
    #[inline]
    fn step(self, x: i64, b: i64) -> Option<i64> {
        let sum = x.checked_mul(self.factor)?.checked_add(b)?;
        if sum >= 0 && self.modulus > 0 && (self.modulus as u64).is_power_of_two() {
            Some(sum & (self.modulus - 1))
        } else {
            sum.checked_rem(self.modulus)
        }
    }
}

#[derive(Clone, Copy)]
enum Addend {
    Literal(i64),
    Cell(u16, u16),
}

#[derive(Clone, Copy)]
pub(crate) struct MultiplyAdd {
    acc: u16,
    factor: i64,
    addend: Addend,
    modulus: i64,
}

fn integer(chunk: &BytecodeChunk, k: usize) -> Option<i64> {
    match chunk.constants.get(k)? {
        Constant::Int(n) => Some(*n),
        _ => None,
    }
}

impl MultiplyAdd {
    pub(super) fn decode(chunk: &BytecodeChunk, pc: usize) -> Option<Self> {
        use OpCode::*;
        let [LoadLocal(x), LoadConst(k), Mul, rest @ ..] = chunk.instructions.get(pc..)? else {
            return None;
        };
        let (addend, tail) = match rest {
            [LoadConst(n), tail @ ..] => (Addend::Literal(integer(chunk, *n)?), tail),
            [LoadLocal(i), IndexGetInPlace(a), tail @ ..] => {
                (Addend::Cell(u16::try_from(*a).ok()?, u16::try_from(*i).ok()?), tail)
            }
            _ => return None,
        };
        let [Add, LoadConst(m), Mod, StoreLocal(to), Pop, ..] = tail else { return None };
        if x != to {
            return None;
        }
        Some(Self {
            acc: u16::try_from(*x).ok()?,
            factor: integer(chunk, *k)?,
            addend,
            modulus: integer(chunk, *m)?,
        })
    }

    #[inline]
    pub(super) fn execute(self, f: &mut CallFrame, pc: usize) -> Option<usize> {
        let acc = usize::from(self.acc);
        let x = int(f, acc)?;
        let (add, width) = match self.addend {
            Addend::Literal(n) => (n, 9),
            Addend::Cell(a, i) => {
                let index = usize::try_from(int(f, i.into())?).ok()?;
                (i64::from(*f.packed.get(a.into())?.get(index)?), 10)
            }
        };
        let result = self.step(x, add)?;
        put(f, acc, result, false)?;
        Some(pc + width)
    }
}

// Guarded comparisons such as i > 0 && values[i-1] > values[i]. Only
// bypass the Boolean stack when both branch targets consume the result.
#[derive(Clone, Copy)]
pub(crate) struct Adjacent {
    index: u16,
    array: u16,
    comparison: Compare,
    no: u16,
}

impl Adjacent {
    pub(super) fn decode(chunk: &BytecodeChunk, pc: usize) -> Option<Self> {
        use OpCode::*;
        let code = &chunk.instructions;
        let [LoadLocal(i), LoadConst(zero), GreaterThan, JumpIfFalse(skip), Pop, LoadConst(yes), LoadLocal(left), LoadConst(one), Sub, IndexGetInPlace(a), LoadLocal(right), IndexGetInPlace(b), cmp, And, Jump(join), Pop, LoadConst(no), JumpIfFalse(exit), Pop, ..] =
            code.get(pc..)?
        else {
            return None;
        };
        if i != left
            || i != right
            || a != b
            || *skip != pc + 15
            || *join != pc + 17
            || !matches!(code.get(*exit), Some(Pop))
            || integer(chunk, *zero)? != 0
            || integer(chunk, *one)? != 1
            || !matches!(chunk.constants.get(*yes), Some(Constant::Bool(true)))
            || !matches!(chunk.constants.get(*no), Some(Constant::Bool(false)))
        {
            return None;
        }
        Some(Self {
            index: u16::try_from(*i).ok()?,
            array: u16::try_from(*a).ok()?,
            comparison: Compare::decode(cmp)?,
            no: u16::try_from(*exit + 1).ok()?,
        })
    }

    #[inline]
    pub(super) fn next(self, f: &CallFrame, pc: usize) -> Option<usize> {
        let i = int(f, self.index.into())?;
        if i > 0 {
            let index = usize::try_from(i).ok()?;
            let cells = f.packed.get(self.array.into())?;
            let right = *cells.get(index)?;
            if self.comparison.test(cells[index - 1].into(), right.into()) {
                return Some(pc + 19);
            }
        }
        Some(self.no.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compiler::Compiler, interpreter::Value, lexer::tokenize, parser::Parser, vm::VM};

    #[test]
    fn span_preserves_values_across_batches_and_packed_fallback() {
        let src = r#"
            func make() {
                mut a := range(0, 66000)
                mut x := 1
                mut i := 0
                while i < 66000 {
                    x = (x * 17 + 9) % 2048
                    a[i] = x
                    i += 1
                }
                return a[65536] + a[65999] + x + i
            }
            return make()
        "#;
        let mut x = 1;
        let mut expected = 66000;
        for i in 0..66000 {
            x = (x * 17 + 9) % 2048;
            if i == 65536 || i == 65999 {
                expected += x;
            }
        }
        assert!(matches!(run(src),Ok(Value::Int(n)) if n==expected+x));
        let wide = src.replace("17 + 9) % 2048", "1 + 10000000) % 5000000000");
        let value = |n: i64| (1 + n * 10000000) % 5000000000;
        let expected = value(65537) + 2 * value(66000) + 66000;
        assert!(matches!(run(&wide),Ok(Value::Int(n)) if n==expected));
    }
    #[test]
    fn packed_ops_require_matching_control_flow() {
        let ast = Parser::new(tokenize(SCAN).unwrap()).parse();
        let chunk = Compiler::new().compile(&ast).unwrap();
        let mut scan = chunk
            .constants
            .iter()
            .find_map(|constant| match constant {
                Constant::Function(f) => Some((**f).clone()),
                _ => None,
            })
            .unwrap();
        let pcs = 0..scan.instructions.len();
        let test = pcs.clone().find(|&pc| Adjacent::decode(&scan, pc).is_some()).unwrap();
        let update = pcs.clone().find(|&pc| MultiplyAdd::decode(&scan, pc).is_some()).unwrap();
        scan.instructions[test + 14] = OpCode::Jump(test);
        scan.instructions[update + 8] = OpCode::StoreLocal(0);
        assert!(Adjacent::decode(&scan, test).is_none());
        assert!(MultiplyAdd::decode(&scan, update).is_none());
    }

    const SCAN: &str = r#"
        func scan() {
            mut a := range(0, 2048)
            mut x := 0
            mut i := 0
            while i < 2048 {
                if i > 0 && a[i-1] > a[i] { return -i }
                x = (x * 13 + a[i]) % 103
                i += 1
            }
            return x
        }
        return scan()
    "#;

    fn run(src: &str) -> Result<Value, String> {
        let ast = Parser::new(tokenize(src).unwrap()).parse();
        let chunk = Compiler::new().compile(&ast).unwrap();
        VM::new_for_script().execute(chunk)
    }

    #[test]
    fn packed_scan_observes_short_circuit_and_first_inversion() {
        let expected = (0..2048).fold(0, |x, i| (x * 13 + i) % 103);
        assert!(matches!(run(SCAN), Ok(Value::Int(n)) if n == expected));
        let inverted = SCAN.replace("mut x", "a[517] = 2 mut x");
        assert!(matches!(run(&inverted), Ok(Value::Int(-517))));
        let literal = SCAN.replace("+ a[i]", "+ 7");
        let expected = (0..2048).fold(0, |x, _| (x * 13 + 7) % 103);
        assert!(matches!(run(&literal), Ok(Value::Int(n)) if n == expected));
    }

    #[test]
    fn packed_scan_retries_failing_expression_in_vm() {
        let overflow = SCAN.replace("* 13", "* 9223372036854775807");
        assert!(run(&overflow).unwrap_err().contains("overflow"));
        let outside = SCAN.replace("i < 2048", "i < 2049");
        assert!(run(&outside).is_err());
    }
}
