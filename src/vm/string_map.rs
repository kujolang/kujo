//! A bounded, effect-free map prefix for string transformations. Resolve implicit
//! locals once, then reuse slots instead of constructing a VM frame per string.
//! Nothing escapes a failed row. The regular VM handles that row and the tail.
use super::*;
use crate::bytecode::MutationBinding;
use crate::interpreter::native_functions::collections;

pub(super) fn prefix(vm: &VM, func: &Value, rows: &[Value], out: &mut Vec<Value>) {
    if !matches!(rows.first(), Some(Value::Str(_)))
        || vm.interpreter.task_cancellation.is_some()
        || measurement::is_enabled()
        || std::env::var_os("DEBUG_VM").is_some()
    {
        return;
    }
    let Value::BytecodeFunction { chunk, captured, .. } = func else { return };
    if !captured.is_empty()
        || chunk.lexical_self.is_some()
        || chunk.is_async
        || chunk.is_generator
        || chunk.local_count > 128
        || chunk.instructions.len() > 512
        || chunk.call_metadata().has_try
    {
        return;
    }
    let [(Some(param), false)] = chunk.parameter_bindings() else { return };
    let Some(mut plan) = Plan::new(chunk) else { return };
    let Ok(_depth) = runtime_limits::CallbackBridgeGuard::enter() else { return };
    for row in rows {
        let Value::Str(row) = row else { break };
        // Only local values and pure builtins are used while holding the
        // snapshot lock. Do not retain a guard across rows or during fallback.
        let Ok(env) = vm.globals.try_lock() else { break };
        if env.has_live_capture()
            || plan.names.iter().any(|n| env.contains_binding(n))
            || plan
                .natives
                .iter()
                .any(|n| !env.module_native_is_unshadowed(n) && env.contains_binding(n))
        {
            break;
        }
        let Some(result) = plan.run(*param, row) else { break };
        out.push(result);
    }
}

// Slices borrow the immutable input or constant pool. A range in the
// per-row parts buffer always refers to one split, even after later splits.
// Array snapshots carry a length: stale aliases must take normal VM fallback.
#[derive(Clone, Copy)]
enum Slot<'a> {
    Empty,
    Text(&'a str),
    Int(i64),
    Bool(bool),
    Parts(usize, usize),
    Output(usize),
    Record,
}

impl Slot<'_> {
    fn scalar(self, cache: &mut [Option<Arc<String>>; 64]) -> Option<Value> {
        Some(match self {
            Self::Text(s) if s.len() <= 96 => {
                let bytes = s.as_bytes();
                let index = (s.len() * 7
                    + bytes.first().copied().unwrap_or(0) as usize
                    + bytes.last().copied().unwrap_or(0) as usize)
                    % cache.len();
                let cell = &mut cache[index];
                if !cell.as_ref().is_some_and(|old| old.as_str() == s) {
                    *cell = Some(Arc::new(s.to_owned()));
                }
                Value::Str(cell.as_ref()?.clone())
            }
            Self::Text(s) => Value::str(s.to_owned()),
            Self::Int(n) => Value::Int(n),
            Self::Bool(b) => Value::Bool(b),
            _ => return None,
        })
    }
}

struct Plan<'a> {
    chunk: &'a BytecodeChunk,
    names: Vec<&'a str>,
    natives: Vec<&'a str>,
    slots: Vec<usize>,
    locals: Vec<Slot<'a>>,
    stack: Vec<Slot<'a>>,
    cache: [Option<Arc<String>>; 64],
    parts: Vec<(&'a str, &'a str, &'a str)>,
}

