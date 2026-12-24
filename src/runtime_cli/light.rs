//! Bounded speculative execution for finite batch jobs. The only observable
//! operation is the final stdout commit. A miss discards all private state
//! before the launcher hands the original arguments to the ordinary runtime.
mod registers;
use super::{artifact, cache};
use crate::bytecode::{BytecodeBindingKind as Kind, BytecodeChunk as Chunk, Constant, OpCode};
use std::{
    collections::HashMap,
    ffi::OsString,
    io::{IsTerminal, Write},
    path::Path,
    process::ExitCode,
    rc::Rc,
};

fn read(path: &Path, source: bool) -> Option<Chunk> {
    if source {
        #[cfg(unix)]
        if !cfg!(debug_assertions)
            && !cfg!(feature = "native-default")
            && std::env::var_os("KUJO_BYTECODE_CACHE").is_some()
        {
            let text = crate::parser::read_source_file(path).ok()?;
            return cache::Cache::open(path, &text)?.load();
        }
        return None;
    }
    if path.extension()? != "kujobc" {
        return None;
    }
    let bytes = crate::runtime_limits::read_regular_file_bounded(
        path,
        44 + artifact::MAX_MANIFEST + cache::codec::MAX_BYTES,
    )
    .ok()??;
    let (chunk, modules) = artifact::decode(&bytes)?;
    modules.is_empty().then_some(chunk)
}

pub fn try_batch(source: bool, raw: &[OsString]) -> Option<ExitCode> {
    if std::io::stdout().is_terminal()
        || ["KUJO_EAGER_RUNTIME", "DEBUG_VM", "DEBUG_AST", "KUJO_SCHEDULER_TIMEOUT_MS"]
            .iter()
            .any(|key| std::env::var_os(key).is_some())
    {
        return None;
    }
    let (file, args) = raw.split_first()?;
    if file.to_str()?.starts_with('-') || file.is_empty() {
        return None;
    }
    let args = match args {
        [] => &[][..],
        [sep, rest @ ..] if sep == "--" => rest,
        _ => return None,
    };
    // The source CLI's legacy argv channel uses a unit separator.
    if source
        && (std::env::var_os("KUJO_SCRIPT_ARGS").is_some()
            || args.iter().any(|s| s.as_encoded_bytes().contains(&31)))
    {
        return None;
    }
    let argv = args.iter().map(|s| Some(Item::Text(s.to_str()?))).collect::<Option<Vec<_>>>()?;
    let path = Path::new(file);
    if !path.is_file() {
        return None;
    }
    let chunk = read(path, source)?;
    let mut batch = Batch {
        cache: registers::Cache::default(),
        args: Item::Array(Rc::new(argv)),
        globals: HashMap::new(),
        output: String::new(),
        fuel: 100_000_000,
        array_budget: 1_000_000,
    };
    batch.run(&chunk, Vec::new(), 0)?;
    Some(match std::io::stdout().lock().write_all(batch.output.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(5),
    })
}

