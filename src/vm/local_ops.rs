//! Stack-neutral local operations for the default bytecode dispatch loop.
//! Each entry starts at an original instruction boundary. No stack, frame,
//! or binding changes occur on a guard miss. The VM resumes at that exact PC.
use super::{
    measurement, BytecodeBindingKind, BytecodeChunk, CallFrame, Constant, Interpreter, Metric,
    OpCode, Value, VM,
};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub(crate) enum LocalOp {
    Stop,
    Jump(usize),
    Bool(usize, usize),
    Compare(usize, usize, Compare, usize),
    Update(usize, i64, bool),
    SetInt(usize, i64),
    Read(usize, usize, usize, bool),
    Write(usize, usize, usize),
    Test(usize, usize, i64, usize),
    Iterate(usize, usize, usize),
    Next(usize, usize, usize, usize),
}

#[derive(Clone, Copy)]
pub(crate) enum Compare {
    Less,
    Equal,
    Different,
}

pub(crate) fn decode(chunk: &BytecodeChunk) -> Option<Arc<[LocalOp]>> {
    use OpCode::*;
    let code = &chunk.instructions;
    // Bound metadata on generated straight-line programs and very large chunks.
    if code.len() > 16384
        || !code.iter().any(|op| matches!(op, IndexGetInPlace(_) | IndexSetInPlace(_) | ForNext(_)))
    {
        return None;
    }
    let pops = |pc: usize| matches!(code.get(pc), Some(Pop));
    let decode_at = |pc: usize| -> Option<LocalOp> {
        Some(match &code[pc..] {
            [Jump(dest) | JumpBack(dest), ..] => LocalOp::Jump(*dest),
            [LoadLocal(slot), JumpIfFalse(dest), Pop, ..] if pops(*dest) => {
                LocalOp::Bool(*slot, *dest + 1)
            }
            [LoadLocal(a), LoadLocal(b), op, JumpIfFalse(dest), Pop, ..] if pops(*dest) => {
                let cmp = match op {
                    LessThan => Compare::Less,
                    Equal => Compare::Equal,
                    NotEqual => Compare::Different,
                    _ => return None,
                };
                LocalOp::Compare(*a, *b, cmp, *dest + 1)
            }
            [LoadLocal(slot), LoadConst(k), op @ (Add | Sub), StoreLocal(to), Pop, ..]
                if slot == to =>
            {
                let Constant::Int(rhs) = chunk.constants.get(*k)? else { return None };
                LocalOp::Update(*slot, *rhs, matches!(op, Sub))
            }
            [LoadConst(k), StoreLocal(dest), Pop, ..] => {
                let Constant::Int(v) = chunk.constants.get(*k)? else { return None };
                LocalOp::SetInt(*dest, *v)
            }
            [LoadLocal(i), IndexGetInPlace(a), op @ (StoreLocal(dest) | DefineLocal(dest)), Pop, ..] => {
                LocalOp::Read(*a, *i, *dest, matches!(op, DefineLocal(_)))
            }
            [LoadLocal(v), LoadLocal(i), IndexSetInPlace(a), Pop, ..] => LocalOp::Write(*a, *i, *v),
            [LoadLocal(i), IndexGetInPlace(a), LoadConst(k), Equal, JumpIfFalse(dest), Pop, ..]
                if pops(*dest) =>
            {
                let Constant::Int(rhs) = chunk.constants.get(*k)? else { return None };
                LocalOp::Test(*a, *i, *rhs, *dest + 1)
            }
            [LoadLocal(i), IndexGetInPlace(a), LoadGlobal(name), Call(1), StoreLocal(dest), Pop, ..]
                if name == "__vm_for_iterable" =>
            {
                LocalOp::Iterate(*a, *i, *dest)
            }
            [LoadLocal(a), LoadLocal(i), ForNext(end), StoreLocal(dest), Pop, ..] => {
                LocalOp::Next(*a, *i, *dest, *end)
            }
            _ => return None,
        })
    };
    let ops: Vec<_> = (0..code.len()).map(|pc| decode_at(pc).unwrap_or(LocalOp::Stop)).collect();
    Some(ops.into())
}

#[inline]
fn int(frame: &CallFrame, slot: usize) -> Option<i64> {
    if let Value::Int(n) = frame.local_slots.get(slot)? {
        Some(*n)
    } else {
        None
    }
}

#[inline]
fn indexed(frame: &CallFrame, array: usize, index: usize) -> Option<&Value> {
    let i = usize::try_from(int(frame, index)?).ok()?;
    let Value::Array(v) = frame.local_slots.get(array)? else { return None };
    v.get(i)
}

#[inline]
fn writable(f: &CallFrame, dest: usize) -> bool {
    f.local_slot_initialized.get(dest) == Some(&false)
        || f.local_slot_binding_kinds.get(dest) == Some(&BytecodeBindingKind::Mutable)
}

