//! Checked arithmetic feeding a branch. Decode each side of a logical
//! expression independently so an untaken right operand is never evaluated.
use super::{int, BytecodeChunk, CallFrame, Compare, Constant, OpCode};

#[derive(Clone, Copy)]
enum Arithmetic {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

#[derive(Clone, Copy)]
enum Limit {
    Slot(u16),
    Literal(i64),
}

// The plan has an entry per instruction. Keep indices compact and decline
// oversized slots instead of increasing the footprint of unrelated entries.
#[derive(Clone, Copy)]
pub(crate) struct Branch {
    lhs: u16,
    rhs: Limit,
    arithmetic: Arithmetic,
    limit: Limit,
    comparison: Compare,
    yes: u16,
    no: u16,
}

impl Branch {
    pub(super) fn decode(chunk: &BytecodeChunk, pc: usize) -> Option<Self> {
        use OpCode::*;
        let code = &chunk.instructions;
        // For the right operand of && the compiler leaves a true constant
        // underneath the comparison, then jumps across the false arm.
        let (start, conjunction) = match code.get(pc)? {
            LoadLocal(_) => (pc, false),
            LoadConst(k) if matches!(chunk.constants.get(*k), Some(Constant::Bool(true))) => {
                (pc + 1, true)
            }
            _ => return None,
        };
        let [LoadLocal(lhs), rhs, op, limit, cmp, tail @ ..] = &code[start..] else {
            return None;
        };
        let branch = if conjunction {
            let [And, Jump(target), ..] = tail else { return None };
            *target
        } else {
            start + 5
        };
        let [JumpIfFalse(no), Pop, ..] = code.get(branch..)? else { return None };
        if !matches!(code.get(*no), Some(Pop)) {
            return None;
        }
        let operand = |load: &OpCode| match load {
            LoadLocal(slot) => Some(Limit::Slot(u16::try_from(*slot).ok()?)),
            LoadConst(k) => {
                let Constant::Int(n) = chunk.constants.get(*k)? else { return None };
                Some(Limit::Literal(*n))
            }
            _ => None,
        };
        Some(Self {
            lhs: u16::try_from(*lhs).ok()?,
            rhs: operand(rhs)?,
            arithmetic: match op {
                Add => Arithmetic::Add,
                Sub => Arithmetic::Sub,
                Mul => Arithmetic::Mul,
                Div => Arithmetic::Div,
                Mod => Arithmetic::Mod,
                _ => return None,
            },
            limit: operand(limit)?,
            comparison: Compare::decode(cmp)?,
            yes: u16::try_from(branch + 2).ok()?,
            no: u16::try_from(*no + 1).ok()?,
        })
    }

    #[inline]
    pub(super) fn next(self, frame: &CallFrame) -> Option<usize> {
        let a = int(frame, self.lhs.into())?;
        let read = |operand| match operand {
            Limit::Slot(slot) => int(frame, slot.into()),
            Limit::Literal(n) => Some(n),
        };
        let b = read(self.rhs)?;
        let limit = read(self.limit)?;
        let result = match self.arithmetic {
            Arithmetic::Add => a.checked_add(b),
            Arithmetic::Sub => a.checked_sub(b),
            Arithmetic::Mul => a.checked_mul(b),
            Arithmetic::Div => a.checked_div(b),
            Arithmetic::Mod => a.checked_rem(b),
        }?;
        Some(usize::from(if self.comparison.test(result, limit) { self.yes } else { self.no }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::{local_ops::LocalOp, Value, VM};

    #[test]
    fn folded_branches_preserve_stack_and_resume_before_failing_arithmetic() {
        use OpCode::*;
        let mut chunk = BytecodeChunk::new();
        chunk.params = vec!["x".into(), "y".into()];
        chunk.local_names = chunk.params.clone();
        chunk.local_count = 2;
        chunk.constants = vec![Constant::Bool(true), Constant::Int(0), Constant::Bool(false)];
        // while x*x <= y && x%y != 0 { ... }
        chunk.instructions = vec![
            LoadLocal(0),
            LoadLocal(0),
            Mul,
            LoadLocal(1),
            LessEqual,
            JumpIfFalse(15),
            Pop,
            LoadConst(0),
            LoadLocal(0),
            LoadLocal(1),
            Mod,
            LoadConst(1),
            NotEqual,
            And,
            Jump(17),
            Pop,
            LoadConst(2),
            JumpIfFalse(21),
            Pop,
            ReturnNone,
            JumpBack(0),
            Pop,
            ReturnNone,
        ];
        for pc in [0, 7] {
            assert!(matches!(chunk.local_ops().unwrap()[pc], LocalOp::ArithmeticBranch(_)));
        }
        let mut vm = VM::new();
        let function = Value::BytecodeFunction {
            chunk,
            captured: Default::default(),
            captured_binding_kinds: Default::default(),
        };
        vm.call_bytecode_function(function, vec![], vec![Value::Int(2), Value::Int(7)]).unwrap();
        vm.stack.push(Value::Int(9));
        for (x, y, expected) in [
            (2, 7, 19),       // both true
            (1, 1, 22),       // right false
            (1, 0, 22),       // left false, remainder must not run
            (0, 0, 7),        // remainder error resumes before true literal
            (i64::MAX, 0, 0), // multiply overflow
        ] {
            vm.ip = 0;
            vm.call_frames[0].local_slots = vec![Value::Int(x), Value::Int(y)];
            let _ = vm.run_local_ops();
            assert_eq!(vm.ip, expected);
            assert!(matches!(vm.stack.as_slice(), [Value::Int(9)]));
        }
        vm.ip = 0;
        vm.call_frames[0].local_slots[0] = Value::Float(3.0);
        let _ = vm.run_local_ops();
        assert_eq!(vm.ip, 0);
    }
}
