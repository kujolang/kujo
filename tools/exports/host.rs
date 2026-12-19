use kujo::{
    compiler::Compiler,
    interpreter::{Environment, Value},
    parser::Parser,
    vm::VM,
};
use std::{
    cell::RefCell,
    sync::{Arc, Mutex},
};

unsafe fn text(p: *const i8, n: i32) -> Option<Value> {
    if p.is_null() {
        return Some(Value::Null);
    }
    let bytes = if n < 0 {
        unsafe { std::ffi::CStr::from_ptr(p.cast()).to_bytes() }
    } else {
        unsafe { std::slice::from_raw_parts(p.cast::<u8>(), n as usize) }
            .split(|b| *b == 0)
            .next()?
    };
    Some(Value::Str(std::str::from_utf8(bytes).ok()?.to_owned().into()))
}
struct Instance {
    vm: VM,
    globals: Arc<Mutex<Environment>>,
    state: Value,
}
impl Instance {
    fn new() -> Option<Self> {
        let tokens = kujo::lexer::tokenize_with_file(SOURCE, None).ok()?;
        let parsed = Parser::new(tokens).parse_with_diagnostics();
        if !parsed.diagnostics.is_empty() {
            return None;
        }
        let chunk = Compiler::new().compile_with_optimization(&parsed.stmts, false).ok()?;
        let mut vm = VM::new();
        vm.set_jit_enabled(false);
        let mut env = Environment::new();
        for (k, v) in kujo::builtins::get_builtins() {
            env.set(k, v);
        }
        env.set("null".into(), Value::Null);
        let globals = Arc::new(Mutex::new(env));
        vm.set_globals(globals.clone());
        vm.execute(chunk).ok()?;
        Some(Self { vm, globals, state: Value::Null })
    }
}
thread_local! {static INSTANCE:RefCell<Option<Instance>>=const{RefCell::new(None)};}
fn invoke(name: &str, mut args: Vec<Value>, outputs: usize) -> Option<(i32, Vec<i64>)> {
    INSTANCE.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            *slot = Instance::new();
        }
        let host = slot.as_mut()?;
        let function = host.globals.lock().ok()?.get(name)?;
        args.insert(0, host.state.clone());
        let Value::Array(result) =
            host.vm.call_bytecode_function_from_interpreter(function, args).ok()?
        else {
            return None;
        };
        if result.len() != outputs + 2 {
            return None;
        }
        let Value::Int(code) = result[1] else { return None };
        let code = i32::try_from(code).ok()?;
        let values = result[2..]
            .iter()
            .map(|v| match v {
                Value::Int(n) => Some(*n),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        host.state = result[0].clone();
        Some((code, values))
    })
}
