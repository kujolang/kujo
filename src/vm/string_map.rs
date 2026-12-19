//! A bounded, effect-free map prefix for string transformations. Resolve implicit
//! locals once, then reuse slots instead of constructing a VM frame per string.
//! Nothing escapes a failed row. The regular VM handles that row and the tail.
use super::*;
use crate::bytecode::MutationBinding;
use crate::interpreter::native_functions::{collections, strings};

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
        if !matches!(row, Value::Str(_)) {
            break;
        }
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

struct Plan<'a> {
    chunk: &'a BytecodeChunk,
    names: Vec<&'a str>,
    natives: Vec<&'a str>,
    slots: Vec<usize>,
    locals: Vec<Value>,
    stack: Vec<Value>,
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
        let locals = vec![Value::Null; chunk.local_count + names.len()];
        Some(Self { chunk, names, natives, slots, locals, stack: Vec::with_capacity(12) })
    }

    fn run(&mut self, param: usize, row: &Value) -> Option<Value> {
        use OpCode::*;
        let c = self.chunk;
        let code = &c.instructions;
        let stack = &mut self.stack;
        let locals = &mut self.locals;
        locals.fill(Value::Null);
        *locals.get_mut(param)? = row.clone();
        stack.clear();
        let mut ip = 0;
        // Bound speculative work even for an unrecognized or long loop.
        for _ in 0..2048 {
            let pos = ip;
            let op = code.get(pos)?;
            ip += 1;
            match op {
                LoadConst(k) => stack.push(match c.constants.get(*k)? {
                    Constant::String(_) => Value::Str(c.string_literal(*k)),
                    Constant::Int(n) => Value::Int(*n),
                    _ => return None,
                }),
                LoadLocal(_) | LoadVar(_) if self.slots[pos] != usize::MAX => {
                    let slot = if let LoadLocal(i) = op { *i } else { self.slots[pos] };
                    let value = locals.get(slot)?;
                    if matches!(value, Value::Null) {
                        return None;
                    }
                    stack.push(value.clone());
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
                        let mut item = stack.pop();
                        if VM::value_nesting_depth(item.as_ref()?)
                            >= runtime_limits::DEFAULT_MAX_VALUE_NESTING_DEPTH
                        {
                            return None;
                        }
                        if !crate::interpreter::assignment::append_rebinding(
                            locals.get_mut(slot)?,
                            &mut stack.pop(),
                            &mut item,
                        ) {
                            return None;
                        }
                        ip = *end;
                        continue;
                    }
                    let Call(argc) = code.get(ip)? else { return None };
                    ip += 1;
                    let base = stack.len().checked_sub(*argc)?;
                    let args = &stack[base..];
                    let value = match (n.as_str(), args) {
                        ("__vm_for_iterable", [Value::Array(_)]) => continue,
                        ("len", [Value::Array(xs)]) => Value::Int(xs.len() as i64),
                        ("trim", [Value::Str(_)]) | ("split", [Value::Str(_), Value::Str(_)]) => {
                            strings::handle(n, args)?
                        }
                        ("join", [Value::Array(xs), Value::Str(_)])
                            if xs.iter().all(|x| matches!(x, Value::Str(_))) =>
                        {
                            strings::handle(n, args)?
                        }
                        ("slice", [Value::Array(xs), Value::Int(a), Value::Int(b)]) => {
                            let (lo, hi) = collections::normalize_slice_bounds(xs.len(), *a, *b);
                            Value::array(xs[lo..hi].to_vec())
                        }
                        _ => return None,
                    };
                    stack.truncate(base);
                    stack.push(value);
                }
                MakeArray(0) => stack.push(Value::array(Vec::new())),
                MakeDictWithKeys(keys) => {
                    let base = stack.len().checked_sub(keys.len())?;
                    if !stack[base..]
                        .iter()
                        .all(|v| matches!(v, Value::Str(_) | Value::Int(_) | Value::Bool(_)))
                    {
                        return None;
                    }
                    let values = stack.split_off(base);
                    stack.push(Value::FixedDict { keys: keys.clone(), values: values.into() });
                }
                IndexGet | IndexGetInPlace(_) => {
                    let Value::Int(idx) = stack.pop()? else { return None };
                    let obj =
                        if let IndexGetInPlace(s) = op { locals.get(*s)? } else { stack.last()? };
                    let Value::Array(xs) = obj else { return None };
                    let value = xs.get(usize::try_from(idx).ok()?)?.clone();
                    if matches!(op, IndexGet) {
                        stack.pop()?;
                    }
                    stack.push(value);
                }
                ForNext(end) => {
                    let (Value::Int(i), Value::Array(xs)) = (stack.pop()?, stack.pop()?) else {
                        return None;
                    };
                    if let Some(v) = xs.get(usize::try_from(i).ok()?) {
                        stack.push(v.clone())
                    } else {
                        ip = *end
                    }
                }
                Equal | NotEqual => {
                    let b = stack.pop()?;
                    let a = stack.pop()?;
                    if !matches!(
                        (&a, &b),
                        (Value::Int(_), Value::Int(_)) | (Value::Str(_), Value::Str(_))
                    ) {
                        return None;
                    }
                    stack.push(Value::Bool(Value::equals(&a, &b) == matches!(op, Equal)));
                }
                Add | GreaterThan => {
                    let (Value::Int(b), Value::Int(a)) = (stack.pop()?, stack.pop()?) else {
                        return None;
                    };
                    stack.push(if matches!(op, Add) {
                        Value::Int(a.checked_add(b)?)
                    } else {
                        Value::Bool(a > b)
                    });
                }
                JumpIfFalse(end) => {
                    if !stack.last()?.is_truthy() {
                        ip = *end
                    }
                }
                Jump(end) | JumpBack(end) => ip = *end,
                Pop => {
                    stack.pop()?;
                }
                Return => return stack.pop(),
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
