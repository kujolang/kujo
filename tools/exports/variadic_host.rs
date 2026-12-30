type Pull = unsafe extern "C" fn(*mut std::ffi::c_void, i32) -> u64;

impl OrderedOutputs {
    // Repeated destinations are intentional. The last non-skipped value wins.
    unsafe fn publish(self) {
        for (ptr, value) in self.pointers.into_iter().zip(self.staged) {
            if let Some(n) = value { unsafe { ptr.write_unaligned(n); } }
        }
    }
}

type PendingCodeNotice = (i64, i64, Option<Registered>);

// A declaration owns one slot. Commit only after the Kujo handler succeeds.
fn publish_code_notice(pending: Option<PendingCodeNotice>) {
    if let Some((owner, token, callback)) = pending {
        VISITORS.with(|map| {
            let mut entries = map.borrow_mut();
            entries.retain(|_, (key, cb)| *key != owner || !matches!(cb, Registered::CodeNotice(_)));
            if let Some(cb) = callback { entries.insert(token, (owner, cb)); }
        });
    }
}

unsafe fn collect_arguments(
    name: &str,
    fixed: &mut Vec<Value>,
    cursor: *mut std::ffi::c_void,
    pull: Pull,
    mut output: Option<&mut *mut i32>,
    mut wide: Option<&mut *mut u64>,
    mut ordered: Option<&mut OrderedOutputs>,
    stateful: bool,
    allow_notice: bool,
) -> Option<Option<PendingCodeNotice>> {
    let mut pending = None;
    let plan = INSTANCE.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            *slot = Instance::new();
        }
        let host = slot.as_mut()?;
        let function = host.globals.lock().ok()?.get(name)?;
        let mut inputs = fixed.clone();
        if stateful { inputs.insert(0, host.state.clone()); }
        host.vm.call_bytecode_function_from_interpreter(function, inputs).ok()
    })?;
    let Value::Array(types) = plan else { return None };
    if types.len() > 4096 {
        return None;
    }
    let mut values = Vec::with_capacity(types.len());
    for descriptor in types.iter() {
        let mut characters = false;
        let (tag, limit) = match descriptor {
            Value::Str(s) => (s.as_str(), -1),
            Value::Array(pair) => {
                let [Value::Str(tag), Value::Int(n)] = pair.as_slice() else { return None };
                characters = tag.starts_with("chars");
                let length = match tag.as_str() {
                    "utf8" | "chars" => *n,
                    "utf8_at" | "utf8_abs_at" | "chars_at" | "chars_abs_at" => {
                        let Value::Int(v) = values.get(usize::try_from(*n).ok()?)? else {
                            return None;
                        };
                        if tag.ends_with("_abs_at") {
                            i32::try_from(*v).ok()?.checked_abs().unwrap_or(-1) as i64
                        } else {
                            *v
                        }
                    }
                    _ => return None,
                };
                ("utf8", i32::try_from(length).ok()?)
            }
            _ => return None,
        };
        // A target property is a synthetic input. Do not advance va_list.
        if tag == "native_le" {
            values.push(Value::Bool(cfg!(target_endian = "little")));
            continue;
        }
        let kind = match tag {
            "i32" => 0,
            "u32" => 1,
            "i64" => 2,
            "u64" => 3,
            "f64" => 4,
            "ptr" => 5,
            "utf8" => 6,
            "take" => 7,
            "take_sized" if ordered.is_some() => 7,
            "long" => 8,
            "ulong" => 9,
            "out32" if output.is_some() || ordered.is_some() => 10,
            "out64" if wide.is_some() => 12,
            "code_notice" if allow_notice && pending.is_none() => 11,
            _ => return None,
        };
        let raw = unsafe { pull(cursor, kind) };
        let value = match kind {
            12 => {
                *wide.take()? = raw as *mut u64;
                Value::Bool(raw != 0)
            }
            11 => {
                // The generated C cursor extracts the exact function-pointer
                // type. Only native callers can supply this value.
                let owner = name.as_ptr() as usize as i64;
                let callback = if raw == 0 { None } else {
                    let f = unsafe { std::mem::transmute::<usize, CodeNotice>(raw as usize) };
                    Some(Registered::CodeNotice(f))
                };
                let token = visitor_token(owner, callback)?;
                pending = Some((owner, token, callback));
                Value::Int(token)
            }
            10 => {
                if let Some(slots) = ordered.as_mut() {
                    slots.pointers.push(raw as *mut i32);
                } else {
                    *output.take()? = raw as *mut i32;
                }
                Value::Bool(raw != 0)
            }
            4 => Value::Float(f64::from_bits(raw)),
            6 => {
                let bound = if limit < 0 {
                    None
                } else if characters && raw != 0 {
                    let mut offset = 0usize;
                    let p = raw as *const u8;
                    for _ in 0..limit {
                        let b = unsafe { p.add(offset).read() };
                        let width = match b {
                            0 => break,
                            1..=127 => 1,
                            194..=223 => 2,
                            224..=239 => 3,
                            240..=244 => 4,
                            _ => return None,
                        };
                        // Validate each continuation before advancing past a possible terminator.
                        for j in 1..width {
                            if unsafe { p.add(offset + j).read() } & 0xc0 != 0x80 {
                                return None;
                            }
                        }
                        offset += width;
                    }
                    Some(i32::try_from(offset).ok()?)
                } else {
                    Some(limit)
                };
                match unsafe { zbytes(raw as *const u8, bound)? } {
                    Value::Null => Value::Null,
                    Value::Bytes(b) => Value::Str(std::str::from_utf8(&b).ok()?.to_owned().into()),
                    _ => return None,
                }
            }
            7 if raw == 0 => Value::Null,
            7 => {
                let consumed;
                let block: &[u64] = if tag == "take_sized" {
                    ordered.as_mut()?.taken.take(values.len(), raw as usize)?
                } else {
                    consumed = OWNED.lock().ok()?.remove(&(raw as usize))?;
                    &consumed
                };
                let data = unsafe {
                    std::slice::from_raw_parts(block.as_ptr().cast::<u8>(), block.len() * 8)
                };
                let end = data.iter().position(|b| *b == 0)?;
                let text = Value::Str(std::str::from_utf8(&data[..end]).ok()?.to_owned().into());
                if tag == "take_sized" {
                    Value::Array(vec![text, Value::Int(i64::try_from(data.len()).ok()?)].into())
                } else {
                    text
                }
            }
            _ => Value::Int(raw as i64),
        };
        values.push(value);
    }
    fixed.push(Value::Array(Arc::new(values)));
    Some(pending)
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
