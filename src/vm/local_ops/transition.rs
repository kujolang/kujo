//! Pure integer state machines with a counted result. Lower only a complete
//! function whose two arms update one private state. No observable effects
//! can precede a guard miss, so ordinary dispatch can always retry it.
use super::{
    int, BytecodeBindingKind, BytecodeChunk, Compare, Constant, LocalOp, OpCode, Value, VM,
};

#[derive(Clone, Copy)]
enum Update {
    Divide(i64),
    Affine(i64, i64),
    Subtract(i64),
}

impl Update {
    fn decode(op: LocalOp, state: usize) -> Option<(Self, usize)> {
        match op {
            LocalOp::Divide(s, d) if s == state => Some((Self::Divide(d), 5)),
            LocalOp::Scale(s, m, b) if s == state => Some((Self::Affine(m, b), 7)),
            LocalOp::Update(s, b, false) if s == state => Some((Self::Affine(1, b), 5)),
            LocalOp::Update(s, b, true) if s == state => Some((Self::Subtract(b), 5)),
            _ => None,
        }
    }

    #[inline]
    fn apply(self, x: i64) -> Option<i64> {
        match self {
            Self::Divide(d) => x.checked_div(d),
            Self::Affine(m, b) => x.checked_mul(m)?.checked_add(b),
            Self::Subtract(b) => x.checked_sub(b),
        }
    }
}

pub(in crate::vm) struct Transition {
    condition: Compare,
    end: i64,
    modulus: i64,
    test: Compare,
    residue: i64,
    yes: Update,
    no: Update,
    seed: i64,
    increment: i64,
}

impl Transition {
    pub(in crate::vm) fn lower(chunk: &BytecodeChunk) -> Option<Self> {
        use OpCode::*;
        if chunk.params.len() != 1
            || chunk.parameter_bindings() != [(Some(0), false)]
            || !chunk.local_names.starts_with(&chunk.params)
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
        let [LoadLocal(0), init @ ..] = code else { return None };
        let init = init.strip_prefix(&[ReleaseDeadLocal(0)]).unwrap_or(init);
        let [DefineLocal(state), Pop, LoadConst(seed), DefineLocal(count), Pop, tail @ ..] = init
        else {
            return None;
        };
        let mutable = |s: usize| {
            s > 0
                && s < chunk.local_count
                && chunk.local_binding_kinds.get(s) == Some(&BytecodeBindingKind::Mutable)
        };
        if state == count || !mutable(*state) || !mutable(*count) {
            return None;
        }
        let head = code.len() - tail.len();
        let ops = chunk.local_ops()?;
        let LocalOp::CompareConst(slot, end, condition, exit) = *ops.get(head)? else {
            return None;
        };
        if slot != *state
            || exit != code.len() - 2
            || !matches!(code[exit..], [LoadLocal(s),Return] if s==*count)
        {
            return None;
        }
        let literal = |k: usize| match chunk.constants.get(k)? {
            Constant::Int(n) => Some(*n),
            _ => None,
        };
        let [LoadLocal(x), LoadConst(m), Mod, LoadConst(r), cmp, JumpIfFalse(other), Pop, ..] =
            tail.get(5..)?
        else {
            return None;
        };
        if x != state {
            return None;
        }
        let first = head + 12;
        let (yes, width) = Update::decode(*ops.get(first)?, slot)?;
        let [Jump(join), Pop, ..] = code.get(first + width..)? else { return None };
        if *other != first + width + 1 {
            return None;
        }
        let (no, width) = Update::decode(*ops.get(*other + 1)?, slot)?;
        if *join != *other + 1 + width
            || *join + 9 != code.len()
            || !matches!(code.get(*join+5),Some(JumpBack(target)) if *target==head)
        {
            return None;
        }
        let LocalOp::Update(dest, increment, subtract) = *ops.get(*join)? else { return None };
        if dest != *count {
            return None;
        }
        Some(Self {
            condition,
            end,
            modulus: literal(*m)?,
            test: Compare::decode(cmp)?,
            residue: literal(*r)?,
            yes,
            no,
            seed: literal(*seed)?,
            increment: if subtract { increment.checked_neg()? } else { increment },
        })
    }

    // Only reuse completed suffix lengths. The counter never feeds the
    // transition and is monotone, so checking its final value proves every
    // intermediate addition safe. Cycles and excessive work retry in the VM.
    fn evaluate(&self, mut x: i64, memo: &mut [u32], budget: &mut usize) -> Option<i64> {
        let start = x;
        let mut steps = 0u32;
        while self.condition.test(x, self.end) {
            if let Some(&cached) = usize::try_from(x).ok().and_then(|i| memo.get(i)) {
                if cached != 0 {
                    steps = steps.checked_add(cached)?;
                    break;
                }
            }
            *budget = budget.checked_sub(1)?;
            let yes = self.test.test(x.checked_rem(self.modulus)?, self.residue);
            x = if yes { self.yes } else { self.no }.apply(x)?;
            steps += 1;
        }
        let result = i128::from(self.seed) + i128::from(steps) * i128::from(self.increment);
        let result = i64::try_from(result).ok()?;
        if let Some(cell) = usize::try_from(start).ok().and_then(|i| memo.get_mut(i)) {
            *cell = steps;
        }
        Some(result)
    }

    pub(in crate::vm) fn run(&self, args: &[Value]) -> Option<i64> {
        let [Value::Int(x)] = args else { return None };
        self.evaluate(*x, &mut [], &mut 65536)
    }
}

