//! Lower short, left-associated floating expressions once per bytecode
//! location. Never reassociate or contract operations. Resume at the original
//! load if an operand changes type or any intermediate becomes non-finite.
use super::{writable, BytecodeChunk, CallFrame, Constant, OpCode, Value};

#[derive(Clone, Copy)]
enum Binary {
    Add,
    Sub,
    Mul,
}

impl Binary {
    fn decode(op: &OpCode) -> Option<Self> {
        match op {
            OpCode::Add => Some(Self::Add),
            OpCode::Sub => Some(Self::Sub),
            OpCode::Mul => Some(Self::Mul),
            _ => None,
        }
    }

    #[inline]
    fn apply(self, a: f64, b: f64) -> Option<f64> {
        let n = match self {
            Self::Add => a + b,
            Self::Sub => a - b,
            Self::Mul => a * b,
        };
        n.is_finite().then_some(n)
    }
}

#[derive(Clone, Copy)]
enum End {
    Store(usize, bool),
    Above(f64, usize),
}

#[derive(Clone, Copy)]
pub(crate) struct Expression {
    a: u16,
    b: u16,
    first: Binary,
    second: Option<(Binary, u16)>,
    end: End,
}

impl Expression {
    pub(super) fn decode(chunk: &BytecodeChunk, pc: usize) -> Option<Self> {
        use OpCode::*;
        let code = &chunk.instructions;
        let [LoadLocal(a), LoadLocal(b), op, tail @ ..] = &code[pc..] else { return None };
        let (second, tail) = match tail {
            [LoadLocal(c), next, rest @ ..] => {
                (Some((Binary::decode(next)?, u16::try_from(*c).ok()?)), rest)
            }
            _ => (None, tail),
        };
        let end = match tail {
            [store @ (StoreLocal(to) | DefineLocal(to)), Pop, ..] => {
                End::Store(*to, matches!(store, DefineLocal(_)))
            }
            [LoadConst(k), GreaterThan, JumpIfFalse(no), Pop, ..]
                if matches!(code.get(*no), Some(Pop)) =>
            {
                let Constant::Float(n) = chunk.constants.get(*k)? else { return None };
                if !n.is_finite() {
                    return None;
                }
                End::Above(*n, *no + 1)
            }
            _ => return None,
        };
        Some(Self {
            a: u16::try_from(*a).ok()?,
            b: u16::try_from(*b).ok()?,
            first: Binary::decode(op)?,
            second,
            end,
        })
    }

    #[inline]
    pub(super) fn execute(self, frame: &mut CallFrame, pc: usize) -> Option<usize> {
        let read = |slot: u16| match frame.local_slots.get(usize::from(slot))? {
            Value::Float(v) => Some(*v),
            _ => None,
        };
        let mut value = self.first.apply(read(self.a)?, read(self.b)?)?;
        let mut next = pc + 3;
        if let Some((op, slot)) = self.second {
            value = op.apply(value, read(slot)?)?;
            next += 2;
        }
        match self.end {
            End::Above(limit, no) => Some(if value > limit { next + 4 } else { no }),
            End::Store(to, define) => {
                if !define && !writable(frame, to) {
                    return None;
                }
                let Value::Float(dest) = frame.local_slots.get_mut(to)? else { return None };
                *frame.local_slot_initialized.get_mut(to)? = true;
                *dest = value;
                Some(next + 2)
            }
        }
    }
}
