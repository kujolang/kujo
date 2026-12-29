//! A borrowed expression evaluator for array reductions. A single accumulator
//! and optional predicate are the only loop-carried state. No host effects,
//! callbacks, writes to input values or escaping borrows are possible.
mod grouped;
mod indices;
pub(super) use indices::IndexView;
mod json;
mod numeric;
mod text;
use super::*;
pub(super) use text::Columns;
use OpCode::*;

#[derive(Clone, Copy)]
enum Term<'a> {
    Acc,
    Index,
    Cell,
    Row,
    Number(i64),
    Text(&'a str),
    Field(&'a str),
    Part(usize),
    Len,
    Bytes,
    Contains,
    StartsWith,
    EndsWith,
    Int,
    Plus,
    Minus,
    Times,
    Remainder,
}

#[derive(Clone, Copy)]
enum Atom<'a> {
    Num(i64),
    Str(&'a str),
}
impl<'a> Atom<'a> {
    fn num(self) -> Option<i64> {
        if let Self::Num(x) = self {
            Some(x)
        } else {
            None
        }
    }
    fn text(self) -> Option<&'a str> {
        if let Self::Str(s) = self {
            Some(s)
        } else {
            None
        }
    }
    fn read(value: &'a Value) -> Option<Self> {
        match value {
            Value::Int(x) => Some(Self::Num(*x)),
            Value::Str(s) => Some(Self::Str(s)),
            _ => None,
        }
    }
}

struct Scope<'a> {
    chunk: &'a BytecodeChunk,
    sum: usize,
    row: usize,
    parts: Option<usize>,
    indexed: Option<(usize, usize)>,
}

