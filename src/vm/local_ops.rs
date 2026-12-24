//! Stack-neutral local operations for the default bytecode dispatch loop.
//! Each entry starts at an original instruction boundary. No stack, frame,
//! or binding changes occur on a guard miss. The VM resumes at that exact PC.
use super::{
    measurement, BytecodeBindingKind, BytecodeChunk, CallFrame, Constant, Interpreter, Metric,
    OpCode, Value, VM,
};
use std::sync::Arc;
mod buckets;

#[derive(Clone, Copy)]
pub(crate) enum LocalOp {
    Stop,
    LengthLess(usize, usize, usize),
    Push(usize, usize, usize),
    Jump(usize),
    Bool(usize, usize),
    LessConst(usize, i64, usize),
    GreaterConst(usize, i64, usize),
    AddLocal(usize, usize),
    MulMod(usize, i64, i64),
    ModOffset(usize, usize, i64, usize),
    CopyCell(usize, usize, usize),
    WriteConst(usize, usize, i64),
    Compare(usize, usize, Compare, usize),
    Update(usize, i64, bool),
    SetInt(usize, i64),
    Read(usize, usize, usize, bool),
    Write(usize, Index, usize),
    Test(usize, usize, i64, usize),
    Iterate(usize, usize, usize),
    Next(usize, usize, usize, usize),
}

