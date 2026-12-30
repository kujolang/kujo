//! Lower closed counted reductions to checked integer operations over borrowed
//! input. No operand is published until the entire function returns. A guard
//! miss therefore resumes ordinary bytecode at function entry, including errors.
use super::{BytecodeChunk, Constant, OpCode, Value};
use crate::bytecode::BytecodeBindingKind;

#[derive(Clone, Copy)]
enum Combine {
    Add,
    Sub,
    Mul,
}

#[derive(Clone, Copy)]
pub(super) struct Fold {
    first: i64,
    seed: i64,
    stride: i64,
    modulus: Option<i64>,
    column: Option<i64>,
    combine: Combine,
}

impl Fold {
    pub(super) fn lower(chunk: &BytecodeChunk) -> Option<Self> {
        use OpCode::*;
        if chunk.params.len() != 2
            || !chunk.local_names.starts_with(&chunk.params)
            || chunk.parameter_bindings() != [(Some(0), false), (Some(1), false)]
            || chunk.lexical_self.is_some()
            || !chunk.upvalues.is_empty()
            || !chunk.exception_handlers.is_empty()
            || chunk.call_metadata().requires_closure_vm
            || chunk.is_generator
            || chunk.is_async
        {
            return None;
        }
        let code = chunk.instructions.strip_suffix(&[ReturnNone]).unwrap_or(&chunk.instructions);
        let [LoadConst(init), DefineLocal(counter), Pop, LoadConst(seed), DefineLocal(acc), Pop, LoadLocal(i), LoadLocal(1), LessThan, JumpIfFalse(exit), Pop, body @ .., LoadLocal(step_from), LoadConst(step), Add, StoreLocal(step_to), Pop, JumpBack(6), Pop, LoadLocal(result), Return] =
            code
        else {
            return None;
        };
        let mutable = |slot: usize| {
            slot >= 2
                && slot < chunk.local_count
                && chunk.local_binding_kinds.get(slot) == Some(&BytecodeBindingKind::Mutable)
        };
        if *exit != code.len() - 3
            || counter != i
            || counter != step_from
            || counter != step_to
            || acc != result
            || acc == counter
            || !mutable(*counter)
            || !mutable(*acc)
        {
            return None;
        }
        let integer = |k: usize| match chunk.constants.get(k)? {
            Constant::Int(n) => Some(*n),
            _ => None,
        };
        let (load, op, column) = match body {
            [LoadLocal(sum), load @ .., op, StoreLocal(to), Pop] if sum == acc && to == acc => {
                (load, op, None)
            }
            [load @ .., DefineLocal(row), Pop, LoadLocal(test), JumpIfFalse(skip), Pop, LoadLocal(sum), LoadConst(key), IndexGetInPlace(source), op, StoreLocal(to), Pop, Jump(next), Pop]
                if sum == acc
                    && to == acc
                    && row == test
                    && row == source
                    && *row >= 2
                    && *row < chunk.local_count
                    && row != acc
                    && row != counter
                    && *skip == 11 + body.len() - 1
                    && *next == 11 + body.len() =>
            {
                (load, op, Some(integer(*key)?))
            }
            _ => return None,
        };
        let modulus = match load {
            [LoadLocal(index), IndexGetInPlace(0)] if index == counter => None,
            [LoadLocal(index), LoadConst(m), Mod, IndexGetInPlace(0)] if index == counter => {
                Some(integer(*m).filter(|n| *n > 0)?)
            }
            _ => return None,
        };
        let combine = match op {
            Add => Combine::Add,
            Sub => Combine::Sub,
            Mul => Combine::Mul,
            _ => return None,
        };
        Some(Self {
            first: integer(*init)?,
            seed: integer(*seed)?,
            stride: integer(*step).filter(|s| *s > 0)?,
            modulus,
            column,
            combine,
        })
    }

    pub(super) fn run(&self, args: &[Value]) -> Option<i64> {
        let [input, Value::Int(end)] = args else { return None };
        self.reduce(input, *end)
    }

    fn reduce(&self, input: &Value, end: i64) -> Option<i64> {
        if super::super::hashmap_profile_enabled() {
            return None;
        }
        let mut result = self.seed;
        let mut i = self.first;
        while i < end {
            let key = match self.modulus {
                Some(m) => i % m,
                None => i,
            };
            let value = match self.column {
                None => read_int(input, key)?,
                Some(column) => {
                    let row = borrow(input, key)?;
                    if !row.is_truthy() {
                        i = i.checked_add(self.stride)?;
                        continue;
                    }
                    read_int(row, column)?
                }
            };
            result = match self.combine {
                Combine::Add => result.checked_add(value)?,
                Combine::Sub => result.checked_sub(value)?,
                Combine::Mul => result.checked_mul(value)?,
            };
            i = i.checked_add(self.stride)?;
        }
        Some(result)
    }
}

#[inline]
fn borrow(input: &Value, key: i64) -> Option<&Value> {
    match input {
        Value::Array(values) => {
            let index =
                if key < 0 { i64::try_from(values.len()).ok()?.checked_add(key)? } else { key };
            values.get(usize::try_from(index).ok()?)
        }
        Value::DenseIntDict(values) => values.get(usize::try_from(key).ok()?),
        Value::IntDict(values) => values.get(&key),
        Value::Dict(values) => values.get(itoa::Buffer::new().format(key)),
        _ => None,
    }
}

#[inline]
fn read_int(input: &Value, key: i64) -> Option<i64> {
    match input {
        Value::IntDict(values) => values.get_int(&key),
        Value::DenseIntDictIntFull(values) => values.get(usize::try_from(key).ok()?).copied(),
        Value::DenseIntDictInt(values) => *values.get(usize::try_from(key).ok()?)?,
        _ => match borrow(input, key)? {
            Value::Int(n) => Some(*n),
            _ => None,
        },
    }
}

// The compiler emits the unfused loop after this guard. Keep all slot writes
// together after a successful reduction so failures resume at the original PC.
pub(in crate::vm) fn try_indexed_sum(
    slots: &mut [Value],
    kinds: &[BytecodeBindingKind],
    input: usize,
    sum: usize,
    index: usize,
    limit: usize,
) -> bool {
    if sum == index
        || [sum, index].iter().any(|&slot| {
            slot == input || slot == limit || kinds.get(slot) != Some(&BytecodeBindingKind::Mutable)
        })
    {
        return false;
    }
    let (Some(source), Some(Value::Int(seed)), Some(Value::Int(first)), Some(Value::Int(end))) =
        (slots.get(input), slots.get(sum), slots.get(index), slots.get(limit))
    else {
        return false;
    };
    let end = *end;
    if *first >= end {
        return true;
    }
    let fold = Fold {
        first: *first,
        seed: *seed,
        stride: 1,
        modulus: None,
        column: None,
        combine: Combine::Add,
    };
    let Some(value) = fold.reduce(source, end) else {
        return false;
    };
    slots[sum] = Value::Int(value);
    slots[index] = Value::Int(end);
    true
}
