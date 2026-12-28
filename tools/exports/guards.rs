// Resolve opaque handles in the exporting program. No VM borrow or
// registry mutex survives a wait. Recheck ownership after acquisition.
fn guard_names(selector: &str, live: &[usize], handles: &[i64]) -> Option<Vec<i64>> {
    INSTANCE.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            *slot = Instance::new();
        }
        let host = slot.as_mut()?;
        if !live.is_empty() {
            let mut value = &host.state;
            for &index in live {
                let Value::Array(entries) = value else { break };
                let Some(child) = entries.get(index) else { return Some(Vec::new()) };
                value = child;
            }
            if matches!(value, Value::Array(entries) if entries.is_empty()) {
                return Some(Vec::new());
            }
        }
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

struct CallGuards(Vec<(i64, i64)>, std::sync::atomic::AtomicBool);

impl CallGuards {
    fn acquire(selector: &str, live: &[usize], handles: &[i64]) -> Option<Self> {
        let names = guard_names(selector, live, handles)?;
        let mut held = Self(Vec::new(), std::sync::atomic::AtomicBool::new(false));
        for &name in &names {
            let id = lock_operation("open", name, true)?;
            if id == 0 || lock_operation("enter", id, false)? != 1 {
                return None;
            }
            held.0.push((name, id));
        }
        if !names.is_empty() && guard_names(selector, live, handles)? != names {
            return None;
        }
        Some(held)
    }
}

impl Drop for CallGuards {
    fn drop(&mut self) {
        for &(_, id) in self.0.iter().rev() {
            if self.1.load(std::sync::atomic::Ordering::Relaxed) {
                let _ = lock_operation("retire", id, false);
            }
            let _ = lock_operation("leave", id, false);
        }
    }
}

// A successful close can leave borrowed objects live. A final release
// can report an earlier error. Decide from post-call ownership, under
// the original locks, and never retire a key outside this guard set.
impl CallGuards {
    fn retire_if(&self, selector: &str) {
        if self.0.is_empty() { return; }
        let keys: Vec<_> = self.0.iter().map(|&(name, _)| name).collect();
        let Some(retired) = guard_names(selector, &[], &keys) else { return };
        if retired.iter().any(|name| keys.binary_search(name).is_err()) {
            return;
        }
        for &(name, id) in &self.0 {
            if retired.binary_search(&name).is_ok() {
                let _ = lock_operation("retire", id, false);
            }
        }
    }
}
