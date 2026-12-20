// Included only for trusted native exports opting into module dispatch.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
compile_error!("native module dispatch is unavailable on this platform");

mod native_modules {
    use super::{take_message, Initializer, Value};
    use std::collections::BTreeMap;
    use std::ffi::{c_char, c_void, CStr, CString};
    use std::sync::Mutex;

    #[cfg_attr(target_os = "linux", link(name = "dl"))]
    extern "C" {
        fn dlopen(path: *const c_char, flags: i32) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> i32;
        fn dlerror() -> *const c_char;
    }
    // RTLD_NOW and local visibility. Resolve only against this handle.
    #[cfg(target_os = "macos")]
    const FLAGS: i32 = 2 | 4 | 0x100;
    #[cfg(target_os = "linux")]
    const FLAGS: i32 = 2;

    static LIVE: Mutex<(i64, BTreeMap<i64, (i64, usize)>)> = Mutex::new((0, BTreeMap::new()));

    struct Image(*mut c_void);
    impl Drop for Image {
        fn drop(&mut self) {
            unsafe {
                dlclose(self.0);
            }
        }
    }
    fn error() -> Value {
        let text = unsafe { dlerror() };
        if text.is_null() {
            return Value::Null;
        }
        Value::Str(unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned().into())
    }
    fn names(items: &[Value]) -> Option<Vec<CString>> {
        items
            .iter()
            .map(|v| match v {
                Value::Str(s) if !s.is_empty() => CString::new(s.as_bytes()).ok(),
                _ => None,
            })
            .collect()
    }
    fn report(phase: i64, token: i64, status: i64, detail: Value) -> Value {
        Value::Array(vec![Value::Int(phase), Value::Int(token), Value::Int(status), detail].into())
    }

    pub(super) fn load(items: &[Value], table: *const c_void) -> Option<Value> {
        let [Value::Int(owner), Value::Array(paths), Value::Array(entries)] = items else {
            return None;
        };
        let paths = names(paths)?;
        let entries = names(entries)?;
        if *owner == 0 || paths.is_empty() || entries.is_empty() {
            return None;
        }
        let mut detail = Value::Null;
        let mut loaded = None;
        for path in paths {
            let handle = unsafe { dlopen(path.as_ptr(), FLAGS) };
            if !handle.is_null() {
                loaded = Some(Image(handle));
                break;
            }
            detail = error();
        }
        let Some(image) = loaded else { return Some(report(1, 0, 0, detail)) };
        for entry in entries {
            let address = unsafe { dlsym(image.0, entry.as_ptr()) };
            if address.is_null() {
                detail = error();
                continue;
            }
            // Only trusted programs may name an initializer. The module
            // must export a function of exactly the declared signature.
            let callback = unsafe { std::mem::transmute::<*mut c_void, Initializer>(address) };
            let mut message = std::ptr::null_mut();
            let rc = unsafe { callback(*owner as usize as *mut _, &mut message, table) };
            let token = {
                let mut live = LIVE.lock().ok()?;
                let id = live.0.checked_add(1)?;
                live.0 = id;
                live.1.insert(id, (*owner, image.0 as usize));
                id
            };
            std::mem::forget(image);
            let diagnostic = take_message(message).unwrap_or(Value::Null);
            return Some(report(0, token, i64::from(rc), diagnostic));
        }
        Some(report(2, 0, 0, detail))
    }
    pub(super) fn release(owner: i64, items: &[Value]) -> Option<()> {
        let [Value::Int(token)] = items else { return None };
        let handle = {
            let mut live = LIVE.lock().ok()?;
            if live.1.get(token)?.0 != owner {
                return None;
            }
            live.1.remove(token)?.1
        };
        drop(Image(handle as *mut c_void));
        Some(())
    }
}
fn visitor_value(action: &Value, ctx: i64, items: &[Value]) -> Option<Option<Value>> {
    match action {
        Value::Str(name) if name.as_ref() == "module_load" => {
            Some(Some(native_modules::load(items, module_table())?))
        }
        Value::Str(name) if name.as_ref() == "module_close" => {
            native_modules::release(ctx, items)?;
            Some(None)
        }
        _ => Some(call_visitor(action, ctx, items)?.map(Value::Int)),
    }
}
