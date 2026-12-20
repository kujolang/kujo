// Resolve opaque handles in the exporting program. No VM borrow or
// registry mutex survives a wait. Recheck ownership after acquisition.
fn guard_names(selector: &str, handles: &[i64]) -> Option<Vec<i64>> {
    INSTANCE.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            *slot = Instance::new();
        }
        let host = slot.as_mut()?;
        let function = host.globals.lock().ok()?.get(selector)?;
        let args = vec![
            host.state.clone(),
            Value::Array(handles.iter().copied().map(Value::Int).collect::<Vec<_>>().into()),
        ];
        let Value::Array(keys) =
            host.vm.call_bytecode_function_from_interpreter(function, args).ok()?
        else {
            return None;
        };
        let mut names = Vec::new();
        for value in keys.iter() {
            let Value::Int(key) = value else { return None };
            if *key <= 0 {
                return None;
            }
            names.push(*key);
        }
        names.sort_unstable();
        names.dedup();
        Some(names)
    })
}

struct CallGuards(Vec<i64>, std::sync::atomic::AtomicBool);

impl CallGuards {
    fn acquire(selector: &str, handles: &[i64]) -> Option<Self> {
        let names = guard_names(selector, handles)?;
        let mut held = Self(Vec::new(), std::sync::atomic::AtomicBool::new(false));
        for &name in &names {
            let id = lock_operation("open", name, true)?;
            if id == 0 || lock_operation("enter", id, false)? != 1 {
                return None;
            }
            held.0.push(id);
        }
        if !names.is_empty() && guard_names(selector, handles)? != names {
            return None;
        }
        Some(held)
    }
}

impl Drop for CallGuards {
    fn drop(&mut self) {
        for &id in self.0.iter().rev() {
            if self.1.load(std::sync::atomic::Ordering::Relaxed) {
                let _ = lock_operation("retire", id, false);
            }
            let _ = lock_operation("leave", id, false);
        }
    }
}
