//! Retained regular files. Clones share close state and open-description locks.
use crate::interpreter::Value;

pub fn handle(name: &str, args: &[Value]) -> Option<Value> {
    match name {
        "io_open_new"
        | "io_open_read"
        | "io_try_open_read"
        | "io_try_open_update"
        | "io_open_temporary"
        | "io_open_update"
        | "io_handle_read_at"
        | "io_handle_write_at"
        | "io_handle_truncate"
        | "io_handle_sync"
        | "io_handle_sync_mode"
        | "io_path_access"
        | "io_handle_last_error"
        | "io_handle_size"
        | "io_handle_copy_mode"
        | "io_handle_matches"
        | "io_range_lock"
        | "io_handle_store_u16"
        | "io_handle_store_u32"
        | "io_handle_fence"
        | "io_handle_close" => {}
        _ => return None,
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    if matches!(name, "io_try_open_read" | "io_try_open_update") {
        use crate::interpreter::DictMap;
        if !matches!(args, [Value::Str(_)]) {
            return Some(Value::Error(format!("{name} requires a string path")));
        }
        let op = if name == "io_try_open_read" { "io_open_read" } else { "io_open_update" };
        let mut result = DictMap::default();
        let (file, code) = match unix::dispatch(op, args) {
            Ok(handle) => (handle, Value::Null),
            Err(err) => {
                (Value::Null, err.raw_os_error().map_or(Value::Null, |n| Value::Int(i64::from(n))))
            }
        };
        result.insert("handle".into(), file);
        result.insert("os_error".into(), code);
        return Some(Value::Dict(result.into()));
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    return Some(
        unix::dispatch(name, args).unwrap_or_else(|e| Value::Error(format!("{name}: {e}"))),
    );
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = args;
        Some(Value::Error(format!("{name}: retained file handles unavailable on this platform")))
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod unix {
    use super::Value;
    use crate::interpreter::value::RetainedFile;
    use std::collections::HashMap;
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, ErrorKind};
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{FileExt, MetadataExt, OpenOptionsExt, PermissionsExt};
    use std::sync::{Arc, Mutex};
    use std::sync::{LazyLock, Weak};

    const MAX_TRANSFER: i64 = 8 * 1024 * 1024;

    // Weak entries never keep a lock alive. Exact ranges form independent
    // groups, even when they overlap. Serialize lookup and acquisition to
    // prevent two concurrent first members from taking independent locks.
    type GroupKey = (u64, u64, i64, i64);

    fn group_lock(
        owner: &mut RetainedFile,
        start: i64,
        count: i64,
        mode: &str,
    ) -> io::Result<Value> {
        static GROUPS: LazyLock<Mutex<HashMap<GroupKey, Weak<File>>>> =
            LazyLock::new(|| Mutex::new(HashMap::new()));
        if start < 0 || count <= 0 || start.checked_add(count - 1).is_none() {
            return Err(io::Error::other("invalid byte range"));
        }
        let range = (start, count);
        if mode == "group_release" {
            return Ok(Value::Bool(owner.groups.remove(&range).is_some()));
        }
        let meta = owner.metadata()?;
        let key = (meta.dev(), meta.ino(), start, count);
        let mut groups = GROUPS.lock().map_err(|_| io::Error::other("poisoned lock groups"))?;
        let existing = groups.get(&key).and_then(Weak::upgrade);
        if mode == "group_conflict" {
            return try_lock(existing.as_deref().unwrap_or(&owner.file), start, count, mode);
        }
        let lease = if let Some(lease) = existing {
            lease
        } else {
            let path =
                owner.path.as_ref().ok_or_else(|| io::Error::other("expected named file"))?;
            let named = fs::symlink_metadata(path)?;
            if !named.is_file() || named.dev() != meta.dev() || named.ino() != meta.ino() {
                return Err(io::Error::other("retained file replaced"));
            }
            let file = OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
                .open(path)?;
            let actual = file.metadata()?;
            if actual.dev() != meta.dev() || actual.ino() != meta.ino() {
                return Err(io::Error::other("retained file replaced"));
            }
            if !matches!(try_lock(&file, start, count, "shared")?, Value::Bool(true)) {
                return Ok(Value::Bool(false));
            }
            let lease = Arc::new(file);
            groups.retain(|_, handle| handle.strong_count() != 0);
            groups.insert(key, Arc::downgrade(&lease));
            lease
        };
        owner.groups.insert(range, lease);
        Ok(Value::Bool(true))
    }

    fn try_lock(file: &File, start: i64, count: i64, mode: &str) -> io::Result<Value> {
        if start < 0 || count <= 0 || start.checked_add(count - 1).is_none() {
            return Err(io::Error::other("invalid byte range"));
        }
        let kind = match mode {
            "shared" => libc::F_RDLCK,
            "exclusive" | "group_conflict" => libc::F_WRLCK,
            "unlock" => libc::F_UNLCK,
            _ => return Err(io::Error::other("expected shared, exclusive or unlock")),
        };
        // SAFETY: flock is an integer-only C struct. Zero all fields including
        // l_pid (required for OFD locks), then set the requested byte range.
        let mut lock: libc::flock = unsafe { std::mem::zeroed() };
        lock.l_type = kind as _;
        lock.l_whence = libc::SEEK_SET as _;
        lock.l_start = start.try_into().map_err(|_| io::Error::other("offset out of range"))?;
        lock.l_len = count.try_into().map_err(|_| io::Error::other("length out of range"))?;
        loop {
            // SAFETY: the retained descriptor and initialized flock remain
            // valid throughout this synchronous, nonblocking system call.
            let probe = mode == "group_conflict";
            let cmd = if probe { libc::F_OFD_GETLK } else { libc::F_OFD_SETLK };
            if unsafe { libc::fcntl(file.as_raw_fd(), cmd, &mut lock) } == 0 {
                if probe {
                    return Ok(Value::Bool(i32::from(lock.l_type) != libc::F_UNLCK as i32));
                }
                return Ok(Value::Bool(true));
            }
            let err = io::Error::last_os_error();
            if err.kind() == ErrorKind::Interrupted {
                continue;
            }
            if !probe
                && mode != "unlock"
                && matches!(err.raw_os_error(), Some(libc::EAGAIN | libc::EACCES))
            {
                return Ok(Value::Bool(false));
            }
            return Err(err);
        }
    }

    fn require_update(file: &File) -> io::Result<()> {
        // SAFETY: The handle mutex keeps the descriptor open. F_GETFL takes no argument.
        let flags = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETFL) };
        if flags < 0 {
            return Err(io::Error::last_os_error());
        }
        if flags & libc::O_ACCMODE != libc::O_RDWR {
            return Err(io::Error::other("expected an update handle"));
        }
        Ok(())
    }

    #[cfg(all(target_has_atomic = "16", target_has_atomic = "32"))]
    fn store_word(file: &File, offset: i64, value: i64, width: i64) -> io::Result<Value> {
        use std::sync::atomic::{AtomicU16, AtomicU32, Ordering};

        // Exclude differently sized stores through independently opened handles
        // in this runtime. Other participants must agree on the word layout.
        static STORES: Mutex<()> = Mutex::new(());
        let invalid = || io::Error::other("invalid mapped word, alignment or file extent");
        let end = offset.checked_add(width).ok_or_else(invalid)?;
        if offset < 0
            || offset % width != 0
            || value < 0
            || value > if width == 2 { u16::MAX as i64 } else { u32::MAX as i64 }
        {
            return Err(invalid());
        }
        require_update(file)?;
        let _guard = STORES.lock().map_err(|_| io::Error::other("poisoned mapped store"))?;
        if end as u64 > file.metadata()?.len() {
            return Err(invalid());
        }
        // SAFETY: sysconf only reads the system page size.
        let page = i64::from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) });
        if page <= 0 || page % width != 0 {
            return Err(invalid());
        }
        let delta = offset % page;
        let base: libc::off_t = (offset - delta).try_into().map_err(|_| invalid())?;
        let len = usize::try_from(delta + width).map_err(|_| invalid())?;
        // SAFETY: page-aligned file offset on a retained regular update file.
        // No fixed address, no mapping escapes. Callers must prevent external
        // truncation and backing-store faults for the duration of this operation.
        let map = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                base,
            )
        };
        if map == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let word = map.cast::<u8>().wrapping_add(delta as usize);
        let aligned = if width == 2 {
            word.cast::<AtomicU16>().is_aligned()
        } else {
            word.cast::<AtomicU32>().is_aligned()
        };
        if !map.is_null() && aligned {
            // SAFETY: This release store covers exactly the final aligned word
            // in the writable mapping. The atomic borrow ends before munmap.
            // No Rust slice or non-atomic reference aliases the mapped bytes.
            unsafe {
                if width == 2 {
                    AtomicU16::from_ptr(word.cast()).store(value as u16, Ordering::Release);
                } else {
                    AtomicU32::from_ptr(word.cast()).store(value as u32, Ordering::Release);
                }
            }
        }
        // SAFETY: Same pointer and length returned by the successful mmap.
        if unsafe { libc::munmap(map, len) } != 0 {
            return Err(io::Error::last_os_error());
        }
        if map.is_null() || !aligned {
            return Err(invalid());
        }
        Ok(Value::Bool(true))
    }

    // Update under the same close guard as the operation. Aliases see the
    // last propagated OS failure, even after successful calls or input errors.
    fn track<T>(
        file: &mut RetainedFile,
        operation: impl FnOnce(&mut RetainedFile) -> io::Result<T>,
    ) -> io::Result<T> {
        operation(file).inspect_err(|err| {
            if let Some(code) = err.raw_os_error() {
                file.last_error = code;
            }
        })
    }

    pub(super) fn dispatch(name: &str, args: &[Value]) -> io::Result<Value> {
        let invalid = || io::Error::other("invalid arguments or transfer range");
        if name == "io_path_access" {
            let [Value::Str(path), Value::Int(mask)] = args else { return Err(invalid()) };
            if !(0..=7).contains(mask) || path.as_bytes().contains(&0) {
                return Err(io::Error::other("expected a NUL-free path and access mask 0..7"));
            }
            let access = rustix::fs::Access::from_bits(*mask as _).ok_or_else(invalid)?;
            return Ok(Value::Bool(rustix::fs::access(path.as_str(), access).is_ok()));
        }
        if name == "io_open_temporary" {
            if !args.is_empty() {
                return Err(invalid());
            }
            let file = tempfile::tempfile()?;
            // The create-and-unlink fallback can ignore unlink failures. Never
            // expose a linked file to callers expecting private scratch space.
            let meta = file.metadata()?;
            if !meta.is_file() || meta.nlink() != 0 {
                return Err(io::Error::other("temporary file is not anonymous"));
            }
            return Ok(Value::FileHandle(Arc::new(Mutex::new(Some(RetainedFile {
                file,
                path: None,
                last_error: 0,
                groups: HashMap::new(),
            })))));
        }
        if matches!(name, "io_open_new" | "io_open_read" | "io_open_update") {
            let [Value::Str(path)] = args else { return Err(invalid()) };
            let mut options = OpenOptions::new();
            options
                .read(true)
                .write(name != "io_open_read")
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC);
            if name == "io_open_new" {
                // Keep the descriptor returned by the exclusive create. Reopening
                // by name could select a replacement after a concurrent rename.
                options.create_new(true).mode(0o600);
            }
            let file = options.open(path.as_str())?;
            if !file.metadata()?.is_file() {
                return Err(io::Error::other("expected regular file"));
            }
            return Ok(Value::FileHandle(Arc::new(Mutex::new(Some(RetainedFile {
                file,
                path: Some(path.as_str().into()),
                last_error: 0,
                groups: HashMap::new(),
            })))));
        }
        if name == "io_handle_copy_mode" {
            let [Value::FileHandle(target), Value::FileHandle(source)] = args else {
                return Err(invalid());
            };
            // Snapshot before taking the target lock. Aliases and opposite-direction
            // copies must never require two close guards at the same time.
            let mode = {
                let mut guard =
                    source.lock().map_err(|_| io::Error::other("poisoned file handle"))?;
                let src = guard.as_mut().ok_or_else(|| io::Error::other("closed file handle"))?;
                track(src, |file| file.metadata())?.mode() & 0o777
            };
            let mut guard = target.lock().map_err(|_| io::Error::other("poisoned file handle"))?;
            let dst = guard.as_mut().ok_or_else(|| io::Error::other("closed file handle"))?;
            return track(dst, |dst| {
                require_update(dst)?;
                dst.set_permissions(fs::Permissions::from_mode(mode))?;
                if dst.metadata()?.mode() & 0o7777 != mode {
                    return Err(io::Error::other("mode verification failed"));
                }
                Ok(Value::Bool(true))
            });
        }
        let [Value::FileHandle(handle), rest @ ..] = args else { return Err(invalid()) };
        let mut guard = handle.lock().map_err(|_| io::Error::other("poisoned file handle"))?;
        if name == "io_handle_close" && rest.is_empty() {
            return Ok(Value::Bool(guard.take().is_some()));
        }
        let file = guard.as_mut().ok_or_else(|| io::Error::other("closed file handle"))?;
        track(file, |file| match (name, rest) {
            ("io_handle_last_error", []) => Ok(Value::Int(i64::from(file.last_error))),
            ("io_handle_fence", []) => {
                require_update(file)?;
                std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
                Ok(Value::Bool(true))
            }
            (
                "io_handle_store_u16" | "io_handle_store_u32",
                [Value::Int(offset), Value::Int(value)],
            ) => {
                #[cfg(all(target_has_atomic = "16", target_has_atomic = "32"))]
                {
                    let width = if name == "io_handle_store_u16" { 2 } else { 4 };
                    store_word(file, *offset, *value, width)
                }
                #[cfg(not(all(target_has_atomic = "16", target_has_atomic = "32")))]
                {
                    let _ = (offset, value);
                    Err(io::Error::other("mapped atomic words unavailable on this platform"))
                }
            }
            ("io_range_lock", [Value::Int(start), Value::Int(count), Value::Str(mode)]) => {
                if matches!(mode.as_str(), "group_shared" | "group_release" | "group_conflict") {
                    group_lock(file, *start, *count, mode)
                } else {
                    try_lock(file, *start, *count, mode)
                }
            }
            ("io_handle_truncate", [Value::Int(size)]) if *size >= 0 => {
                file.set_len(*size as u64)?;
                Ok(Value::Bool(true))
            }
            ("io_handle_sync_mode", [Value::Str(mode)]) => {
                let fd = file.as_raw_fd();
                match mode.as_str() {
                    "normal" => {}
                    "full" => {
                        // SAFETY: the file lock keeps fd alive through the call.
                        // Some filesystems do not implement the stronger request.
                        #[cfg(target_os = "macos")]
                        if unsafe { libc::fcntl(fd, libc::F_FULLFSYNC, 0) } == 0 {
                            return Ok(Value::Bool(true));
                        }
                    }
                    _ => return Err(io::Error::other("expected normal or full sync mode")),
                }
                // SAFETY: dispatch still holds the descriptor's close guard.
                if unsafe { libc::fsync(fd) } != 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(Value::Bool(true))
            }
            ("io_handle_sync", []) => {
                file.sync_all()?;
                Ok(Value::Bool(true))
            }
            ("io_handle_size", []) => {
                let size = i64::try_from(file.metadata()?.len())
                    .map_err(|_| io::Error::other("file length out of range"))?;
                Ok(Value::Int(size))
            }
            ("io_handle_matches", [Value::Str(path)]) => {
                let actual = file.metadata()?;
                let target = match fs::symlink_metadata(path.as_str()) {
                    Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Value::Bool(false)),
                    result => result?,
                };
                Ok(Value::Bool(
                    target.is_file()
                        && actual.dev() == target.dev()
                        && actual.ino() == target.ino(),
                ))
            }
            ("io_handle_write_at", [Value::Bytes(data), Value::Int(offset)])
                if *offset >= 0
                    && data.len() <= MAX_TRANSFER as usize
                    && offset.checked_add(data.len() as i64).is_some() =>
            {
                file.write_all_at(data, *offset as u64)?;
                Ok(Value::Bool(true))
            }
            ("io_handle_read_at", [Value::Int(offset), Value::Int(count)])
                if *offset >= 0
                    && (0..=MAX_TRANSFER).contains(count)
                    && offset.checked_add(*count).is_some() =>
            {
                let mut buf = vec![0; *count as usize];
                let mut done = 0;
                while done < buf.len() {
                    match file.read_at(&mut buf[done..], *offset as u64 + done as u64) {
                        Ok(0) => break,
                        Ok(n) => done += n,
                        Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                        Err(e) => return Err(e),
                    }
                }
                buf.truncate(done);
                Ok(Value::bytes(buf))
            }
            _ => Err(invalid()),
        })
    }
}
