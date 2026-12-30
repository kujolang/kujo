//! Speculative numeric loops. Lower stack operations to typed registers only
//! after an ordinary iteration has established local types. The scratch
//! registers and arrays are private until a stack-neutral exit. Any miss
//! discards the entire batch and resumes at the original condition.
use super::{
    int, Builtins, BytecodeBindingKind, BytecodeChunk, CallFrame, Constant, Globals, OpCode, Value,
};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Int,
    Float,
}
#[derive(Clone, Copy)]
struct Reg(usize, Kind);

#[derive(Clone, Copy)]
enum Op {
    IAdd,
    ISub,
    IMul,
    IDiv,
    FAdd,
    FSub,
    FMul,
    FDiv,
    Cast,
    Root,
    CopyInt,
    CopyFloat,
    Read,
    Write,
    LessInt,
    LessFloat,
    GreaterFloat,
    NextInt,
    NextFloat,
    Jump,
}

#[derive(Clone, Copy)]
struct Inst {
    op: Op,
    a: usize,
    b: usize,
    dst: usize,
}

#[derive(Default)]
struct Buffer {
    data: Vec<f64>,
    dirty: bool,
}

struct Plan {
    code: Vec<Inst>,
    ints: Vec<i64>,
    floats: Vec<f64>,
    arrays: Vec<Buffer>,
    writes: Vec<Reg>,
}

impl Plan {
    fn emit(&mut self, op: Op, a: usize, b: usize, dst: usize) {
        self.code.push(Inst { op, a, b, dst });
    }

    fn float(&mut self, Reg(index, kind): Reg) -> usize {
        if kind == Kind::Float {
            return index;
        }
        let dst = self.floats.len();
        self.floats.push(0.0);
        self.emit(Op::Cast, index, 0, dst);
        dst
    }

    fn execute(&mut self, frame: &CallFrame, counter: usize, wide: bool) -> Option<bool> {
        use Op::*;
        let f = &mut self.floats;
        let i = &mut self.ints;
        let mut pc = 0;
        // Bound speculation even for loops with no progress. Pause only at
        // the original header, where the VM can resume a subsequent batch.
        for step in 0..8_388_608 {
            let Some(&Inst { op, a, b, dst }) = self.code.get(pc) else { return Some(true) };
            pc += 1;
            match op {
                IAdd => i[dst] = i[a].checked_add(i[b])?,
                ISub => i[dst] = i[a].checked_sub(i[b])?,
                IMul => i[dst] = i[a].checked_mul(i[b])?,
                IDiv => i[dst] = i[a].checked_div(i[b])?,
                FAdd => f[dst] = f[a] + f[b],
                FSub => f[dst] = f[a] - f[b],
                FMul => f[dst] = f[a] * f[b],
                FDiv => {
                    if f[b] == 0.0 {
                        return None;
                    }
                    f[dst] = f[a] / f[b];
                }
                Root => {
                    if f[a] < 0.0 {
                        return None;
                    }
                    f[dst] = f[a].sqrt();
                }
                Cast => f[dst] = i[a] as f64,
                CopyInt => i[dst] = i[a],
                CopyFloat => f[dst] = f[a],
                Read => f[dst] = *self.arrays[a].data.get(usize::try_from(i[b]).ok()?)?,
                Write => {
                    let buf = &mut self.arrays[dst];
                    *buf.data.get_mut(usize::try_from(i[b]).ok()?)? = f[a];
                    buf.dirty = true;
                }
                LessInt => {
                    if i[a] >= i[b] {
                        pc = dst
                    }
                }
                LessFloat => {
                    if !(f[a] < f[b]) {
                        pc = dst
                    }
                }
                GreaterFloat => {
                    if !(f[a] > f[b]) {
                        pc = dst
                    }
                }
                NextInt | NextFloat => {
                    let Value::Array(values) = frame.local_slots.get(a)? else { return None };
                    let Some(value) = values.get(usize::try_from(i[b]).ok()?) else {
                        return Some(true);
                    };
                    match (op, value) {
                        (NextInt, Value::Int(x)) => i[dst] = *x,
                        (NextFloat, Value::Float(x)) => f[dst] = *x,
                        _ => return None,
                    }
                }
                Jump => {
                    if dst == 0 && step >= 262144 && (i[counter] % 256 == 0 || wide) {
                        return Some(false);
                    }
                    pc = dst;
                }
            }
        }
        None
    }

    fn publish(self, frame: &mut CallFrame) {
        for Reg(slot, kind) in self.writes {
            frame.local_slots[slot] = match kind {
                Kind::Int => Value::Int(self.ints[slot]),
                Kind::Float => Value::Float(self.floats[slot]),
            };
        }
        for (slot, buf) in self.arrays.into_iter().enumerate() {
            if !buf.dirty {
                continue;
            }
            let Value::Array(values) = &mut frame.local_slots[slot] else { unreachable!() };
            for (v, n) in Arc::make_mut(values).iter_mut().zip(buf.data) {
                *v = Value::Float(n);
            }
        }
    }
}