impl<'a> Scope<'a> {
    fn expression(&self, code: &'a [OpCode]) -> Option<Vec<Term<'a>>> {
        self.compile_expression(code, false)
    }

    fn compile_expression(&self, mut code: &'a [OpCode], predicate: bool) -> Option<Vec<Term<'a>>> {
        let mut terms = vec![];
        let mut depth = 0usize;
        while let Some((op, rest)) = code.split_first() {
            code = rest;
            let (term, arity) = match op {
                LoadLocal(i) if *i == self.sum => (Term::Acc, 0),
                LoadLocal(i) if *i == self.row => {
                    if let [IndexGetInPlace(slot), tail @ ..] = code {
                        if self.indexed?.1 != *slot {
                            return None;
                        }
                        code = tail;
                        (Term::Cell, 0)
                    } else {
                        (Term::Row, 0)
                    }
                }
                LoadLocal(i) if self.indexed.is_some_and(|(index, _)| index == *i) => {
                    (Term::Index, 0)
                }
                LoadConst(i) => {
                    let c = self.chunk.constants.get(*i)?;
                    if let [IndexGetInPlace(slot), tail @ ..] = code {
                        code = tail;
                        match c {
                            Constant::String(key) if *slot == self.row => (Term::Field(key), 0),
                            Constant::Int(k)
                                if Some(*slot) == self.parts && (0..16).contains(k) =>
                            {
                                (Term::Part(*k as usize), 0)
                            }
                            _ => return None,
                        }
                    } else {
                        match c {
                            Constant::Int(n) => (Term::Number(*n), 0),
                            Constant::String(s) => (Term::Text(s), 0),
                            _ => return None,
                        }
                    }
                }
                LoadVar(n) => {
                    let [Call(argc), tail @ ..] = code else { return None };
                    code = tail;
                    match (n.as_str(), *argc) {
                        ("len", 1) => (Term::Len, 1),
                        ("byte_length", 1) => (Term::Bytes, 1),
                        ("to_int", 1) => (Term::Int, 1),
                        ("contains", 2)
                            if !crate::builtins::typed_builtins()
                                || (predicate && code.is_empty()) =>
                        {
                            (Term::Contains, 2)
                        }
                        // These builtins return booleans, not integer expressions.
                        // Only the terminal condition consumes a truth value.
                        ("starts_with", 2) if predicate && code.is_empty() => (Term::StartsWith, 2),
                        ("ends_with", 2) if predicate && code.is_empty() => (Term::EndsWith, 2),
                        _ => return None,
                    }
                }
                Add => (Term::Plus, 2),
                Sub => (Term::Minus, 2),
                Mul => (Term::Times, 2),
                Mod => (Term::Remainder, 2),
                _ => return None,
            };
            depth = depth.checked_sub(arity)? + 1;
            if depth > 16 {
                return None;
            }
            terms.push(term);
        }
        (depth == 1).then_some(terms)
    }
}

fn eval(
    terms: &[Term],
    row: &Value,
    parts: &[&str],
    acc: i64,
    index: i64,
    cell: i64,
) -> Option<i64> {
    eval_with(terms, Some(row), parts, acc, index, cell, |key| {
        let Value::Dict(map) = row else { return None };
        Atom::read(map.get(key)?)
    })
}

fn eval_with<'a>(
    terms: &[Term<'a>],
    row: Option<&'a Value>,
    parts: &[&'a str],
    acc: i64,
    index: i64,
    cell: i64,
    field: impl Fn(&str) -> Option<Atom<'a>>,
) -> Option<i64> {
    use Atom::*;

    use Term::*;
    let mut stack = [Num(0); 16];
    let mut top = 0;
    for t in terms {
        let val = match *t {
            Acc => Num(acc),
            Index => Num(index),
            Cell => Num(cell),
            Row => Atom::read(row?)?,
            Number(n) => Num(n),
            Text(s) => Str(s),
            Field(key) => field(key)?,
            Part(k) => Str(parts.get(k)?),
            Len | Bytes | Int => {
                top -= 1;
                let s = stack[top].text()?;
                Num(match t {
                    Len => s.chars().count() as i64,
                    Bytes => s.len() as i64,
                    _ => s.trim().parse().ok()?,
                })
            }
            _ => {
                top -= 2;
                let (a, b) = (stack[top], stack[top + 1]);
                Num(match t {
                    Contains => i64::from(a.text()?.contains(b.text()?)),
                    StartsWith => i64::from(a.text()?.starts_with(b.text()?)),
                    EndsWith => i64::from(a.text()?.ends_with(b.text()?)),
                    Plus => a.num()?.checked_add(b.num()?)?,
                    Minus => a.num()?.checked_sub(b.num()?)?,
                    Times => a.num()?.checked_mul(b.num()?)?,
                    Remainder => a.num()?.checked_rem(b.num()?)?,
                    _ => return None,
                })
            }
        };
        stack[top] = val;
        top += 1;
    }
    stack[0].num()
}

pub(super) fn run(vm: &VM, chunk: &BytecodeChunk, args: &[Value]) -> Option<i64> {
    if chunk.local_count > 64
        || chunk.is_async
        || chunk.is_generator
        || chunk.lexical_self.is_some()
        || !chunk.upvalues.is_empty()
        || !chunk.exception_handlers.is_empty()
        || chunk.call_metadata().requires_closure_vm
        || chunk.instructions.len() > 128
        || chunk.params.len() != args.len()
        || chunk.name.as_deref().is_some_and(|n| n.contains('.'))
        || vm.remaining_native_depth() < 2
        || vm.interpreter.task_cancellation.is_some()
        || measurement::is_enabled()
        || vm.task_async_entry
    {
        return None;
    }
    let (input, separator) = match args {
        [arg @ Value::Array(_), Value::Str(s)]
            if chunk.parameter_bindings() == [(Some(0), false), (Some(1), false)] =>
        {
            (arg, Some(s.as_str()))
        }
        [Value::Array(rows), init] => return grouped::run(vm, chunk, rows, init),
        [arg] if chunk.parameter_bindings() == [(Some(0), false)] => (arg, None),
        _ => return None,
    };
    let code = chunk.instructions.as_slice();
    let code = code.strip_suffix(&[ReturnNone]).unwrap_or(code);
    let (source, body) = match code {
        [LoadLocal(0), LoadVar(n), Call(1), DefineLocal(s), Pop, rest @ ..]
            if n == "parse_json" && *s != 0 =>
        {
            (*s, rest)
        }
        _ => (0, code),
    };
    let [LoadConst(init), DefineLocal(sum), Pop, LoadLocal(src), LoadGlobal(iter), Call(1), StoreLocal(arr), Pop, LoadConst(z), StoreLocal(idx), Pop, LoadLocal(a), LoadLocal(i), ForNext(end), StoreLocal(row), Pop, inner @ .., LoadLocal(j), LoadConst(one), Add, StoreLocal(k), Pop, JumpBack(start), LoadLocal(out), Return] =
        body
    else {
        return None;
    };
    let Constant::Int(mut acc) = *chunk.constants.get(*init)? else { return None };
    if *src != source
        || iter != "__vm_for_iterable"
        || a != arr
        || i != idx
        || j != idx
        || k != idx
        || out != sum
        || *start != code.len() - body.len() + 11
        || *end != code.len() - 2
        || !matches!(chunk.constants.get(*z), Some(Constant::Int(0)))
        || !matches!(chunk.constants.get(*one), Some(Constant::Int(1)))
        || chunk.local_binding_kinds.get(*sum) != Some(&BytecodeBindingKind::Mutable)
    {
        return None;
    }
    let mut scope = Scope { chunk, sum: *sum, row: *row, parts: None, indexed: None };
    let mut slots = vec![source, *sum, *arr, *idx, *row];
    if source != 0 {
        slots.push(0)
    }
    let (delimiter, inner) = match inner {
        [LoadLocal(r), delimiter, LoadVar(n), Call(2), DefineLocal(p), Pop, tail @ ..]
            if r == row && n == "split" =>
        {
            let value = match (delimiter, separator) {
                (LoadConst(d), None) => {
                    let Constant::String(s) = chunk.constants.get(*d)? else { return None };
                    s.as_str()
                }
                (LoadLocal(1), Some(s)) => {
                    slots.push(1);
                    s
                }
                _ => return None,
            };
            slots.push(*p);
            scope.parts = Some(*p);
            (Some(value), tail)
        }
        _ if separator.is_none() => (None, inner),
        _ => return None,
    };
    slots.sort_unstable();
    slots.dedup();
    if slots.len()
        != 5 + usize::from(source != 0)
            + usize::from(delimiter.is_some())
            + usize::from(separator.is_some())
        || slots.last().copied()? >= chunk.local_count
    {
        return None;
    }
    let (predicate, update) = if let Some(pos) =
        inner.iter().position(|op| matches!(op, JumpIfFalse(_)))
    {
        let [JumpIfFalse(no), Pop, yes @ .., Jump(done), Pop] = &inner[pos..] else { return None };
        if *done != code.len() - 8 || no.checked_add(1)? != *done {
            return None;
        }
        (Some(scope.compile_expression(&inner[..pos], true)?), yes)
    } else {
        (None, inner)
    };
    let [expr @ .., StoreLocal(dest), Pop] = update else { return None };
    if dest != sum {
        return None;
    }
    let terms = scope.expression(expr)?;
    // Scope lookups, including module defaults, must agree with builtin
    // resolution. No calls back into the interpreter while this lock is held.
    let env = vm.globals.try_lock().ok()?;
    unshadowed(chunk, &env)?;
    let decoded;
    let data = if source != 0 {
        let Value::Str(json) = input else { return None };
        if delimiter.is_none() {
            if let Some(result) = json::run(json, acc, predicate.as_deref(), &terms) {
                if std::env::var_os("DEBUG_JIT").is_some() {
                    eprintln!("VM: streaming borrowed reduction for {:?}", chunk.name);
                }
                return Some(result);
            }
        }
        decoded = crate::builtins::parse_json(json).ok()?;

        &decoded
    } else {
        input
    };
    let Value::Array(rows) = data else { return None };
    // Split only as far as the greatest statically referenced field. Using
    // char for one-byte separators avoids building a substring searcher.
    let needed = terms
        .iter()
        .chain(predicate.iter().flatten())
        .filter_map(|t| if let Term::Part(k) = t { Some(k + 1) } else { None })
        .max()
        .unwrap_or(0);
    let projection = delimiter.and_then(|_| text::Plan::lower(&terms));
    if source == 0 && predicate.is_none() {
        if let (Some(plan), Some(delimiter)) = (&projection, delimiter) {
            if let Some(value) = plan.repeated(&vm.text_columns, rows, delimiter, needed, acc) {
                if std::env::var_os("DEBUG_JIT").is_some() {
                    eprintln!("VM: projected split columns for {:?}", chunk.name);
                }
                return Some(value);
            }
        }
    }
    let needle = match predicate.as_deref() {
        Some([Term::Row, Term::Text(s), Term::Contains]) => Some(*s),
        _ => None,
    };
    let mut buf = [""; 16];

    for row in rows.iter() {
        let count = if let Some(delimiter) = delimiter {
            let Value::Str(line) = row else { return None };
            text::project(line, delimiter, &mut buf[..needed])
        } else {
            0
        };
        let parts = &buf[..count];

        if let Some(pattern) = needle {
            let Value::Str(s) = row else { return None };
            if !s.contains(pattern) {
                continue;
            }
        } else if let Some(condition) = &predicate {
            if eval(condition, row, parts, acc, 0, 0)? == 0 {
                continue;
            }
        }
        acc = match &projection {
            Some(plan) => plan.run(parts, acc)?,
            None => eval(&terms, row, parts, acc, 0, 0)?,
        };
    }
    if std::env::var_os("DEBUG_JIT").is_some() {
        eprintln!("VM: borrowed reduction for {:?}", chunk.name);
    }
    Some(acc)
}

fn unshadowed(chunk: &BytecodeChunk, env: &Environment) -> Option<()> {
    if env.has_live_capture() {
        return None;
    }
    for op in &chunk.instructions {
        if let LoadVar(name) | LoadGlobal(name) = op {
            if chunk.local_names.contains(name)
                || (env.contains_binding(name) && !env.module_native_is_unshadowed(name))
                || !Interpreter::is_builtin_name(name)
            {
                return None;
            }
        }
    }
    Some(())
}