#[derive(Clone, Copy)]
pub(crate) enum Index {
    Slot(usize),
    Immediate(usize),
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
            [LoadLocal(i), LoadLocal(a), LoadVar(name), Call(1), LessThan, JumpIfFalse(dest), Pop, ..]
                if name == "len" && pops(*dest) =>
            {
                LocalOp::LengthLess(*i, *a, *dest + 1)
            }
            [LoadLocal(a), LoadLocal(v), LoadVar(name), TryAppendAssign(crate::bytecode::MutationBinding::Local(to), end), ..]
                if name == "push" && a == to =>
            {
                LocalOp::Push(*a, *v, *end)
            }
            [Jump(dest) | JumpBack(dest), ..] => LocalOp::Jump(*dest),
            [LoadLocal(slot), JumpIfFalse(dest), Pop, ..] if pops(*dest) => {
                LocalOp::Bool(*slot, *dest + 1)
            }
            [LoadLocal(a), LoadConst(k), GreaterThan, JumpIfFalse(dest), Pop, ..]
                if pops(*dest) =>
            {
                let Constant::Int(rhs) = chunk.constants.get(*k)? else { return None };
                LocalOp::GreaterConst(*a, *rhs, *dest + 1)
            }
            [LoadLocal(a), LoadLocal(b), Add, StoreLocal(dst), Pop, ..] if a == dst => {
                LocalOp::AddLocal(*a, *b)
            }
            [LoadLocal(a), LoadConst(m), Mul, LoadConst(d), Mod, StoreLocal(dst), Pop, ..]
                if a == dst =>
            {
                let Constant::Int(m) = chunk.constants.get(*m)? else { return None };
                let Constant::Int(d) = chunk.constants.get(*d)? else { return None };
                LocalOp::MulMod(*a, *m, *d)
            }
            [LoadLocal(a), LoadLocal(b), LoadConst(k), Add, Mod, DefineLocal(dst), Pop, ..] => {
                let Constant::Int(k) = chunk.constants.get(*k)? else { return None };
                LocalOp::ModOffset(*a, *b, *k, *dst)
            }
            [LoadLocal(i), IndexGetInPlace(a), LoadLocal(j), IndexSetInPlace(b), Pop, ..]
                if a == b =>
            {
                LocalOp::CopyCell(*a, *i, *j)
            }
            [LoadConst(k), LoadLocal(i), IndexSetInPlace(a), Pop, ..] => {
                let Constant::Int(v) = chunk.constants.get(*k)? else { return None };
                LocalOp::WriteConst(*a, *i, *v)
            }
            [LoadLocal(a), LoadConst(k), LessThan, JumpIfFalse(dest), Pop, ..] if pops(*dest) => {
                let Constant::Int(rhs) = chunk.constants.get(*k)? else { return None };
                LocalOp::LessConst(*a, *rhs, *dest + 1)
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
            [LoadLocal(v), LoadLocal(i), IndexSetInPlace(a), Pop, ..] => {
                LocalOp::Write(*a, Index::Slot(*i), *v)
            }
            [LoadLocal(v), LoadConst(k), IndexSetInPlace(a), Pop, ..] => {
                let Constant::Int(index) = chunk.constants.get(*k)? else { return None };
                LocalOp::Write(*a, Index::Immediate(usize::try_from(*index).ok()?), *v)
            }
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

type Globals = Arc<std::sync::Mutex<super::Environment>>;

// Only these operations call builtins. A local plan cannot change named
// bindings, invoke user code or switch frames. No proof survives its exit.
#[derive(Default)]
struct Builtins {
    private: Option<bool>,
    length: bool,
    push: bool,
    iterable: bool,
}

impl Builtins {
    fn resolve(
        &mut self,
        frame: &CallFrame,
        globals: &mut Globals,
        interpreter_globals: &mut Option<Globals>,
        name: &str,
    ) -> bool {
        // LoadGlobal skips the frame; LoadVar also searches captures and locals.
        if name != "__vm_for_iterable"
            && (frame.captured.contains_key(name) || frame.locals.contains_key(name))
        {
            return false;
        }
        let private = *self.private.get_or_insert_with(|| {
            // Temporarily release the VM's own duplicate handle. get_mut
            // rejects external strong AND weak owners atomically. Restore
            // the interpreter handle before any lookup or fallible operation.
            let duplicate = interpreter_globals.as_ref().is_some_and(|g| Arc::ptr_eq(g, globals));
            if duplicate {
                drop(interpreter_globals.take());
            }
            let unique = Arc::get_mut(globals).is_some();
            if duplicate {
                *interpreter_globals = Some(Arc::clone(globals));
            }
            unique
        });
        let Ok(env) = globals.lock() else { return false };
        if !env.module_native_is_unshadowed(name)
            && (env.contains_binding(name) || !Interpreter::is_builtin_name(name))
        {
            return false;
        }
        if private && !env.has_live_capture() {
            match name {
                "len" => self.length = true,
                "push" => self.push = true,
                "__vm_for_iterable" => self.iterable = true,
                _ => unreachable!(),
            }
        }
        true
    }
}

impl VM {
    // Enter only on a taken back edge, outside JIT, tracing and cancellable
    // execution. A bounded group gives control back to normal dispatch even
    // when malformed bytecode contains a cycle made only of jumps.
    pub(super) fn run_local_ops(&mut self) -> Option<()> {
        use LocalOp::*;
        let frame = self.call_frames.last_mut()?;
        let plan = self.chunk.local_ops()?;
        if counted_stores(plan, self.ip, frame).is_some()
            || buckets::run(&self.chunk, self.ip, frame).is_some()
        {
            return Some(());
        }
        let mut builtins = Builtins::default();
        for _ in 0..1024 {
            let pc = self.ip;
            self.ip = match *plan.get(pc)? {
                Stop => return None,
                LengthLess(i, a, no) => {
                    let left = int(frame, i)?;
                    let len = Self::sequence_len(frame.local_slots.get(a)?)?;
                    if !builtins.length
                        && !builtins.resolve(
                            frame,
                            &mut self.globals,
                            &mut self.interpreter.vm_globals,
                            "len",
                        )
                    {
                        return None;
                    }
                    self.interpreter.env.flush_indexed_publication();
                    measurement::add(Metric::Calls, 1);
                    if left < len {
                        pc + 7
                    } else {
                        no
                    }
                }
                Push(a, v, end) => {
                    // Both arguments are plain local loads. Nothing can rebind
                    // the destination between reading it and TryAppendAssign.
                    let item = int(frame, v)?;
                    if frame.local_slot_binding_kinds.get(a) != Some(&BytecodeBindingKind::Mutable)
                        || (!builtins.push
                            && !builtins.resolve(
                                frame,
                                &mut self.globals,
                                &mut self.interpreter.vm_globals,
                                "push",
                            ))
                    {
                        return None;
                    }
                    let Value::Array(items) = frame.local_slots.get_mut(a)? else { return None };
                    Arc::make_mut(items).push(Value::Int(item));
                    end
                }
                Jump(target) => target,
                Bool(slot, no) => {
                    let Value::Bool(b) = frame.local_slots.get(slot)? else { return None };
                    if *b {
                        pc + 3
                    } else {
                        no
                    }
                }
                GreaterConst(a, rhs, no) => {
                    if int(frame, a)? > rhs {
                        pc + 5
                    } else {
                        no
                    }
                }
                AddLocal(a, b) => {
                    let result = int(frame, a)?.checked_add(int(frame, b)?)?;
                    put(frame, a, result, false)?;
                    pc + 5
                }
                MulMod(a, m, d) => {
                    let result = int(frame, a)?.checked_mul(m)?.checked_rem(d)?;
                    put(frame, a, result, false)?;
                    pc + 7
                }
                ModOffset(a, b, k, dst) => {
                    let result = int(frame, a)?.checked_rem(int(frame, b)?.checked_add(k)?)?;
                    put(frame, dst, result, true)?;
                    pc + 7
                }
                CopyCell(a, i, j) => {
                    let src = usize::try_from(int(frame, i)?).ok()?;
                    let dest = usize::try_from(int(frame, j)?).ok()?;
                    let cells = frame.packed_mut(a)?;
                    let x = *cells.get(src)?;
                    *cells.get_mut(dest)? = x;
                    pc + 5
                }
                WriteConst(a, i, x) => {
                    let index = usize::try_from(int(frame, i)?).ok()?;
                    *frame.packed_mut(a)?.get_mut(index)? = u32::try_from(x).ok()?;
                    pc + 4
                }
                LessConst(a, rhs, no) => {
                    if int(frame, a)? < rhs {
                        pc + 5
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
                    let x = if let Some(buf) = frame.packed.get(a) {
                        i64::from(*buf.get(usize::try_from(int(frame, i)?).ok()?)?)
                    } else {
                        let Value::Int(x) = indexed(frame, a, i)? else { return None };
                        *x
                    };
                    put(frame, to, x, define)?;
                    pc + 4
                }
                Write(a, i, v) => {
                    if frame.local_slot_binding_kinds.get(a) != Some(&BytecodeBindingKind::Mutable)
                    {
                        return None;
                    }
                    let index = match i {
                        Index::Slot(slot) => usize::try_from(int(frame, slot)?).ok()?,
                        Index::Immediate(n) => n,
                    };
                    let value = int(frame, v)?;
                    if let Some(buf) = frame.packed_mut(a) {
                        *buf.get_mut(index)? = u32::try_from(value).ok()?;
                        self.ip = pc + 4;
                        continue;
                    }
                    let Value::Array(items) = frame.local_slots.get_mut(a)? else { return None };
                    if !matches!(items.get(index), Some(Value::Int(_))) {
                        return None;
                    }
                    // No guard follows the detach. Cloning is required if an alias
                    // or iterator snapshot is still live at this instruction.
                    let Value::Int(dest) = &mut Arc::make_mut(items)[index] else {
                        unreachable!("checked integer element")
                    };
                    *dest = value;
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
                    if !builtins.iterable
                        && !builtins.resolve(
                            frame,
                            &mut self.globals,
                            &mut self.interpreter.vm_globals,
                            "__vm_for_iterable",
                        )
                    {
                        return None;
                    }
                    let row = Arc::clone(row);
                    let initialized = frame.local_slot_initialized.get_mut(to)?;
                    measurement::add(Metric::Calls, 1);
                    self.interpreter.env.flush_indexed_publication();
                    match &mut frame.local_slots[to] {
                        Value::Array(previous) => *previous = row,
                        slot => *slot = Value::Array(row),
                    }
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

// The caller has already validated the index. For a shared vector, construct
// scalar elements directly in the new buffer. Cloning other variants retains
// the ordinary nested sharing, including references held by the RHS.
#[inline]
pub(super) fn write_element(items: &mut Arc<Vec<Value>>, index: usize, value: Value) {
    if Arc::strong_count(items) > 1 && matches!(items.first(), Some(Value::Int(_))) {
        *items = Arc::new(copy_values(items));
    }
    let dest = &mut Arc::make_mut(items)[index];
    if let (Value::Int(old), Value::Int(new)) = (&mut *dest, &value) {
        *old = *new;
    } else {
        *dest = value;
    }
}

#[cold]
fn copy_values(items: &[Value]) -> Vec<Value> {
    let mut copy = Vec::with_capacity(items.len());
    for item in items {
        if let Value::Int(n) = item {
            copy.push(Value::Int(*n));
        } else {
            copy.push(item.clone());
        }
    }
    copy
}

#[test]
fn scalar_detach_keeps_mixed_values_and_nested_aliases() {
    let child = Value::array(vec![Value::Int(7)]);
    let mut a = Arc::new(vec![Value::Int(1), child, Value::Bool(true)]);
    let snapshot = a.clone();
    write_element(&mut a, 0, Value::Int(9));
    assert!(matches!(snapshot[0], Value::Int(1)));
    assert!(matches!(a[0], Value::Int(9)));
    assert!(matches!(a[2], Value::Bool(true)));
    let (Value::Array(x), Value::Array(y)) = (&a[1], &snapshot[1]) else { panic!() };
    assert!(Arc::ptr_eq(x, y));
    let ptr = Arc::as_ptr(&a);
    write_element(&mut a, 1, Value::Null);
    assert_eq!(ptr, Arc::as_ptr(&a));
    assert!(matches!(snapshot[1], Value::Array(_)));
}

#[test]
fn builtin_proofs_are_private_and_do_not_escape_dispatch() {
    let frame = CallFrame {
        return_ip: 0,
        stack_offset: 0,
        locals: Default::default(),
        locals_binding_kinds: Default::default(),
        local_slots: vec![],
        local_slot_binding_kinds: vec![],
        local_slot_initialized: vec![],
        captured: Default::default(),
        captured_binding_kinds: Default::default(),
        packed: Default::default(),
        captured_slots: vec![],
        prev_chunk: None,
    };
    let mut globals = Arc::new(std::sync::Mutex::new(super::Environment::new()));
    let mut duplicate = Some(globals.clone());
    let weak = Arc::downgrade(&globals);
    let mut shared = Builtins::default();
    assert!(shared.resolve(&frame, &mut globals, &mut duplicate, "len"));
    assert!(!shared.length);
    assert!(Arc::ptr_eq(&globals, duplicate.as_ref().unwrap()));
    drop(weak);
    let external = globals.clone();
    let mut shared = Builtins::default();
    assert!(shared.resolve(&frame, &mut globals, &mut duplicate, "push"));
    assert!(!shared.push);
    drop(external);
    let mut private = Builtins::default();
    assert!(private.resolve(&frame, &mut globals, &mut duplicate, "len"));
    assert!(private.length);
    assert!(Arc::ptr_eq(&globals, duplicate.as_ref().unwrap()));
    globals.lock().unwrap().define("len".to_owned(), Value::Int(1));
    assert!(!Builtins::default().resolve(&frame, &mut globals, &mut duplicate, "len"));
}

// Execute a bounded run of counted stores. Only a comparison, one plain
// indexed store, a checked counter update and the back edge are permitted.
// No call, rebind, capture or alias creation can intervene. A miss leaves
// the PC at the loop test, with exactly the finished iterations committed.
#[inline(never)]
fn counted_stores(plan: &[LocalOp], pc: usize, frame: &mut CallFrame) -> Option<()> {
    use LocalOp::*;
    let ops = plan.get(pc..)?;
    let Write(array, index, source) = *ops.get(5)? else { return None };
    let Update(counter, step, subtract) = *ops.get(9)? else { return None };
    if !matches!(ops.get(14), Some(Jump(target)) if *target == pc)
        || frame.local_slot_binding_kinds.get(array) != Some(&BytecodeBindingKind::Mutable)
        || frame.local_slot_binding_kinds.get(counter) != Some(&BytecodeBindingKind::Mutable)
        || frame.local_slot_initialized.get(counter) != Some(&true)
    {
        return None;
    }
    let limit = match ops[0] {
        LessConst(slot, n, _) if slot == counter => n,
        Compare(slot, other, self::Compare::Less, _) if slot == counter && other != counter => {
            int(frame, other)?
        }
        _ => return None,
    };
    let start = int(frame, counter)?;
    if start >= limit || step == 0 {
        return None;
    }
    let fixed_index = match index {
        Index::Immediate(i) => Some(i),
        Index::Slot(i) if i != counter => Some(usize::try_from(int(frame, i)?).ok()?),
        _ => None,
    };
    let value = int(frame, source)?;
    let Value::Array(items) = frame.local_slots.get_mut(array)? else { return None };
    let items = Arc::get_mut(items)?;
    let mut current = start;
    for _ in 0..256 {
        if current >= limit {
            break;
        }
        let next = if subtract { current.checked_sub(step) } else { current.checked_add(step) };
        let Some(next) = next else { break };
        let Some(i) = fixed_index.or_else(|| usize::try_from(current).ok()) else { break };
        let Some(Value::Int(dest)) = items.get_mut(i) else { break };
        *dest = if source == counter { current } else { value };
        current = next;
    }
    if current == start {
        return None;
    }
    // Counter and array are distinct by their checked types above.
    let Value::Int(n) = &mut frame.local_slots[counter] else { unreachable!() };
    *n = current;
    Some(())
}
