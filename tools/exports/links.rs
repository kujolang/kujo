// A record contributes exactly one writable link field. All other
// fields remain caller-owned. Never chase a foreign link to find nodes.
struct LinkLayout<'a> {
    methods: &'a [(i64, Registered)],
    known: &'static Mutex<std::collections::BTreeSet<usize>>,
    statics: &'a [usize],
    incoming: usize,
    offset: usize,
}

fn invoke_links(
    name: &str,
    mut args: Vec<Value>,
    _: usize,
    kind: &str,
    layout: LinkLayout<'_>,
) -> Option<(i64, Vec<i64>)> {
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
        let [state, Value::Int(code), publication] = result.as_slice() else {
            return None;
        };
        let mut known = layout.known.lock().ok()?;
        let handle = *code as usize;
        if kind == "handle" {
            if handle as i64 != *code {
                return None;
            }
            // A warm lookup must not write links or retire callbacks.
            if matches!(publication, Value::Null) {
                if handle != 0 && !known.contains(&handle) && !layout.statics.contains(&handle) {
                    return None;
                }
                host.state = state.clone();
                return Some((*code, Vec::new()));
            }
        } else {
            i32::try_from(*code).ok()?;
        }
        let Value::Array(order) = publication else { return None };
        let mut seen = std::collections::BTreeSet::new();
        let mut keys = Vec::new();
        for item in order.iter() {
            let Value::Int(key) = item else { return None };
            let address = *key as usize;
            if address == 0 || address as i64 != *key
                || !(address == layout.incoming
                    || layout.statics.contains(&address)
                    || known.contains(&address))
                || !seen.insert(address)
            {
                return None;
            }
            keys.push(address);
        }
        if kind == "handle" && handle != 0 && !seen.contains(&handle) {
            return None;
        }
        // The complete order has been validated. Under the instance lock
        // publish only caller-supplied, retained or static addresses.
        for (i, &address) in keys.iter().enumerate() {
            let next = keys.get(i + 1).copied().unwrap_or(0);
            unsafe {
                let field = (address as *mut u8).add(layout.offset).cast::<*const u8>();
                field.write(next as *const u8);
            }
        }
        VISITORS.with(|cell| {
            let mut map = cell.borrow_mut();
            map.retain(|_, (owner, cb)| {
                let address = *owner as usize;
                !matches!(cb, Registered::Expand(_) | Registered::Scoped(_) | Registered::Probe(_) | Registered::Remove(_) | Registered::OwnerInt(_) | Registered::OwnerReal(_) | Registered::OwnerStep(_) | Registered::OwnerFill(_)) || !known.contains(&address)
                    || (seen.contains(&address) && address != layout.incoming)
            });
            if seen.contains(&layout.incoming) {
                for &(token, method) in layout.methods {
                    map.insert(token, (layout.incoming as i64, method));
                }
            }
        });
        *known = seen;
        host.state = state.clone();
        Some((*code, Vec::new()))
    })
}