impl<'a> Plan<'a> {
    fn new(chunk: &'a BytecodeChunk) -> Option<Self> {
        let mut names = Vec::new();
        let mut natives = Vec::new();
        let code = &chunk.instructions;
        // Restrict speculation to string pipelines. Never specialize scalar
        // arithmetic callbacks that are eligible for native compilation.
        if !code
            .iter()
            .any(|op| matches!(op,OpCode::LoadVar(n)|OpCode::LoadGlobal(n) if n=="split"))
        {
            return None;
        }
        for op in code {
            if let OpCode::StoreVar(n) = op {
                if Interpreter::is_builtin_name(n) || n == &chunk.params[0] {
                    return None;
                }
                if !names.contains(&n.as_str()) {
                    names.push(n.as_str())
                }
            }
        }
        let mut slots = vec![0; code.len()];
        for (i, op) in code.iter().enumerate() {
            match op {
                OpCode::StoreVar(n) | OpCode::LoadVar(n) if names.contains(&n.as_str()) => {
                    slots[i] = chunk.local_count + names.iter().position(|s| *s == n.as_str())?;
                }
                OpCode::LoadVar(n) | OpCode::LoadGlobal(n) => {
                    if !matches!(
                        n.as_str(),
                        "trim"
                            | "split"
                            | "join"
                            | "slice"
                            | "len"
                            | "push"
                            | "append"
                            | "__vm_for_iterable"
                    ) || !Interpreter::is_builtin_name(n)
                        || !Interpreter::native_function_capabilities(n).is_empty()
                        || n == &chunk.params[0]
                    {
                        return None;
                    }
                    if !natives.contains(&n.as_str()) {
                        natives.push(n.as_str())
                    }
                    slots[i] = usize::MAX;
                }
                OpCode::StoreLocal(s)
                    if chunk
                        .local_binding_kinds
                        .get(*s)
                        .is_some_and(|k| *k != BytecodeBindingKind::Mutable) =>
                {
                    return None
                }
                _ => {}
            }
        }
        let locals = vec![Slot::Empty; chunk.local_count + names.len()];
        Some(Self {
            chunk,
            names,
            natives,
            slots,
            locals,
            stack: Vec::with_capacity(12),
            cache: std::array::from_fn(|_| None),
            parts: Vec::new(),
        })
    }