#[inline]
fn put(f: &mut CallFrame, dest: usize, n: i64, define: bool) -> Option<()> {
    if !define && !writable(f, dest) {
        return None;
    }
    let initialized = f.local_slot_initialized.get_mut(dest)?;
    let slot = f.local_slots.get_mut(dest)?;
    match slot {
        Value::Int(x) => *x = n,
        Value::Null => *slot = Value::Int(n),
        _ => return None,
    }
    *initialized = true;
    Some(())
}

impl VM {
    // Enter only on a taken back edge, outside JIT, tracing and cancellable
    // execution. A bounded group gives control back to normal dispatch even
    // when malformed bytecode contains a cycle made only of jumps.
    pub(super) fn run_local_ops(&mut self) -> Option<()> {
        use LocalOp::*;
        let frame = self.call_frames.last_mut()?;
        let plan = self.chunk.local_ops()?;
        for _ in 0..1024 {
            let pc = self.ip;
            self.ip = match *plan.get(pc)? {
                Stop => return None,
                Jump(target) => target,
                Bool(slot, no) => {
                    let Value::Bool(b) = frame.local_slots.get(slot)? else { return None };
                    if *b {
                        pc + 3
                    } else {
                        no
                    }
                }
                Compare(a, b, op, no) => {
                    let (a, b) = (int(frame, a)?, int(frame, b)?);
                    let yes = match op {
                        self::Compare::Less => a < b,
                        self::Compare::Equal => a == b,
                        self::Compare::Different => a != b,
                    };
                    if yes {
                        pc + 5
                    } else {
                        no
                    }
                }
                Update(slot, rhs, sub) => {
                    let x = int(frame, slot)?;
                    let n = if sub { x.checked_sub(rhs) } else { x.checked_add(rhs) }?;
                    put(frame, slot, n, false)?;
                    pc + 5
                }
                SetInt(slot, x) => {
                    put(frame, slot, x, false)?;
                    pc + 3
                }
                Read(a, i, to, define) => {
                    let Value::Int(x) = indexed(frame, a, i)? else { return None };
                    put(frame, to, *x, define)?;
                    pc + 4
                }
                Write(a, i, v) => {
                    if frame.local_slot_binding_kinds.get(a) != Some(&BytecodeBindingKind::Mutable)
                    {
                        return None;
                    }
                    let index = usize::try_from(int(frame, i)?).ok()?;
                    let value = int(frame, v)?;
                    let Value::Array(items) = frame.local_slots.get_mut(a)? else { return None };
                    if !matches!(items.get(index), Some(Value::Int(_))) {
                        return None;
                    }
                    // No guard follows the detach. Cloning is required if an alias
                    // or iterator snapshot is still live at this instruction.
                    Arc::make_mut(items)[index] = Value::Int(value);
                    pc + 4
                }
                Test(a, i, rhs, no) => {
                    let Value::Int(x) = indexed(frame, a, i)? else { return None };
                    if *x == rhs {
                        pc + 6
                    } else {
                        no
                    }
                }
                Iterate(a, i, to) => {
                    if !writable(frame, to)
                        || !matches!(frame.local_slots.get(to)?, Value::Array(_) | Value::Null)
                    {
                        return None;
                    }
                    let Value::Array(row) = indexed(frame, a, i)? else { return None };
                    // LoadGlobal followed by Call(1). Recheck the binding at
                    // every call, including when a module default is shadowed.
                    const NAME: &str = "__vm_for_iterable";
                    {
                        let env = self.globals.lock().ok()?;
                        if !env.module_native_is_unshadowed(NAME)
                            && (env.contains_binding(NAME) || !Interpreter::is_builtin_name(NAME))
                        {
                            return None;
                        }
                    }
                    let row = Arc::clone(row);
                    let initialized = frame.local_slot_initialized.get_mut(to)?;
                    measurement::add(Metric::Calls, 1);
                    self.interpreter.env.flush_indexed_publication();
                    frame.local_slots[to] = Value::Array(row);
                    *initialized = true;
                    pc + 6
                }
                Next(a, i, to, end) => {
                    let index = usize::try_from(int(frame, i)?).ok()?;
                    let Value::Array(items) = frame.local_slots.get(a)? else { return None };
                    match items.get(index) {
                        None => end,
                        Some(Value::Int(x)) => {
                            put(frame, to, *x, false)?;
                            pc + 5
                        }
                        _ => return None,
                    }
                }
            };
        }
        Some(())
    }
}

#[test]
fn editing_a_chunk_invalidates_only_its_own_plan() {
    use OpCode::*;
    let mut chunk = BytecodeChunk::new();
    chunk.instructions = vec![LoadLocal(1), IndexGetInPlace(0), DefineLocal(2), Pop];
    let original = chunk.clone();
    assert!(matches!(chunk.local_ops().unwrap()[0], LocalOp::Read(0, 1, 2, true)));
    chunk.instructions[3] = LoadLocal(2);
    assert!(matches!(chunk.local_ops().unwrap()[0], LocalOp::Stop));
    assert!(matches!(original.local_ops().unwrap()[0], LocalOp::Read(0, 1, 2, true)));
}