pub(super) fn run(
    chunk: &BytecodeChunk,
    start: usize,
    back: usize,
    frame: &mut CallFrame,
    globals: &mut Globals,
    interpreter: &mut Option<Globals>,
) -> Option<usize> {
    use OpCode::*;
    let size = back.checked_sub(start)?;
    if !(10..=512).contains(&size) || frame.local_slots.len() > 512 {
        return None;
    }
    let code = chunk.instructions.get(start..=back)?;
    let (index, limit, iter) = match code {
        [LoadLocal(index), bound, LessThan, JumpIfFalse(exit), Pop, ..]
            if *exit == back + 1 && matches!(chunk.instructions.get(*exit), Some(Pop)) =>
        {
            let limit = match bound {
                LoadConst(k) => match chunk.constants.get(*k)? {
                    Constant::Int(n) => *n,
                    _ => return None,
                },
                LoadLocal(s) => int(frame, *s)?,
                _ => return None,
            };
            (*index, limit, None)
        }
        [LoadLocal(a), LoadLocal(index), ForNext(end), StoreLocal(slot), Pop, ..]
            if *end == back + 1 && index != slot =>
        {
            let Value::Array(values) = frame.local_slots.get(*a)? else { return None };
            (*index, i64::try_from(values.len()).ok()?, Some((*a, *slot)))
        }
        _ => return None,
    };
    let current = int(frame, index)?;
    let finish = if iter.is_some() { back + 1 } else { back + 2 };
    let code = chunk.instructions.get(start..finish)?;
    // Avoid repeatedly trying large unsupported bodies on every back edge.
    if limit.saturating_sub(current) < 16 || (current % 256 != 1 && current % 256 != 0 && size < 64)
    {
        return None;
    }
    if !code.iter().any(|op| match op {
        LoadConst(k) => matches!(chunk.constants.get(*k), Some(Constant::Float(_))),
        LoadLocal(s) => matches!(frame.local_slots.get(*s), Some(Value::Float(_))),
        _ => false,
    }) {
        return None;
    }

    let slots = frame.local_slots.len();
    let mut plan = Plan {
        code: Vec::with_capacity(size),
        ints: vec![0; slots + size + 2],
        floats: vec![0.0; slots + size + 2],
        arrays: (0..slots).map(|_| Buffer::default()).collect(),
        writes: vec![],
    };
    let local = |s: usize| -> Option<Reg> {
        if !*frame.local_slot_initialized.get(s)? {
            return None;
        }
        Some(Reg(
            s,
            match frame.local_slots.get(s)? {
                Value::Int(_) => Kind::Int,
                Value::Float(_) => Kind::Float,
                _ => return None,
            },
        ))
    };
    let mutable =
        |s: usize| frame.local_slot_binding_kinds.get(s) == Some(&BytecodeBindingKind::Mutable);
    let mut stack = Vec::<Reg>::new();
    let mut builtins = Builtins::default();
    let mut labels = vec![None; code.len() + 1];
    let mut targets = Vec::new();
    // Reject oversized copies for short loops.
    let mut array_budget = (limit.abs_diff(current).min(65536) as usize * 4).max(4096);
    let mut pc = 0;
    // Copy every referenced slot's initial value, including destinations
    // whose only store might be skipped by a conditional branch.
    for (s, value) in frame.local_slots.iter().enumerate() {
        match value {
            Value::Int(x) => plan.ints[s] = *x,
            Value::Float(x) => plan.floats[s] = *x,
            _ => {}
        }
    }
    if let Some((a, slot)) = iter {
        if !mutable(slot) || !*frame.local_slot_initialized.get(a)? {
            return None;
        }
        let dest = local(slot)?;
        labels[0] = Some(0);
        plan.emit(if dest.1 == Kind::Int { Op::NextInt } else { Op::NextFloat }, a, index, slot);
        plan.writes.push(dest);
        pc = 5;
    }
    while pc <= size {
        if stack.is_empty() {
            labels[pc] = Some(plan.code.len());
        }
        let tmp = slots + pc;
        let rest = &code[pc..];
        match &rest[0] {
            LoadLocal(s) => {
                stack.push(local(*s)?);
            }
            LoadConst(k) => match chunk.constants.get(*k)? {
                Constant::Int(n) => {
                    plan.ints[tmp] = *n;
                    stack.push(Reg(tmp, Kind::Int));
                }
                Constant::Float(n) => {
                    plan.floats[tmp] = *n;
                    stack.push(Reg(tmp, Kind::Float));
                }
                _ => return None,
            },
            Add | Sub | Mul | Div => {
                let rhs = stack.pop()?;
                let lhs = stack.pop()?;
                let (op, a, b, kind) = if lhs.1 == Kind::Int && rhs.1 == Kind::Int {
                    let op = match rest[0] {
                        Add => Op::IAdd,
                        Sub => Op::ISub,
                        Mul => Op::IMul,
                        _ => Op::IDiv,
                    };
                    (op, lhs.0, rhs.0, Kind::Int)
                } else {
                    let op = match rest[0] {
                        Add => Op::FAdd,
                        Sub => Op::FSub,
                        Mul => Op::FMul,
                        _ => Op::FDiv,
                    };
                    (op, plan.float(lhs), plan.float(rhs), Kind::Float)
                };
                plan.emit(op, a, b, tmp);
                stack.push(Reg(tmp, kind));
            }
            LoadVar(name)
                if matches!(rest.get(1), Some(Call(1)))
                    && matches!(name.as_str(), "sqrt" | "to_float") =>
            {
                if !builtins.resolve(frame, globals, interpreter, name)
                    || !(if name == "sqrt" { builtins.sqrt } else { builtins.to_float })
                {
                    return None;
                }
                let a = plan.float(stack.pop()?);
                if name == "sqrt" {
                    plan.emit(Op::Root, a, 0, tmp);
                    stack.push(Reg(tmp, Kind::Float));
                } else {
                    stack.push(Reg(a, Kind::Float));
                }
                pc += 1;
            }
            IndexGetInPlace(s) | IndexSetInPlace(s) => {
                let Reg(idx, Kind::Int) = stack.pop()? else { return None };
                let buf = plan.arrays.get_mut(*s)?;
                if buf.data.is_empty() {
                    let Value::Array(v) = frame.local_slots.get(*s)? else { return None };
                    if v.is_empty() || !*frame.local_slot_initialized.get(*s)? {
                        return None;
                    }
                    array_budget = array_budget.checked_sub(v.len())?;
                    buf.data.reserve(v.len());
                    for x in v.iter() {
                        let Value::Float(x) = x else { return None };
                        buf.data.push(*x);
                    }
                }
                if matches!(rest[0], IndexGetInPlace(_)) {
                    plan.emit(Op::Read, *s, idx, tmp);
                    stack.push(Reg(tmp, Kind::Float));
                } else {
                    let Reg(value, Kind::Float) = stack.pop()? else { return None };
                    if iter.is_some_and(|(a, _)| a == *s)
                        || !mutable(*s)
                        || !stack.is_empty()
                        || !matches!(rest.get(1), Some(Pop))
                    {
                        return None;
                    }
                    plan.emit(Op::Write, value, idx, *s);
                    pc += 1;
                }
            }
            StoreLocal(s) | DefineLocal(s) => {
                let value = stack.pop()?;
                let dest = local(*s)?;
                if dest.1 != value.1
                    || !stack.is_empty()
                    || !matches!(rest.get(1), Some(Pop))
                    || (matches!(rest[0], StoreLocal(_)) && !mutable(*s))
                {
                    return None;
                }
                // A temporary belongs to exactly one stack expression. Direct
                // its final operation into the destination when possible.
                if value.0 >= slots
                    && plan.code.last().is_some_and(|inst| {
                        inst.dst == value.0
                            && matches!(
                                inst.op,
                                Op::IAdd
                                    | Op::ISub
                                    | Op::IMul
                                    | Op::IDiv
                                    | Op::FAdd
                                    | Op::FSub
                                    | Op::FMul
                                    | Op::FDiv
                                    | Op::Read
                                    | Op::Root
                                    | Op::Cast
                            )
                    })
                {
                    plan.code.last_mut()?.dst = *s;
                } else {
                    plan.emit(
                        if value.1 == Kind::Int { Op::CopyInt } else { Op::CopyFloat },
                        value.0,
                        0,
                        *s,
                    );
                }
                plan.writes.push(dest);
                pc += 1;
            }
            LessThan | GreaterThan => {
                let [_, JumpIfFalse(no), Pop, ..] = rest else { return None };
                let rhs = stack.pop()?;
                let lhs = stack.pop()?;
                let no = no.checked_sub(start)?;
                if !stack.is_empty() || no <= pc || !matches!(code.get(no), Some(Pop)) {
                    return None;
                }
                let (op, a, b) = match (lhs.1, rhs.1, &rest[0]) {
                    (Kind::Int, Kind::Int, LessThan) => (Op::LessInt, lhs.0, rhs.0),
                    (_, _, GreaterThan) if lhs.1 == Kind::Float || rhs.1 == Kind::Float => {
                        (Op::GreaterFloat, plan.float(lhs), plan.float(rhs))
                    }
                    (_, _, LessThan) => (Op::LessFloat, plan.float(lhs), plan.float(rhs)),
                    _ => return None,
                };
                targets.push(plan.code.len());
                plan.emit(op, a, b, no + 1);
                pc += 2;
            }
            Jump(dest) | JumpBack(dest) if stack.is_empty() => {
                targets.push(plan.code.len());
                plan.emit(Op::Jump, 0, 0, dest.checked_sub(start)?);
            }
            Pop if pc > 0 && stack.is_empty() && matches!(code[pc - 1], Jump(_) | JumpBack(_)) => {}
            _ => return None,
        }
        pc += 1;
    }
    if !stack.is_empty() {
        return None;
    }
    labels[code.len()] = Some(plan.code.len());
    for n in targets {
        let dst = &mut plan.code[n].dst;
        *dst = (*labels.get(*dst)?)?;
    }
    let done = plan.execute(frame, index, size >= 64)?;
    plan.publish(frame);
    #[cfg(test)]
    COMMITS.with(|n| n.set(n.get() + 1));
    Some(if done { finish } else { start })
}

