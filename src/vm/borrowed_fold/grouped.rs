//! Recognize a private counter table initialized by a fill loop, followed by
//! one pass over keys. Separate the fill, checked update and reduction proofs.
//! The latter two accept the same arithmetic expression language as row folds.
use super::*;
use crate::bytecode::MutationBinding::Local;

enum Table<'a> {
    Dense(Vec<i64>),
    Named(HashMap<&'a str, i64>),
}
impl Table<'_> {
    fn cell(&mut self, key: &Value) -> Option<&mut i64> {
        match (self, key) {
            (Self::Dense(values), Value::Int(i)) => values.get_mut(usize::try_from(*i).ok()?),
            (Self::Named(values), Value::Str(s)) => values.get_mut(s.as_str()),
            _ => None,
        }
    }

    // The private table is already packed. Use a checked tagged pass on
    // first use. Repeated dense inputs can reuse compact validated keys.
    // In both cases select the weight operation outside the recurrence.
    fn accumulate(
        &mut self,
        view: &std::sync::Mutex<IndexView>,
        rows: &Arc<Vec<Value>>,
        mut acc: i64,
        counter: numeric::Counter,
        debug: bool,
    ) -> Option<i64> {
        use numeric::Weight;
        match self {
            Self::Dense(values) => {
                if IndexView::eligible(rows.len()) {
                    if let Ok(mut view) = view.try_lock() {
                        if let Some(keys) = view.repeated(rows) {
                            if debug {
                                eprintln!("VM: packed grouped indices");
                            }
                            return match counter.weight {
                                Weight::Constant(n) => {
                                    counter.packed(values, keys, acc, |_, _| Some(n))
                                }
                                Weight::Key(offset) => {
                                    counter.packed(values, keys, acc, |_, k| k.checked_add(offset))
                                }
                                Weight::Position(offset) => {
                                    counter.packed(values, keys, acc, |i, _| i.checked_add(offset))
                                }
                            };
                        }
                    }
                }
                match counter.weight {
                    Weight::Constant(n) => counter.dense(values, rows, acc, |_, _| Some(n)),
                    Weight::Key(offset) => {
                        counter.dense(values, rows, acc, |_, key| key.checked_add(offset))
                    }
                    Weight::Position(offset) => {
                        counter.dense(values, rows, acc, |index, _| index.checked_add(offset))
                    }
                }
            }
            Self::Named(values) => {
                for (i, key) in rows.iter().enumerate() {
                    let Value::Str(s) = key else { return None };
                    let cell = values.get_mut(s.as_str())?;
                    let weight = match counter.weight {
                        Weight::Constant(n) => n,
                        Weight::Key(_) => return None,
                        Weight::Position(offset) => (i as i64).checked_add(offset)?,
                    };
                    acc = counter.step(cell, acc, weight)?;
                }
                Some(acc)
            }
        }
    }
}

fn number(c: &BytecodeChunk, idx: usize) -> Option<i64> {
    match c.constants.get(idx)? {
        Constant::Int(n) => Some(*n),
        _ => None,
    }
}

fn fill<'a>(
    c: &BytecodeChunk,
    code: &[OpCode],
    input: &'a Value,
    table: usize,
    counter: usize,
    slots: &mut Vec<usize>,
) -> Option<Table<'a>> {
    // Both forms require a fresh local table. No parameter or outer binding
    // is mutated, and the table can only be referenced by indexed access.
    match (code, input) {
        (
            [MakeArray(0), DefineLocal(t), Pop, LoadConst(z), DefineLocal(i), Pop, LoadLocal(j), LoadLocal(1), LessThan, JumpIfFalse(end), Pop, LoadLocal(a), LoadConst(initial), LoadVar(push), TryAppendAssign(Local(b), skip), ReleaseRebindLocal(d, 2), Call(2), StoreLocal(e), Pop, LoadLocal(k), LoadConst(one), Add, StoreLocal(l), Pop, JumpBack(start), Pop],
            Value::Int(n),
        ) if [*t, *a, *b, *d, *e] == [table; 5]
            && [*i, *j, *k, *l] == [counter; 4]
            && push == "push"
            && *start == 6
            && *end == code.len() - 1
            && *skip == code.len() - 7
            && number(c, *one)? == 1
            && number(c, *z)? == 0
            && (0..=65536).contains(n) =>
        {
            Some(Table::Dense(vec![number(c, *initial)?; *n as usize]))
        }
        (
            [MakeDict(0), DefineLocal(t), Pop, LoadLocal(1), LoadGlobal(iter), Call(1), StoreLocal(a), Pop, LoadConst(z), StoreLocal(i), Pop, LoadLocal(arr), LoadLocal(j), ForNext(end), StoreLocal(key), Pop, LoadConst(initial), LoadLocal(k), IndexSetInPlace(dest), Pop, LoadLocal(l), LoadConst(one), Add, StoreLocal(m), Pop, JumpBack(start)],
            Value::Array(labels),
        ) if *t == table
            && *dest == table
            && a == arr
            && i == j
            && j == l
            && l == m
            && key == k
            && *end == code.len()
            && *start == 11
            && iter == "__vm_for_iterable"
            && number(c, *z)? == 0
            && number(c, *one)? == 1
            && labels.len() <= 65536 =>
        {
            slots.extend([*a, *i, *key]);
            let value = number(c, *initial)?;
            let mut data = HashMap::with_capacity(labels.len());
            for label in labels.iter() {
                let Value::Str(s) = label else { return None };
                data.insert(s.as_str(), value);
            }
            Some(Table::Named(data))
        }
        _ => None,
    }
}

