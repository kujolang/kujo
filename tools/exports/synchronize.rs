// Generated only when a shared library declares a synchronization entry.
// No borrowed VM values, foreign pointers or registry guards cross a wait.
struct ExportLock {
    name: i64,
    recursive: bool,
    owner: Option<std::thread::ThreadId>,
    depth: usize,
    waiting: i64,
    retired: bool,
}

struct ExportLocks {
    next: i64,
    entries: std::collections::BTreeMap<i64, ExportLock>,
}

static EXPORT_LOCKS: Mutex<ExportLocks> = Mutex::new(ExportLocks {
    // Reserve low tokens for callers' null-like and special values.
    next: 65536,
    entries: std::collections::BTreeMap::new(),
});
static LOCK_CHANGED: std::sync::Condvar = std::sync::Condvar::new();

fn lock_operation(op: &str, key: i64, recursive: bool) -> Option<i64> {
    let me = std::thread::current().id();
    let mut locks = EXPORT_LOCKS.lock().ok()?;
    if op == "new" || op == "open" {
        if op == "new" && key != 0 || op == "open" && key <= 0 {
            return Some(0);
        }
        if key > 0 {
            if let Some((&handle, lock)) = locks.entries.iter().find(|(_, lock)| lock.name == key) {
                return Some(if lock.recursive == recursive { handle } else { 0 });
            }
        }
        // Never recycle tokens. Stale handles cannot refer to a new lock.
        let id = locks.next;
        if usize::try_from(id).is_err() || id == i64::MAX {
            return Some(0);
        }
        locks.next += 1;
        locks
            .entries
            .insert(id, ExportLock { name: key, recursive, owner: None, depth: 0, waiting: 0, retired: false });
        return Some(id);
    }
    if recursive {
        return None;
    }
    loop {
        let Some(lock) = locks.entries.get_mut(&key) else { return Some(0) };
        match op {
            "retire" if lock.owner == Some(me) => {
                lock.retired = true;
                return Some(1);
            }
            "held" => return Some(i64::from(lock.owner == Some(me))),
            "waiting" => return Some(lock.waiting),
            "free" => {
                if lock.owner.is_some() || lock.waiting != 0 {
                    return Some(0);
                }
                locks.entries.remove(&key);
                return Some(1);
            }
            "leave" => {
                if lock.owner != Some(me) {
                    return Some(0);
                }
                lock.depth -= 1;
                if lock.depth == 0 && lock.retired && lock.waiting == 0 {
                    locks.entries.remove(&key);
                    return Some(1);
                }
                if lock.depth == 0 {
                    lock.owner = None;
                    if lock.waiting != 0 {
                        LOCK_CHANGED.notify_all();
                    }
                }
                return Some(1);
            }
            "try" | "enter" => {
                if lock.retired {
                    if lock.owner.is_none() && lock.waiting == 0 { locks.entries.remove(&key); }
                    return Some(0);
                }
                if lock.owner.is_none() || lock.owner == Some(me) {
                    if lock.depth != 0 && !lock.recursive || lock.depth == usize::MAX {
                        return Some(0);
                    }
                    lock.owner = Some(me);
                    lock.depth += 1;
                    return Some(1);
                }
                if op == "try" {
                    return Some(0);
                }
                lock.waiting = lock.waiting.checked_add(1)?;
                // The count pins this entry until the waiter reacquires the
                // registry. Always recheck ownership after a wakeup.
                locks = LOCK_CHANGED.wait(locks).ok()?;
                locks.entries.get_mut(&key)?.waiting -= 1;
            }
            _ => return None,
        }
    }
}

fn invoke_synchronized(
    name: &str,
    args: Vec<Value>,
    outputs: usize,
    kind: &str,
    _: Option<()>,
) -> Option<(i64, Vec<i64>)> {
    let mut event = None;
    let done = invoke_once(name, args, outputs, kind, Some(&mut event))?;
    // invoke_once has released INSTANCE. A different thread must be able
    // to call back into Kujo to release a lock while this call waits.
    let Some((op, key, recursive)) = event else { return Some(done) };
    let (Value::Str(op), Value::Int(key), Value::Bool(recursive)) = (op, key, recursive) else {
        return None;
    };
    let answer = lock_operation(&op, key, recursive)?;
    invoke_once(&format!("{name}_resume"), vec![Value::Int(answer)], outputs, kind, None)
}