#[cfg(test)]
thread_local! {static COMMITS: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};}

#[cfg(test)]
mod tests {
    use super::COMMITS;
    use crate::{compiler::Compiler, interpreter::Value, lexer::tokenize, parser::Parser, vm::VM};

    fn run(source: &str) -> (Result<Value, String>, usize) {
        let ast = Parser::new(tokenize(source).unwrap()).parse();
        let chunk = Compiler::new().compile(&ast).unwrap();
        COMMITS.with(|n| n.set(0));
        let value = VM::new_for_script().execute(chunk);
        (value, COMMITS.with(|n| n.get()))
    }

    #[test]
    fn indexed_floats_keep_snapshots_order_and_types() {
        let source = r#"
            func calculate() {
                mut x := range(0,64)
                mut i := 0
                while i < 64 {
                    x[i] = i + 0.25
                    i += 1
                }
                let before := x
                i = 0
                mut acc := 0.0
                while i < 64 {
                    let factor := (i * (i + 1)) / 2 + 1
                    x[i] = x[i] / factor
                    acc += x[i] * before[i]
                    i += 1
                }
                return [before,x,acc,i]
            }
            return calculate()
        "#;
        let (actual, hits) = run(source);
        assert!(hits > 0);
        let slow = source.replace("i < 64", "i <= 63");
        assert!(Value::equals(&actual.unwrap(), &run(&slow).0.unwrap()));
    }