pub(super) fn run(
    vm: &VM,
    c: &BytecodeChunk,
    rows: &Arc<Vec<Value>>,
    initial: &Value,
) -> Option<i64> {
    if c.parameter_bindings() != [(Some(0), false), (Some(1), false)] {
        return None;
    }
    let code = c.instructions.strip_suffix(&[ReturnNone]).unwrap_or(&c.instructions);
    let [prefix @ .., LoadLocal(last), LoadConst(one), Add, StoreLocal(next), Pop, JumpBack(head), Pop, LoadLocal(out), Return] =
        code
    else {
        return None;
    };
    let [init @ .., LoadConst(seed), DefineLocal(sum), Pop, LoadConst(z), reset, Pop] =
        prefix.get(..*head)?
    else {
        return None;
    };
    let [LoadLocal(i), LoadLocal(0), LoadVar(len), Call(1), LessThan, JumpIfFalse(end), Pop, LoadLocal(j), IndexGetInPlace(0), DefineLocal(key), Pop, body @ .., StoreLocal(dest), Pop] =
        prefix.get(*head..)?
    else {
        return None;
    };
    if len != "len"
        || *end != code.len() - 3
        || sum != out
        || dest != sum
        || i != last
        || i != next
        || i != j
        || number(c, *one)? != 1
        || number(c, *z)? != 0
        || !matches!((init.first(),reset),(Some(MakeArray(0)),StoreLocal(k))|(Some(MakeDict(0)),DefineLocal(k)) if k==i)
    {
        return None;
    }
    let pc = body.iter().position(|op| matches!(op, IndexSetInPlace(_)))?;
    let [update @ .., LoadLocal(k)] = &body[..pc] else { return None };
    let [IndexSetInPlace(t), Pop, reduce @ ..] = &body[pc..] else { return None };
    if k != key
        || [t, i, sum]
            .iter()
            .any(|s| c.local_binding_kinds.get(**s) != Some(&BytecodeBindingKind::Mutable))
    {
        return None;
    }
    let mut slots = vec![0, 1, *sum, *t, *i, *key];
    let scope = Scope { chunk: c, sum: *sum, row: *key, parts: None, indexed: Some((*i, *t)) };
    let update = scope.expression(update)?;
    let reduce = scope.expression(reduce)?;
    let mut acc = number(c, *seed)?;
    let env = vm.globals.try_lock().ok()?;
    unshadowed(c, &env)?;
    let mut table = fill(c, init, initial, *t, *i, &mut slots)?;
    let size = slots.len();
    slots.sort_unstable();
    slots.dedup();
    if slots.len() != size || *slots.last()? >= c.local_count {
        return None;
    }
    if let (Some(write), Some(read)) =
        (numeric::Plan::lower(&update), numeric::Plan::lower(&reduce))
    {
        if let Some(counter) = numeric::Counter::lower(&write, &read) {
            let debug = std::env::var_os("DEBUG_JIT").is_some();
            let result = table.accumulate(&vm.grouped_indices, rows, acc, counter, debug)?;
            if debug {
                eprintln!("VM: fused typed grouped reduction for {:?}", c.name);
            }
            return Some(result);
        }
        for (index, key) in rows.iter().enumerate() {
            let cell = table.cell(key)?;
            let mut row = numeric::Row { key, index: index as i64, acc, cell: *cell };
            row.cell = write.run(&row)?;
            *cell = row.cell;
            acc = read.run(&row)?;
        }
        if std::env::var_os("DEBUG_JIT").is_some() {
            eprintln!("VM: typed grouped reduction for {:?}", c.name);
        }
        return Some(acc);
    }
    for (index, key) in rows.iter().enumerate() {
        let cell = table.cell(key)?;
        *cell = eval(&update, key, &[], acc, index as i64, *cell)?;
        acc = eval(&reduce, key, &[], acc, index as i64, *cell)?;
    }
    if std::env::var_os("DEBUG_JIT").is_some() {
        eprintln!("VM: grouped reduction for {:?}", c.name);
    }
    Some(acc)
}