    fn run(&mut self, param: usize, row: &'a str) -> Option<Value> {
        use OpCode::*;
        let c = self.chunk;
        let code = &c.instructions;
        let stack = &mut self.stack;
        let locals = &mut self.locals;
        let parts = &mut self.parts;
        parts.clear();
        let mut output = None;
        let mut record = None;
        locals.fill(Slot::Empty);
        *locals.get_mut(param)? = Slot::Text(row);
        stack.clear();
        let mut ip = 0;
        // Bound speculative work even for an unrecognized or long loop.
        for _ in 0..2048 {
            let pos = ip;
            let op = code.get(pos)?;
            ip += 1;
            if record.is_some() && !matches!(op, LoadGlobal(_) | LoadVar(_) | Return) {
                return None;
            }
            match op {
                LoadConst(k) => stack.push(match c.constants.get(*k)? {
                    Constant::String(text) => Slot::Text(text),
                    Constant::Int(n) => Slot::Int(*n),
                    _ => return None,
                }),
                LoadLocal(_) | LoadVar(_) if self.slots[pos] != usize::MAX => {
                    let slot = if let LoadLocal(i) = op { *i } else { self.slots[pos] };
                    let value = locals.get(slot)?;
                    if matches!(value, Slot::Empty) {
                        return None;
                    }
                    stack.push(*value);
                }
                StoreVar(_) | DefineLocal(_) | StoreLocal(_) => {
                    let slot = match op {
                        DefineLocal(i) | StoreLocal(i) => *i,
                        _ => self.slots[pos],
                    };
                    if !matches!(code.get(ip), Some(Pop)) {
                        return None;
                    }
                    ip += 1;
                    *locals.get_mut(slot)? = stack.pop()?;
                }
                LoadVar(n) | LoadGlobal(n) => {
                    if matches!(n.as_str(), "push" | "append") {
                        let TryAppendAssign(binding, end) = code.get(ip)? else { return None };
                        let slot = match binding {
                            MutationBinding::Named(key) => {
                                c.local_count
                                    + self.names.iter().position(|s| *s == key.as_str())?
                            }
                            MutationBinding::Local(k)
                                if c.local_binding_kinds.get(*k)
                                    == Some(&BytecodeBindingKind::Mutable) =>
                            {
                                *k
                            }
                            _ => return None,
                        };
                        // Only a freshly constructed scalar record can be appended.
                        // It has fixed depth, and must be consumed immediately.
                        let (Slot::Record, Slot::Output(len)) = (stack.pop()?, stack.pop()?) else {
                            return None;
                        };
                        let dest = locals.get_mut(slot)?;
                        let values: &mut Vec<Value> = output.as_mut()?;
                        if !matches!(*dest,Slot::Output(n) if n == len && len == values.len()) {
                            return None;
                        }
                        values.push(record.take()?);
                        *dest = Slot::Output(len + 1);
                        ip = *end;
                        continue;
                    }
                    let Call(argc) = code.get(ip)? else { return None };
                    ip += 1;
                    let base = stack.len().checked_sub(*argc)?;
                    let args = &stack[base..];
                    let value = match (n.as_str(), args) {
                        ("__vm_for_iterable", [Slot::Parts(..)]) => continue,
                        ("len", [Slot::Parts(lo, hi)]) => Slot::Int((hi - lo) as i64),
                        ("trim", [Slot::Text(text)]) => Slot::Text(text.trim()),
                        ("split", [Slot::Text(text), Slot::Text(delim)]) => {
                            let start = parts.len();
                            for part in text.split(*delim) {
                                if parts.len() >= 4096 {
                                    return None;
                                }
                                parts.push((part, *text, *delim));
                            }
                            Slot::Parts(start, parts.len())
                        }
                        ("slice", [Slot::Parts(start, end), Slot::Int(a), Slot::Int(b)]) => {
                            let (lo, hi) = collections::normalize_slice_bounds(end - start, *a, *b);
                            Slot::Parts(start + lo, start + hi)
                        }
                        ("join", [Slot::Parts(lo, hi), Slot::Text(separator)]) => {
                            if lo == hi {
                                Slot::Text("")
                            } else {
                                let (first, source, delimiter) = parts[*lo];
                                if delimiter != *separator {
                                    return None;
                                }
                                // Joining a contiguous slice by its own separator
                                // recovers the original text, including empty fields.
                                let last = parts[hi - 1].0;
                                let from = (first.as_ptr() as usize)
                                    .checked_sub(source.as_ptr() as usize)?;
                                let to = (last.as_ptr() as usize)
                                    .checked_sub(source.as_ptr() as usize)?
                                    + last.len();
                                Slot::Text(source.get(from..to)?)
                            }
                        }
                        _ => return None,
                    };
                    stack.truncate(base);
                    stack.push(value);
                }
                MakeArray(0) if output.is_none() => {
                    output = Some(Vec::new());
                    stack.push(Slot::Output(0));
                }
                MakeDictWithKeys(keys) if record.is_none() => {
                    let base = stack.len().checked_sub(keys.len())?;
                    let values = stack[base..]
                        .iter()
                        .copied()
                        .map(|v| v.scalar(&mut self.cache))
                        .collect::<Option<Vec<_>>>()?;
                    stack.truncate(base);
                    record =
                        Some(Value::FixedDict { keys: keys.clone(), values: Arc::new(values) });
                    stack.push(Slot::Record);
                }
                IndexGet | IndexGetInPlace(_) => {
                    let Slot::Int(idx) = stack.pop()? else { return None };
                    let obj =
                        if let IndexGetInPlace(s) = op { *locals.get(*s)? } else { stack.pop()? };
                    let Slot::Parts(lo, hi) = obj else { return None };
                    stack.push(Slot::Text(parts[lo..hi].get(usize::try_from(idx).ok()?)?.0));
                }
                ForNext(end) => {
                    let (Slot::Int(i), Slot::Parts(lo, hi)) = (stack.pop()?, stack.pop()?) else {
                        return None;
                    };
                    if let Some(v) = parts[lo..hi].get(usize::try_from(i).ok()?) {
                        stack.push(Slot::Text(v.0))
                    } else {
                        ip = *end
                    }
                }
                Equal | NotEqual => {
                    let equal = match (stack.pop()?, stack.pop()?) {
                        (Slot::Int(a), Slot::Int(b)) => a == b,
                        (Slot::Text(a), Slot::Text(b)) => a == b,
                        _ => return None,
                    };
                    stack.push(Slot::Bool(equal == matches!(op, Equal)));
                }
                Add | GreaterThan => {
                    let (Slot::Int(b), Slot::Int(a)) = (stack.pop()?, stack.pop()?) else {
                        return None;
                    };
                    stack.push(if matches!(op, Add) {
                        Slot::Int(a.checked_add(b)?)
                    } else {
                        Slot::Bool(a > b)
                    });
                }
                JumpIfFalse(end) => {
                    let Slot::Bool(truth) = stack.last()? else { return None };
                    if !truth {
                        ip = *end
                    }
                }
                Jump(end) | JumpBack(end) => ip = *end,
                Pop => {
                    stack.pop()?;
                }
                Return => {
                    return match stack.pop()? {
                        Slot::Output(n) => output.filter(|v| v.len() == n).map(Value::array),
                        Slot::Record => record,
                        other => other.scalar(&mut self.cache),
                    }
                }
                _ => return None,
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_bridge_borrowed_slices_keep_delimiters_and_fall_back_on_mismatch() {
        for (delimiter, expected) in [("🌱", Some("🌱b🌱")), ("-", None)] {
            let source = format!(
                r#"func tail(s) {{
                pieces := split(s, "🌱")
                return join(slice(pieces, 1, len(pieces)), "{delimiter}")
            }}
            return tail"#
            );
            let mut vm = VM::new();
            let ast = crate::parser::Parser::new(crate::lexer::tokenize(&source).unwrap()).parse();
            let f = vm.execute(crate::compiler::Compiler::new().compile(&ast).unwrap()).unwrap();
            let mut out = vec![];
            prefix(&vm, &f, &[Value::str("a🌱🌱b🌱".into())], &mut out);
            match expected {
                Some(s) => assert!(matches!(&out[..],[Value::Str(v)] if v.as_str()==s)),
                None => assert!(out.is_empty()),
            }
        }
    }

    #[test]
    fn map_bridge_string_slots_preserve_output_and_stop_before_shadowed_calls() {
        let src = r#"func fields(input) {
            result := []
            for token in split(input, ";") {
                clean := trim(token)
                if clean != "" {
                    bits := split(clean, "=")
                    key := "default"
                    if len(bits) > 1 {
                        first := trim(bits[0])
                        if first != "" { key = first }
                        if len(bits) == 2 { clean = trim(bits[1]) }
                        else { clean = trim(join(slice(bits,1,len(bits)),"=")) }
                    }
                    result = push(result, {"key":key,"value":clean})
                }
            }
            return result
        }
        return fields"#;
        let mut vm = VM::new();
        let ast = crate::parser::Parser::new(crate::lexer::tokenize(src).unwrap()).parse();
        let program = crate::compiler::Compiler::new().compile(&ast).unwrap();
        let f = vm.execute(program).unwrap();
        let inputs =
            [Value::str(" a = b=c ; ;🌱= 4 ".into()), Value::str("solo".into()), Value::Int(3)];
        let mut out = Vec::new();
        prefix(&vm, &f, &inputs, &mut out);
        let Value::BytecodeFunction { chunk, .. } = &f else { panic!() };
        assert_eq!(out.len(), 2, "{:?}", chunk.instructions);
        let actual = crate::builtins::to_json(&Value::array(out)).unwrap();
        assert_eq!(
            actual,
            r#"[[{"key":"a","value":"b=c"},{"key":"🌱","value":"4"}],[{"key":"default","value":"solo"}]]"#
        );
        for name in ["clean", "trim"] {
            let vm = VM::new();
            vm.globals.lock().unwrap().define(name.into(), Value::Int(1));
            let mut out = Vec::new();
            prefix(&vm, &f, &inputs, &mut out);
            assert!(out.is_empty());
        }
    }
}
