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
fn invoke(name: &str, mut args: Vec<Value>, outputs: usize, kind: &str) -> Option<(i64, Vec<i64>)> {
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
        if kind == "buffer" {
            if result.len() != 4 || outputs != 0 {
                return None;
            }
            let ptr = pin_buffer(&result)?;
            host.state = result[0].clone();
            return Some((ptr, Vec::new()));
        }
        if result.len() != outputs + 2 {
            return None;
        }
        let code = match result[1] {
            Value::Int(n) if kind != "f64" => n,
            Value::Float(n) if kind == "f64" => n.to_bits() as i64,
            _ => return None,
        };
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

// Stable allocations and foreign releases are local to this library/thread.
// Never hold a RefCell borrow while invoking a foreign release callback.
type Key = (i64, i64);
struct Lease {
    data: *const u8,
    release: usize,
    copy_tag: isize,
}
impl Drop for Lease {
    fn drop(&mut self) {
        if !self.data.is_null() && self.release != 0 && self.release as isize != self.copy_tag {
            // SAFETY: caller promises a valid void(void*) or declared sentinel.
            let release: unsafe extern "C" fn(*mut u8) =
                unsafe { std::mem::transmute(self.release) };
            unsafe { release(self.data.cast_mut()) };
        }
    }
}
impl Lease {
    unsafe fn copy(&self, n: i32, terminated: bool) -> Option<Value> {
        if self.data.is_null() {
            return Some(Value::Null);
        }
        let data = if n < 0 && terminated {
            unsafe { std::ffi::CStr::from_ptr(self.data.cast()).to_bytes() }
        } else {
            unsafe { std::slice::from_raw_parts(self.data, usize::try_from(n).ok()?) }
        };
        Some(Value::Bytes(Arc::new(data.to_vec())))
    }
}
thread_local! {
    static LEASES:RefCell<std::collections::BTreeMap<Key,Lease>> = const {RefCell::new(std::collections::BTreeMap::new())};
    static BUFFERS:RefCell<std::collections::BTreeMap<Key,Box<[u8]>>> = const {RefCell::new(std::collections::BTreeMap::new())};
}
fn replace_lease(key: Key, next: Option<Lease>) {
    let old = LEASES.with(|cell| {
        let mut map = cell.borrow_mut();
        if let Some(item) = next {
            if !item.data.is_null() && item.release != 0 && item.release as isize != item.copy_tag {
                return map.insert(key, item);
            }
        }
        map.remove(&key)
    });
    drop(old);
}
fn clear_leases(owner: i64) {
    let old = LEASES.with(|cell| {
        let mut map = cell.borrow_mut();
        let keys: Vec<_> =
            map.range((owner, i64::MIN)..=(owner, i64::MAX)).map(|(k, _)| *k).collect();
        keys.into_iter().filter_map(|k| map.remove(&k)).collect::<Vec<_>>()
    });
    drop(old);
}
fn clear_buffers(owner: i64) {
    BUFFERS.with(|cell| cell.borrow_mut().retain(|k, _| k.0 != owner));
}
fn pin_buffer(result: &[Value]) -> Option<i64> {
    let (Value::Int(owner), Value::Int(index)) = (&result[2], &result[3]) else { return None };
    let data: &[u8] = match &result[1] {
        Value::Null => return Some(0),
        Value::Bytes(bytes) => bytes,
        Value::Str(s) => s.as_bytes(),
        _ => return None,
    };
    BUFFERS.with(|cell| {
        let mut buffers = cell.borrow_mut();
        let entry = buffers.entry((*owner, *index)).or_default();
        if entry.len() != data.len() + 1 || &entry[..data.len()] != data {
            let mut bytes = data.to_vec();
            bytes.push(0);
            *entry = bytes.into_boxed_slice();
        }
        Some(entry.as_ptr() as usize as i64)
    })
}