// A consecutive range of calls can share one private plan. No argument or
// result escapes the loop. Resolve the function anew for each bounded batch.
pub(super) fn reduce(vm: &mut VM) -> Option<()> {
    use OpCode::*;
    let pc = vm.ip;
    let [LoadLocal(i), LoadConst(k), cmp @ (LessThan | LessEqual), JumpIfFalse(_), Pop, LoadLocal(acc), LoadLocal(arg), LoadVar(name), Call(1), Add, StoreLocal(to), Pop, LoadLocal(from), LoadConst(step), Add, StoreLocal(dest), Pop, JumpBack(back), ..] =
        vm.chunk.instructions.get(pc..)?
    else {
        return None;
    };
    if i != arg
        || i != from
        || i != dest
        || acc != to
        || acc == i
        || *back != pc
        || !matches!(vm.chunk.constants.get(*step), Some(Constant::Int(1)))
        || vm.safe_backend.is_none()
        || vm.checked_dispatches.is_some()
        || vm.task_async_entry
        || vm.remaining_native_depth() < 2
        || super::measurement::is_enabled()
    {
        return None;
    }
    let Constant::Int(limit) = vm.chunk.constants.get(*k)? else { return None };
    let limit = limit.checked_add(i64::from(matches!(cmp, LessEqual)))?;
    let frame = vm.call_frames.last_mut()?;
    let start = int(frame, *i)?;
    let mut total = int(frame, *acc)?;
    if start >= limit
        || frame.captured.contains_key(name)
        || frame.locals.contains_key(name)
        || ![*i, *acc].iter().all(|&s| {
            frame.local_slot_initialized.get(s) == Some(&true)
                && frame.local_slot_binding_kinds.get(s) == Some(&BytecodeBindingKind::Mutable)
        })
        || !super::private_globals(&mut vm.globals, &mut vm.interpreter.vm_globals)
    {
        return None;
    }
    let plan = {
        let env = vm.globals.lock().ok()?;
        let Value::BytecodeFunction { chunk, captured, .. } = env.direct_binding(name)? else {
            return None;
        };
        if !captured.is_empty() || chunk.name.as_deref().is_some_and(|n| n.contains('.')) {
            return None;
        }
        Transition::lower(chunk)?
    };
    let stop = limit.min(start.saturating_add(1 << 20));
    let mut memo = vec![0; stop.clamp(0, stop - start) as usize];
    let mut budget = 1 << 24;
    let mut done = start;
    for x in start..stop {
        let Some(next) =
            plan.evaluate(x, &mut memo, &mut budget).and_then(|n| total.checked_add(n))
        else {
            break;
        };
        total = next;
        done = x + 1;
    }
    if done == start {
        return None;
    }
    frame.local_slots[*acc] = Value::Int(total);
    frame.local_slots[*i] = Value::Int(done);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compiler::Compiler, lexer::tokenize, parser::Parser};

    fn compile(src: &str) -> BytecodeChunk {
        let ast = Parser::new(tokenize(src).unwrap()).parse();
        Compiler::new().compile(&ast).unwrap()
    }

    const WALK: &str = r#"
        func walk(input) {
            mut state := input
            mut ticks := 5
            while state > 0 {
                if state % 3 == 0 { state = state / 3 }
                else { state -= 1 }
                ticks += 2
            }
            return ticks
        }
    "#;

    #[test]
    fn shared_suffix_counts_match_scalar_execution() {
        let chunk = compile(WALK);
        let f = chunk
            .constants
            .iter()
            .find_map(|c| if let Constant::Function(f) = c { Some(f) } else { None })
            .unwrap();
        let plan = Transition::lower(f).unwrap();
        let mut memo = vec![0; 128];
        let mut budget = 10000;
        for start in -5..500 {
            let mut x = start;
            let mut result = 5;
            while x > 0 {
                x = if x % 3 == 0 { x / 3 } else { x - 1 };
                result += 2;
            }
            assert_eq!(plan.evaluate(start, &mut memo, &mut budget), Some(result));
            assert_eq!(plan.run(&[Value::Int(start)]), Some(result));
        }
        assert!(plan.run(&[Value::Float(1.0)]).is_none());
        assert_eq!(plan.evaluate(80, &mut [], &mut 0), None);
        let mut altered = (**f).clone();
        let back =
            altered.instructions.iter_mut().find(|op| matches!(op, OpCode::JumpBack(_))).unwrap();
        *back = OpCode::JumpBack(0);
        assert!(Transition::lower(&altered).is_none());
    }

    #[test]
    fn batch_matches_scalar_and_respects_rebinding_and_overflow() {
        let call = r#"
            func total() {
                mut i := 1
                mut sum := 0
                while i <= 100 { sum += walk(i) i += 1 }
                return sum + i
            }
            return total()
        "#;
        let run = |src: String| VM::new_for_script().execute(compile(&src));
        let a = run(format!("{WALK}{call}")).unwrap();
        let b = run(format!("{WALK}{}", call.replace("walk(i)", "(walk(i) + 0)"))).unwrap();
        assert!(matches!((a,b),(Value::Int(x),Value::Int(y)) if x==y));
        let shadow = call.replace("mut i", "func walk(n) {return 2} mut i");
        assert!(matches!(run(format!("{WALK}{shadow}")), Ok(Value::Int(301))));
        let err = run(format!("{WALK}{}", call.replace("sum := 0", "sum := 9223372036854775799")))
            .unwrap_err();
        assert!(err.contains("overflow"), "{err}");
    }
}