    #[test]
    fn nested_loops_break_and_private_builtins() {
        let code = r#"
            func calc() {
                mut i := 0
                mut s := 0.0
                while i < 40 {
                    mut j := 0
                    while j < 5 {
                        let x := sqrt(to_float(i + j))
                        if x > 6.0 { break }
                        s += x
                        j += 1
                    }
                    i += 1
                }
                return s
            }
            return calc()
        "#;
        let (fast, hits) = run(code);
        assert!(hits > 0);
        let normal = code.replace("i < 40", "i <= 39");
        assert!(Value::equals(&fast.unwrap(), &run(&normal).0.unwrap()));
        let shadow = "func sqrt(x) {return 2.0}\n".to_owned() + code;
        assert!(matches!(run(&shadow), (Ok(Value::Float(400.0)), 0)));
    }

    #[test]
    fn numeric_iterators_keep_final_state_and_mixed_fallback() {
        let code = r#"
            func score() {
                mut s := 0.0
                for i in range(0,100) {s += i * 0.5}
                return s
            }
            return score()
        "#;
        assert!(matches!(run(code), (Ok(Value::Float(2475.0)), 1)));
        let mixed =
            code.replace("range(0,100)", "[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20.5]");
        assert!(matches!(run(&mixed), (Ok(Value::Float(105.25)), 0)));
    }

    #[test]
    fn failed_speculation_replays_effects_once_at_original_error() {
        let code = r#"
            func work() {
                mut x := [0.0,1.0]
                mut i := 0
                try {
                    while i < 64 {
                        x[0] = x[0] + 1.0
                        let y := 10.0 / (33 - i)
                        i += 1
                    }
                } except err {return [i,x[0]]}
                return null
            }
            return work()
        "#;
        for expr in ["10.0 / (33 - i)", "sqrt(32.0 - i)", "x[i / 17]", "i * 300000000000000000"] {
            let src = code.replace("10.0 / (33 - i)", expr);
            let (actual, hits) = run(&src);
            let expected = run(&src.replace("i < 64", "i <= 63")).0.unwrap();
            assert_eq!(hits, 0);
            assert!(matches!(expected, Value::Array(_)));
            assert!(Value::equals(&actual.unwrap(), &expected));
        }
    }
}