#[derive(Clone)]
enum Item<'a> {
    Empty,
    Int(i64),
    Bool(bool),
    Text(&'a str),
    Bytes(&'a [u8]),
    Object(Rc<serde_json::Value>),
    Array(Rc<Vec<Self>>),
    Function(&'a Chunk),
    Native(&'a str),
}

impl<'a> Item<'a> {
    fn int(&self) -> Option<i64> {
        if let Self::Int(n) = self {
            Some(*n)
        } else {
            None
        }
    }
    fn truth(&self) -> Option<bool> {
        match self {
            Self::Int(n) => Some(*n != 0),
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }
    fn at(&self, index: usize) -> Option<Self> {
        match self {
            Self::Array(a) => a.get(index).cloned(),
            Self::Bytes(a) => Some(Self::Int(*a.get(index)? as i64)),
            _ => None,
        }
    }
}

struct Batch<'a> {
    args: Item<'a>,
    globals: HashMap<&'a str, (Item<'a>, Kind)>,
    output: String,
    cache: registers::Cache,
    fuel: usize,
    array_budget: usize,
}

impl<'a> Batch<'a> {
    fn native(&mut self, name: &str, args: &[Item<'a>]) -> Option<Item<'a>> {
        use Item::*;
        Some(match (name, args) {
            ("args", []) => self.args.clone(),
            ("len", [Array(a)]) => Int(a.len() as i64),
            ("len", [Bytes(a)]) => Int(a.len() as i64),
            ("parse_int", [Text(s)]) => Int(s.trim().parse().ok()?),
            ("utf8_encode", [Text(s)]) => Bytes(s.as_bytes()),
            // Only flat integer objects. The full decoder owns all other
            // number, nesting, escaping, error and diagnostic semantics.
            ("parse_json", [Text(s)]) if s.len() <= 8192 && !s.as_bytes().contains(&92) => {
                let value: serde_json::Value = serde_json::from_str(s).ok()?;
                if !value.as_object()?.values().all(serde_json::Value::is_i64) {
                    return None;
                }
                Object(Rc::new(value))
            }
            ("contains", [Array(a), Int(needle)]) => {
                let mut found = false;
                for item in a.iter() {
                    found |= item.int()? == *needle;
                }
                Bool(found)
            }
            ("print", [Int(n)]) if self.output.len() < 1 << 20 => {
                use std::fmt::Write;
                writeln!(self.output, "{n}").ok()?;
                Empty
            }
            _ => return None,
        })
    }

    fn run(&mut self, c: &'a Chunk, mut locals: Vec<Item<'a>>, depth: usize) -> Option<Item<'a>> {
        use Item::*;
        use OpCode::*;
        if depth > 32
            || c.local_count > 1024
            || !c.upvalues.is_empty()
            || c.params.len() != locals.len()
        {
            return None;
        }
        locals.resize(c.local_count, Empty);
        let mut stack = Vec::with_capacity(8);
        let mut pc = 0;
        let mut scopes = 0usize;
        loop {
            self.fuel = self.fuel.checked_sub(1)?;
            let op = c.instructions.get(pc)?;
            pc += 1;
            match op {
                LoadConst(k) => stack.push(match c.constants.get(*k)? {
                    Constant::Int(v) => Int(*v),
                    Constant::Bool(v) => Bool(*v),
                    Constant::String(s) => Text(s),
                    _ => return None,
                }),
                MakeClosure(k) if depth == 0 && scopes == 0 => {
                    let Constant::Function(f) = c.constants.get(*k)? else { return None };
                    if !f.upvalues.is_empty() {
                        return None;
                    }
                    stack.push(Function(f))
                }
                LoadLocal(i) => {
                    // Use the original instruction boundaries. Fuse only when
                    // both paths have the same stack and permission checks.
                    match &c.instructions[pc..] {
                        [StoreLocal(dst), Pop, ..]
                            if c.local_binding_kinds[*dst] == Kind::Mutable =>
                        {
                            self.fuel = self.fuel.checked_sub(2)?;
                            locals[*dst] = locals[*i].clone();
                            pc += 2;
                        }
                        [LoadConst(k), op @ (Add | Sub), StoreLocal(dst), Pop, ..]
                            if c.local_binding_kinds[*dst] == Kind::Mutable =>
                        {
                            let Constant::Int(rhs) = c.constants.get(*k)? else { return None };
                            let lhs = locals[*i].int()?;
                            self.fuel = self.fuel.checked_sub(4)?;
                            locals[*dst] = Int(if matches!(op, Add) {
                                lhs.checked_add(*rhs)?
                            } else {
                                lhs.checked_sub(*rhs)?
                            });
                            pc += 4;
                        }
                        [LoadLocal(j), LessThan, JumpIfFalse(target), Pop, ..]
                            if matches!(c.instructions.get(*target), Some(Pop)) =>
                        {
                            self.fuel = self.fuel.checked_sub(4)?;
                            pc = if locals[*i].int()? < locals[*j].int()? {
                                pc + 4
                            } else {
                                *target + 1
                            };
                        }
                        [IndexGetInPlace(slot), ..] => {
                            self.fuel = self.fuel.checked_sub(1)?;
                            let index = usize::try_from(locals[*i].int()?).ok()?;
                            stack.push(locals[*slot].at(index)?);
                            pc += 1;
                        }
                        _ => stack.push(locals.get(*i)?.clone()),
                    }
                }
                StoreLocal(i) | DefineLocal(i) => {
                    if matches!(op, StoreLocal(_))
                        && c.local_binding_kinds.get(*i)? != &Kind::Mutable
                    {
                        return None;
                    }
                    locals[*i] = stack.last()?.clone();
                }
                LoadGlobal(n) | LoadVar(n) => {
                    let value = if let Some((v, _)) = self.globals.get(n.as_str()) {
                        v.clone()
                    } else {
                        match n.as_str() {
                            "parse_json" | "len" | "print" | "args" | "utf8_encode"
                            | "parse_int" | "contains" | "push" => Native(n),
                            _ => return None,
                        }
                    };
                    stack.push(value)
                }
                DefineGlobal(n, kind) if depth == 0 && scopes == 0 => {
                    if matches!(n.as_str(), "PI" | "E" | "null") {
                        return None;
                    }
                    self.invalidate();
                    if self.globals.insert(n, (stack.last()?.clone(), *kind)).is_some() {
                        return None;
                    }
                }
                StoreGlobal(n)
                    if depth == 0 && scopes == 0 && matches!(stack.last(), Some(Function(_))) =>
                {
                    self.invalidate();
                    if self.globals.insert(n, (stack.last()?.clone(), Kind::Mutable)).is_some() {
                        return None;
                    }
                }
                StoreVar(n) | StoreGlobal(n) if depth == 0 => {
                    let (value, Kind::Mutable) = self.globals.get_mut(n.as_str())? else {
                        return None;
                    };
                    let new = stack.last()?;
                    let invalidate = matches!(value, Function(_)) || matches!(new, Function(_));
                    *value = new.clone();
                    if invalidate {
                        self.invalidate();
                    }
                }
                MakeArray(n) => {
                    let base = stack.len().checked_sub(*n)?;
                    if stack[base..].iter().any(|v| matches!(v, Array(_))) {
                        return None;
                    }
                    self.array_budget = self.array_budget.checked_sub(*n)?;
                    let a = stack.split_off(base);
                    stack.push(Array(Rc::new(a)))
                }
                IndexGet | IndexGetInPlace(_) => {
                    let key = stack.pop()?;
                    if let (IndexGet, Text(k)) = (op, &key) {
                        let Object(obj) = stack.pop()? else { return None };
                        stack.push(Int(obj.get(*k)?.as_i64()?));
                        continue;
                    }
                    let i = usize::try_from(key.int()?).ok()?;
                    let value = if let IndexGetInPlace(slot) = op {
                        locals[*slot].at(i)?
                    } else {
                        stack.pop()?.at(i)?
                    };
                    stack.push(value)
                }
                IndexSetInPlace(slot) => {
                    if c.local_binding_kinds[*slot] != Kind::Mutable {
                        return None;
                    }
                    let i = usize::try_from(stack.pop()?.int()?).ok()?;
                    let n = stack.pop()?.int()?;
                    let Array(a) = &mut locals[*slot] else { return None };
                    if Rc::strong_count(a) > 1 {
                        self.array_budget = self.array_budget.checked_sub(a.len())?;
                    }
                    *Rc::make_mut(a).get_mut(i)? = Int(n);
                    stack.push(Empty)
                }
                TryAppendAssign(crate::bytecode::MutationBinding::Local(slot), end) => {
                    if c.local_binding_kinds[*slot] != Kind::Mutable
                        || !matches!(stack.pop()?, Native("push"))
                    {
                        return None;
                    }
                    let n = stack.pop()?.int()?;
                    let Array(prev) = stack.pop()? else { return None };
                    let Array(a) = &mut locals[*slot] else { return None };
                    if !Rc::ptr_eq(&prev, a) || a.len() >= 65536 {
                        return None;
                    }
                    drop(prev);
                    self.array_budget = self
                        .array_budget
                        .checked_sub(if Rc::strong_count(a) > 1 { a.len() + 1 } else { 1 })?;
                    Rc::make_mut(a).push(Int(n));
                    pc = *end
                }
                Call(n) => {
                    let callee = stack.pop()?;
                    let base = stack.len().checked_sub(*n)?;
                    let result = match callee {
                        Native(name) => self.native(name, &stack[base..])?,
                        Function(f) if *n == 1 && depth < 31 => {
                            if let Some(result) = self.register_call(f, &stack[base])? {
                                Int(result)
                            } else {
                                self.run(f, stack.split_off(base), depth + 1)?
                            }
                        }
                        Function(f) => self.run(f, stack.split_off(base), depth + 1)?,
                        _ => return None,
                    };
                    stack.truncate(base);
                    stack.push(result)
                }
                Add | Sub | Mul | Div | Mod | Equal | NotEqual | LessThan | LessEqual
                | GreaterThan | GreaterEqual => {
                    let b = stack.pop()?.int()?;
                    let a = stack.pop()?.int()?;
                    stack.push(match op {
                        Add => Int(a.checked_add(b)?),
                        Sub => Int(a.checked_sub(b)?),
                        Mul => Int(a.checked_mul(b)?),
                        Div => Int(a.checked_div(b)?),
                        Mod => Int(a.checked_rem(b)?),
                        Equal => Bool(a == b),
                        NotEqual => Bool(a != b),
                        LessThan => Bool(a < b),
                        LessEqual => Bool(a <= b),
                        GreaterThan => Bool(a > b),
                        GreaterEqual => Bool(a >= b),
                        _ => return None,
                    })
                }
                Negate => {
                    let n = stack.pop()?.int()?;
                    stack.push(Int(n.checked_neg()?))
                }
                And | Or => {
                    let b = stack.pop()?.truth()?;
                    let a = stack.pop()?.truth()?;
                    stack.push(Bool(if matches!(op, And) { a && b } else { a || b }))
                }
                Jump(target) | JumpBack(target) => pc = *target,
                JumpIfTrue(target) | JumpIfFalse(target) => {
                    if stack.last()?.truth()? == matches!(op, JumpIfTrue(_)) {
                        pc = *target
                    }
                }
                Pop => {
                    stack.pop()?;
                }
                PushScope => scopes += 1,
                PopScope => scopes = scopes.checked_sub(1)?,
                ReleaseDeadLocal(i) => locals[*i] = Empty,
                Return => return stack.pop(),
                ReturnNone => return Some(Empty),
                _ => return None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::interpreter::Interpreter;
    #[test]
    fn light_builtins_remain_effect_free() {
        let catalog = Interpreter::get_builtin_names();
        for name in
            ["print", "args", "len", "parse_int", "contains", "push", "utf8_encode", "parse_json"]
        {
            assert!(catalog.contains(&name), "{name}");
            assert!(Interpreter::native_function_capabilities(name).is_empty(), "{name}");
        }
    }
}
