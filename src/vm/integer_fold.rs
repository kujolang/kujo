//! Lower private script reductions to checked integer operations. Only the
//! scalar result escapes. This path neither reopens input nor performs IO.
//! Reject the entire plan before publishing anything on any guard miss.
use super::{BytecodeBindingKind as Kind, Constant, Environment, Interpreter, OpCode, VM};
use crate::bytecode::MutationBinding;
use std::collections::HashMap;
use OpCode::*;

type Slot = usize;

#[derive(Clone, Copy, PartialEq)]
struct Cell {
    map: usize,
    key: Slot,
}

#[derive(Clone, Copy)]
enum Operand {
    Reserved,
    Int(Slot),
    Decimal(Slot),
    Map(usize),
    Present(Cell, bool),
}
impl Operand {
    fn int(self) -> Option<Slot> {
        if let Self::Int(n) = self {
            Some(n)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
enum Step {
    Copy(Slot, Slot),
    Plus(Slot, Slot, Slot),
    Minus(Slot, Slot, Slot),
    Times(Slot, Slot, Slot),
    Read(Cell, Slot, Option<Slot>),
    Write(Cell, Slot),
    // Test and borrow the same entry. The branch may only reuse the
    // value before any mutation of the map or key.
    Guard(Cell, bool, Slot, usize),
    AddPresent(Cell, Slot),
    Init(Cell, Slot),
    Increment(Cell, Option<Slot>, Slot),
}

#[derive(Default)]
struct Table {
    // Only allocate a bounded dense window. Outliers never resize it.
    dense: Vec<Option<i64>>,
    sparse: HashMap<i64, i64>,
}

impl Table {
    #[inline]
    fn read(&self, key: i64) -> Option<i64> {
        match self.dense.get(usize::try_from(key).unwrap_or(usize::MAX)) {
            Some(n) => *n,
            None => self.sparse.get(&key).copied(),
        }
    }

    #[inline]
    fn update(&mut self, key: i64, apply: impl FnOnce(Option<i64>) -> Option<i64>) -> Option<()> {
        if let Some(n) = self.dense.get_mut(usize::try_from(key).unwrap_or(usize::MAX)) {
            *n = Some(apply(*n)?);
        } else {
            use std::collections::hash_map::Entry;
            match self.sparse.entry(key) {
                Entry::Occupied(mut e) => {
                    let n = apply(Some(*e.get()))?;
                    e.insert(n);
                }
                Entry::Vacant(e) => {
                    e.insert(apply(None)?);
                }
            }
        }
        Some(())
    }
}

#[derive(Default)]
struct Plan {
    slots: Vec<i64>,
    maps: Vec<Table>,
    steps: Vec<Step>,
}

impl Plan {
    fn slot(&mut self, n: i64) -> Slot {
        self.slots.push(n);
        self.slots.len() - 1
    }

    fn execute(mut self, input: &[i64], item: Slot, result: Slot) -> Option<i64> {
        // Common reductions use ahead-of-time native loops with no
        // per-element instruction dispatch. Keep operation order and bail
        // out on the first overflow, including intermediate products.
        match self.steps.as_slice() {
            [Step::Plus(t, a, b), Step::Copy(d, s)]
                if t == s && a == d && *d == result && *b == item =>
            {
                return input.iter().try_fold(self.slots[result], |n, &x| n.checked_add(x));
            }
            [Step::Times(p, x, y), Step::Plus(t, a, b), Step::Copy(d, s)]
                if t == s && a == d && *d == result && p == b && *x == item && *y == item =>
            {
                return input
                    .iter()
                    .try_fold(self.slots[result], |n, &x| n.checked_add(x.checked_mul(x)?));
            }
            _ => {}
        }
        let regs = &mut self.slots;
        let maps = &mut self.maps;
        let size = input.len().min(16384);
        for map in maps.iter_mut() {
            map.dense.resize(size, None);
        }
        for &x in input {
            regs[item] = x;
            let mut pc = 0;
            while let Some(&step) = self.steps.get(pc) {
                pc += 1;
                match step {
                    Step::Copy(out, a) => regs[out] = regs[a],
                    Step::Plus(out, a, b) => regs[out] = regs[a].checked_add(regs[b])?,
                    Step::Minus(out, a, b) => regs[out] = regs[a].checked_sub(regs[b])?,
                    Step::Times(out, a, b) => regs[out] = regs[a].checked_mul(regs[b])?,
                    Step::Read(c, out, default) => {
                        regs[out] =
                            maps[c.map].read(regs[c.key]).or_else(|| default.map(|d| regs[d]))?;
                    }
                    Step::Write(c, n) => maps[c.map].update(regs[c.key], |_| Some(regs[n]))?,
                    Step::AddPresent(c, dst) => {
                        if let Some(n) = maps[c.map].read(regs[c.key]) {
                            regs[dst] = regs[dst].checked_add(n)?;
                        }
                    }
                    Step::Guard(c, present, out, skip) => {
                        let n = maps[c.map].read(regs[c.key]);
                        if n.is_some() != present {
                            pc = skip;
                        } else if let Some(n) = n {
                            regs[out] = n;
                        }
                    }
                    Step::Init(c, n) => {
                        maps[c.map].update(regs[c.key], |v| Some(v.unwrap_or(regs[n])))?
                    }
                    Step::Increment(c, default, n) => maps[c.map].update(regs[c.key], |v| {
                        v.or_else(|| default.map(|d| regs[d]))?.checked_add(regs[n])
                    })?,
                }
            }
        }
        Some(regs[result])
    }
}

struct Lower<'a> {
    env: &'a Environment,
    constants: &'a [Constant],
    bindings: HashMap<&'a str, (Operand, bool)>,
    plan: Plan,
}

impl<'a> Lower<'a> {
    fn bind(&mut self, name: &'a str, op: Operand, mutable: bool) -> Option<()> {
        if self.env.contains_binding(name)
            || Interpreter::is_builtin_name(name)
            || self.bindings.insert(name, (op, mutable)).is_some()
        {
            return None;
        }
        Some(())
    }

    fn literal(&self, index: usize) -> Option<i64> {
        if let Constant::Int(n) = self.constants.get(index)? {
            Some(*n)
        } else {
            None
        }
    }

    // No external keys can enter a private table. Decimal formatting is
    // injective over i64. Never generalize that fact to arbitrary text keys.
    fn key(&self, operand: Operand) -> Option<Slot> {
        match operand {
            Operand::Decimal(key) | Operand::Int(key) if !self.mutable(key) => Some(key),
            _ => None,
        }
    }

    fn cell(&self, stack: &mut Vec<Operand>) -> Option<Cell> {
        let key = self.key(stack.pop()?)?;
        let Operand::Map(map) = stack.pop()? else { return None };
        Some(Cell { map, key })
    }

    fn body(
        &mut self,
        code: &'a [OpCode],
        mut pc: usize,
        end: usize,
        nested: bool,
        mut probe: Option<(Cell, Slot)>,
    ) -> Option<()> {
        let mut stack: Vec<Operand> = Vec::new();

        while pc < end {
            let rest = code.get(pc..end)?;
            match rest {
                [LoadVar(n), LoadVar(dest), Swap, IndexSet, StoreVar(s), Pop, ..] if s == dest => {
                    let (Operand::Map(map), true) = *self.bindings.get(dest.as_str())? else {
                        return None;
                    };
                    let key = self.key(self.bindings.get(n.as_str())?.0)?;
                    let c = Cell { map, key };
                    let value = stack.pop()?.int()?;
                    let steps = &mut self.plan.steps;
                    // Fuse adjacent read/modify/write operations. Do not
                    // remove an initializer across a guard or another use.
                    let temporary = |slot: Slot| {
                        !self.bindings.values().any(
                            |(op, _)| matches!(op,Operand::Int(s)|Operand::Decimal(s) if *s==slot),
                        )
                    };
                    let fused = match steps.as_slice() {
                        [.., Step::Read(from, t, default), Step::Plus(out, a, b)]
                            if *from == c
                                && t == a
                                && *out == value
                                && *b != *t
                                && temporary(*t)
                                && temporary(*out) =>
                        {
                            Some((*default, *b))
                        }
                        _ => None,
                    };
                    if let Some((mut init, delta)) = fused {
                        steps.truncate(steps.len() - 2);
                        if let Some(Step::Init(cell, n)) = steps.last() {
                            if *cell == c {
                                init = Some(*n);
                                steps.pop();
                            }
                        }
                        steps.push(Step::Increment(c, init, delta));
                    } else {
                        steps.push(Step::Write(c, value));
                    }
                    probe = None;
                    pc += 6;
                    continue;
                }
                [LoadVar(f), Call(1), ..] if f == "str" || f == "to_string" => {
                    let n = stack.pop()?.int()?;

                    stack.push(Operand::Decimal(n));
                    pc += 2;
                    continue;
                }
                [LoadVar(f), Call(2), ..] if f == "has_key" => {
                    let c = self.cell(&mut stack)?;
                    stack.push(Operand::Present(c, true));
                    pc += 2;
                    continue;
                }
                [LoadVar(f), Call(3), ..] if f == "get" => {
                    let d = stack.pop()?.int()?;
                    let c = self.cell(&mut stack)?;
                    let out = self.plan.slot(0);
                    self.plan.steps.push(Step::Read(c, out, Some(d)));
                    stack.push(Operand::Int(out));
                    pc += 2;
                    continue;
                }
                [LoadConst(i), Equal, ..] if self.literal(*i)? == 0 => {
                    let Operand::Present(c, true) = stack.pop()? else { return None };
                    stack.push(Operand::Present(c, false));
                    pc += 2;
                    continue;
                }
                [JumpIfFalse(target), Pop, PushScope, ..] if !nested && stack.len() == 1 => {
                    let Operand::Present(c, present) = stack.pop()? else { return None };
                    let finish = target.checked_sub(2)?;
                    let [PopScope, Jump(j), Pop] = code.get(finish..=*target)? else { return None };
                    if *j != target + 1 || *j > end || finish < pc + 3 {
                        return None;
                    }
                    let temp = self.plan.slot(0);
                    let at = self.plan.steps.len();
                    self.plan.steps.push(Step::Guard(c, present, temp, 0));
                    self.body(code, pc + 3, finish, true, Some((c, temp)).filter(|_| present))?;
                    let steps = &mut self.plan.steps;
                    let stop = steps.len();
                    steps[at] = Step::Guard(c, present, temp, stop);
                    // A guarded accumulation needs a single lookup and
                    // carries no branch state across iterations.
                    if let (true, [Step::Plus(t, a, b), Step::Copy(dst, src)]) =
                        (present, &steps[at + 1..])
                    {
                        if t == src && a == dst && *b == temp {
                            let dst = *dst;
                            steps.truncate(at);
                            steps.push(Step::AddPresent(c, dst));
                        }
                    }
                    if let (false, [Step::Write(dst, n)]) = (present, &steps[at + 1..]) {
                        if *dst == c {
                            let n = *n;
                            steps.truncate(at);
                            steps.push(Step::Init(c, n));
                        }
                    }
                    pc = *j;
                    continue;
                }
                [TryStringAppendAssign(MutationBinding::Named(n), jump), Add, StoreVar(s), Pop, ..]
                    if n == s && *jump == pc + 4 =>
                {
                    pc += 1;
                    continue;
                }
                [DefineGlobal(name, Kind::LetImmutable), Pop, ..]
                    if !nested && stack.len() == 1 =>
                {
                    let value = stack.pop()?;
                    if !matches!(value, Operand::Int(_) | Operand::Decimal(_)) {
                        return None;
                    }
                    // Snapshot a mutable scalar instead of aliasing its slot.
                    let value = match value {
                        Operand::Int(src) | Operand::Decimal(src) if self.mutable(src) => {
                            let out = self.plan.slot(0);
                            self.plan.steps.push(Step::Copy(out, src));
                            if matches!(value, Operand::Decimal(_)) {
                                Operand::Decimal(out)
                            } else {
                                Operand::Int(out)
                            }
                        }
                        _ => value,
                    };
                    self.bind(name, value, false)?;
                    pc += 2;
                    continue;
                }
                [StoreVar(name), Pop, ..] if stack.len() == 1 => {
                    let (Operand::Int(out), true) = *self.bindings.get(name.as_str())? else {
                        return None;
                    };
                    self.plan.steps.push(Step::Copy(out, stack.pop()?.int()?));
                    pc += 2;
                    continue;
                }
                [LoadConst(i), ..] => {
                    let slot = self.plan.slot(self.literal(*i)?);
                    stack.push(Operand::Int(slot));
                }
                [LoadVar(name), ..] => stack.push(self.bindings.get(name.as_str())?.0),
                [IndexGet, ..] => {
                    let c = self.cell(&mut stack)?;
                    let slot = if let Some((_, slot)) = probe.filter(|(cell, _)| *cell == c) {
                        slot
                    } else {
                        let out = self.plan.slot(0);
                        self.plan.steps.push(Step::Read(c, out, None));
                        out
                    };
                    stack.push(Operand::Int(slot));
                }
                [op @ (Add | Sub | Mul), ..] => {
                    let b = stack.pop()?.int()?;
                    let a = stack.pop()?.int()?;
                    let out = self.plan.slot(0);
                    self.plan.steps.push(match op {
                        Add => Step::Plus(out, a, b),
                        Sub => Step::Minus(out, a, b),
                        _ => Step::Times(out, a, b),
                    });
                    stack.push(Operand::Int(out));
                }
                _ => return None,
            }
            pc += 1;
        }
        stack.is_empty().then_some(())
    }

    fn mutable(&self, slot: Slot) -> bool {
        self.bindings.values().any(|(op, m)| *m && matches!(op,Operand::Int(n) if *n==slot))
    }
}

pub(super) fn candidate(tail: &[OpCode]) -> bool {
    matches!(tail, [DefineGlobal(_, _), Pop, LoadConst(_) | MakeDict(0), ..])
}

#[cfg(test)]
thread_local! {
    static EXECUTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// Decode compiler-owned loop control as a unit. Validate both jump targets,
// hidden names, all scope exits and the liveness of the final scalar.
pub(super) fn lower(vm: &VM, text: &str) -> Option<(super::Value, usize)> {
    let code = &vm.chunk.instructions;
    let start = vm.ip;
    let tail = code.get(start..)?;
    let [DefineGlobal(data, _), Pop, ..] = tail else { return None };
    if tail.len() > 256
        || vm.interpreter.task_cancellation.is_some()
        || crate::builtins::typed_builtins()
        || super::hashmap_profile_enabled()
        || !vm.chunk.exception_handlers.is_empty()
    {
        return None;
    }
    let env = vm.globals.try_lock().ok()?;
    if env.scopes.len() != 1 || env.has_live_capture() {
        return None;
    }
    for name in [
        "parse_json",
        "__vm_for_iterable",
        "str",
        "to_string",
        "get",
        "has_key",
        "to_json",
        "print",
        "print_json",
    ] {
        if env.contains_binding(name)
            || !Interpreter::is_builtin_name(name)
            || !Interpreter::native_function_capabilities(name).is_empty()
        {
            return None;
        }
    }
    let mut compiler = Lower {
        env: &env,
        constants: &vm.chunk.constants,
        bindings: HashMap::new(),
        plan: Plan::default(),
    };
    let mut pc = start + 2;
    while let [init, DefineGlobal(n, kind), Pop, ..] = code.get(pc..)? {
        let mutable = *kind == Kind::Mutable;
        let value = match init {
            LoadConst(i) => Operand::Int(compiler.plan.slot(compiler.literal(*i)?)),
            MakeDict(0) if mutable && compiler.plan.maps.len() < 4 => {
                compiler.plan.maps.push(Table::default());
                Operand::Map(compiler.plan.maps.len() - 1)
            }
            _ => return None,
        };
        compiler.bind(n, value, mutable)?;
        pc += 3;
    }
    let [PushScope, LoadVar(source), LoadGlobal(f), Call(1), LoadConst(nil), DefineGlobal(var, Kind::Mutable), Pop, StoreVar(iter), Pop, LoadConst(zero), StoreVar(index), Pop, LoadVar(it), LoadVar(idx), ForNext(exit), StoreVar(v), Pop, PushScope, ..] =
        code.get(pc..)?
    else {
        return None;
    };
    if data != source
        || f != "__vm_for_iterable"
        || var != v
        || iter != it
        || index != idx
        || !matches!(compiler.constants.get(*nil), Some(Constant::None))
        || compiler.literal(*zero)? != 0
    {
        return None;
    }
    let end = exit.checked_sub(7)?;
    let [PopScope, LoadVar(i), LoadConst(one), Add, StoreVar(j), Pop, JumpBack(back), PopScope, LoadGlobal(output), output_ops @ ..] =
        code.get(end..)?
    else {
        return None;
    };
    if end < pc + 18 || i != index || j != index || compiler.literal(*one)? != 1 || *back != pc + 12
    {
        return None;
    }
    match output_ops {
        [LoadGlobal(enc), Call(1), LoadGlobal(print), Call(1), Pop, ReturnNone]
            if enc == "to_json" && print == "print" => {}
        [LoadGlobal(print), Call(1), Pop, ReturnNone]
            if print == "print" || print == "print_json" => {}
        _ => return None,
    }
    let result = compiler.bindings.get(output.as_str())?.0.int()?;
    let item = compiler.plan.slot(0);
    compiler.bind(var, Operand::Int(item), false)?;
    // The data and compiler temporaries may never occur as body operands.
    for name in [data, iter, index] {
        compiler.bind(name, Operand::Reserved, false)?;
    }
    compiler.body(code, pc + 18, end, false, None)?;
    let plan = compiler.plan;
    drop(env);
    let input = crate::builtins::short_integers(text.as_bytes())?;
    let value = plan.execute(&input, item, result)?;
    #[cfg(test)]
    EXECUTED.set(true);
    // Leave output encoding and effects to normal VM dispatch.
    Some((super::Value::Int(value), tail.len() - output_ops.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interpreter::Value;
    use crate::{compiler::Compiler, lexer, parser::Parser};

    #[test]
    fn script_dispatch_reaches_the_reduction_before_borrowing_native_args() {
        let text = vec!["1,2,3"; 300].join(",");
        let src = format!(
            r#"let xs := parse_json("[{text}]")
            mut sum := 0
            for x in xs {{ sum += x }}
            print(to_json(sum))"#
        );
        // The name "sum" shadows a builtin, so the same program
        // must keep its original scope and execute normally in that case.
        for (source, eligible) in [(src.replace("sum", "running"), true), (src, false)] {
            let mut vm = VM::new_for_script();
            vm.disposable_cli = true;
            let stmts = Parser::new(lexer::tokenize(&source).unwrap()).parse();
            let chunk = Compiler::new().compile_script(&stmts).unwrap();
            EXECUTED.set(false);
            vm.execute_until_suspend(chunk).unwrap();
            assert_eq!(EXECUTED.get(), eligible);
        }
    }

    fn script(body: &str, text: &str) -> Option<i64> {
        let src = format!(
            r#"let rows := parse_json(raw)
            {body}
            print(to_json(total))"#
        );
        let mut vm = VM::new_for_script();
        vm.disposable_cli = true;
        vm.chunk = Compiler::new()
            .compile_script(&Parser::new(lexer::tokenize(&src).unwrap()).parse())
            .unwrap();
        vm.ip = vm.chunk.instructions.iter().position(|op| matches!(op, Call(1))).unwrap() + 1;
        let (Value::Int(n), consumed) =
            vm.try_terminal_projection(&mut [Value::str(text.to_owned())])?
        else {
            panic!("expected scalar")
        };
        assert!(matches!(&vm.chunk.instructions[vm.ip+consumed],LoadGlobal(f) if f=="to_json"));
        Some(n)
    }

    #[test]
    fn packed_sums_check_intermediates_and_fall_back_without_effects() {
        let raw = format!("[{}]", vec!["3,-2"; 256].join(","));
        let sum = "mut total := 7 for n in rows { total += n }";
        let squares = "mut total := 7 for n in rows { total += n*n }";
        assert_eq!(script(sum, &raw), Some(263));
        assert_eq!(script(squares, &raw), Some(3335));
        assert_eq!(script(squares, &raw.replacen('3', "4000000000", 1)), None);
        for invalid in ["-0", "3.0", "03", "null", "false", "[]", "3e0", "\"3\""] {
            assert_eq!(script(sum, &raw.replacen('3', invalid, 1)), None);
        }
        for code in [
            "let total := 0 for n in rows { total += n }",
            "mut total := 0 for n in rows { print(n) total += n }",
            "mut total := 0 for n in rows { total += n } print(rows)",
            "mut total := 0 for n in rows { let total := n }",
            "mut total := 0 for n in rows { total += n } print(total)",
            "mut d := {} mut total := 0 for n in rows { total += d[str(n)] }",
        ] {
            assert_eq!(script(code, &raw), None, "{code}");
        }
    }

    #[test]
    fn private_counters_keep_order_and_sparse_keys() {
        let raw = format!("[{}]", vec!["-7,1,999999999999,0"; 150].join(","));
        let counters = r#"mut freq := {}
            mut total := 0
            for n in rows {
                let k := str(n)
                if has_key(freq,k) == 0 { freq[k] = 5 }
                freq[k] = freq[k] + 2
                if has_key(freq,k) { total += freq[k] }
            }"#;
        assert_eq!(script(counters, &raw), Some(4 * (150 * 5 + 150 * 151)));
        let indexed = "mut freq := {} mut total := 0 for n in rows {
            total += get(freq,n,0)
            freq[n] = get(freq,n,0) + 1
        }";
        assert_eq!(script(indexed, &raw), Some(4 * 149 * 75));
        assert_eq!(script(&indexed.replace("mut freq", "let freq"), &raw), None);
        assert_eq!(
            script(&indexed.replace("mut total", "let snapshot := freq mut total"), &raw),
            None
        );
        assert_eq!(script(&indexed.replace("mut total", "let get := 42 mut total"), &raw), None);
    }
}
