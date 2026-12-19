type Pull = unsafe extern "C" fn(*mut std::ffi::c_void, i32) -> u64;

unsafe fn collect_arguments(
    name: &str,
    fixed: &mut Vec<Value>,
    cursor: *mut std::ffi::c_void,
    pull: Pull,
) -> Option<()> {
    let plan = INSTANCE.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            *slot = Instance::new();
        }
        let host = slot.as_mut()?;
        let function = host.globals.lock().ok()?.get(name)?;
        host.vm.call_bytecode_function_from_interpreter(function, fixed.clone()).ok()
    })?;
    let Value::Array(types) = plan else { return None };
    if types.len() > 4096 {
        return None;
    }
    let mut values = Vec::with_capacity(types.len());
    for descriptor in types.iter() {
        let (tag, limit) = match descriptor {
            Value::Str(s) => (s.as_str(), -1),
            Value::Array(pair) => {
                let [Value::Str(tag), Value::Int(n)] = pair.as_slice() else { return None };
                let length = match tag.as_str() {
                    "utf8" => *n,
                    "utf8_at" => {
                        let Value::Int(v) = values.get(usize::try_from(*n).ok()?)? else {
                            return None;
                        };
                        *v
                    }
                    _ => return None,
                };
                ("utf8", i32::try_from(length).ok()?)
            }
            _ => return None,
        };
        let kind = match tag {
            "i32" => 0,
            "u32" => 1,
            "i64" => 2,
            "u64" => 3,
            "f64" => 4,
            "ptr" => 5,
            "utf8" => 6,
            "take" => 7,
            "long" => 8,
            "ulong" => 9,
            _ => return None,
        };
        let raw = unsafe { pull(cursor, kind) };
        let value = match kind {
            4 => Value::Float(f64::from_bits(raw)),
            6 => {
                let bound = if limit < 0 { None } else { Some(limit) };
                match unsafe { zbytes(raw as *const u8, bound)? } {
                    Value::Null => Value::Null,
                    Value::Bytes(b) => Value::Str(std::str::from_utf8(&b).ok()?.to_owned().into()),
                    _ => return None,
                }
            }
            7 if raw == 0 => Value::Null,
            7 => {
                let block = OWNED.lock().ok()?.remove(&(raw as usize))?;
                let data = unsafe {
                    std::slice::from_raw_parts(block.as_ptr().cast::<u8>(), block.len() * 8)
                };
                let end = data.iter().position(|b| *b == 0)?;
                Value::Str(std::str::from_utf8(&data[..end]).ok()?.to_owned().into())
            }
            _ => Value::Int(raw as i64),
        };
        values.push(value);
    }
    fixed.push(Value::Array(Arc::new(values)));
    Some(())
}

unsafe fn write_result(
    dest: *mut std::ffi::c_void,
    capacity: i32,
    ptr: i64,
) -> Option<*mut std::ffi::c_void> {
    if ptr == 0 {
        return None;
    }
    let block = OWNED.lock().ok()?.remove(&(ptr as usize))?;
    if capacity > 0 && !dest.is_null() {
        let data =
            unsafe { std::slice::from_raw_parts(block.as_ptr().cast::<u8>(), block.len() * 8) };
        let n = data.iter().position(|b| *b == 0)?.min(capacity as usize - 1);
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), dest.cast::<u8>(), n);
            dest.cast::<u8>().add(n).write(0);
        }
    }
    Some(dest)
}
