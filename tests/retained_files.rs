#![cfg(any(target_os = "linux", target_os = "macos"))]
use kujo::interpreter::{Interpreter, Value};
use std::process::Command;

#[test]
fn independent_open_descriptions_honor_overlap_and_identity() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .current_dir(dir.path())
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/io/range.kujo"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"retained\n");
}

#[test]
fn invalid_ranges_and_closed_aliases_fail() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stream");
    std::fs::write(&path, b"music").unwrap();
    let mut host = Interpreter::new();
    let open = host.call_native_function_impl(
        "io_open_update",
        &[Value::Str(path.to_str().unwrap().to_owned().into())],
    );
    assert!(matches!(open, Value::FileHandle(_)));
    for (start, len) in [(-1, 1), (0, 0), (i64::MAX, 2)] {
        assert!(matches!(
            host.call_native_function_impl(
                "io_range_lock",
                &[
                    open.clone(),
                    Value::Int(start),
                    Value::Int(len),
                    Value::Str("exclusive".to_string().into())
                ]
            ),
            Value::Error(_)
        ));
    }
    assert!(matches!(
        host.call_native_function_impl("io_handle_close", &[open.clone()]),
        Value::Bool(true)
    ));
    assert!(matches!(host.call_native_function_impl("io_handle_sync", &[open]), Value::Error(_)));
    assert_eq!(Interpreter::native_function_capabilities("io_open_update").len(), 2);
}

#[test]
fn disabled_effects_reject_even_existing_handles() {
    use kujo::interpreter::RuntimeCapabilityPolicy;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("capture");
    std::fs::write(&path, b"raw").unwrap();
    let name = Value::Str(path.to_str().unwrap().to_owned().into());
    let mut host = Interpreter::new();
    let open = host.call_native_function_impl("io_open_update", std::slice::from_ref(&name));
    let mut policy = RuntimeCapabilityPolicy::restricted();
    policy.filesystem_read = true;
    host.set_capability_policy(policy);
    for (func, args) in [
        ("io_open_update", vec![name.clone()]),
        ("io_handle_sync", vec![open.clone()]),
        ("io_handle_copy_mode", vec![open.clone(), open.clone()]),
        ("io_handle_store_u16", vec![open.clone(), Value::Int(0), Value::Int(1)]),
        ("io_handle_store_u32", vec![open.clone(), Value::Int(0), Value::Int(1)]),
        ("io_handle_fence", vec![open.clone()]),
        ("io_handle_truncate", vec![open.clone(), Value::Int(0)]),
        ("io_handle_write_at", vec![open.clone(), Value::bytes(vec![9]), Value::Int(0)]),
        (
            "io_range_lock",
            vec![
                open.clone(),
                Value::Int(0),
                Value::Int(10),
                Value::Str("exclusive".to_string().into()),
            ],
        ),
    ] {
        assert!(
            matches!(host.call_native_function_impl(func,&args),Value::Error(msg) if msg.contains("filesystem-write")),
            "{func}"
        );
    }
    host.set_capability_policy(RuntimeCapabilityPolicy::restricted());
    assert!(
        matches!(host.call_native_function_impl("io_handle_read_at",&[open,Value::Int(0),Value::Int(1)]),Value::Error(msg) if msg.contains("filesystem-read"))
    );
    assert_eq!(std::fs::read(path).unwrap(), b"raw");
}

#[test]
fn meter_publishes_native_words_across_a_page_boundary() {
    use std::os::fd::AsRawFd;
    use std::sync::atomic::{AtomicU16, AtomicU32, Ordering};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("meter.raw");
    let mut expected = vec![0xaa; 65540];
    std::fs::write(&path, &expected).unwrap();
    let reader = std::fs::OpenOptions::new().read(true).write(true).open(&path).unwrap();
    // SAFETY: fixed-length private test file kept open until the child exits.
    // Use a writable mapping even for atomic reads as required by from_ptr.
    let map = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            expected.len(),
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED,
            reader.as_raw_fd(),
            0,
        )
    };
    assert_ne!(map, libc::MAP_FAILED);
    assert!(!map.is_null());
    let output = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .current_dir(dir.path())
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/io/publish.kujo"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    // SAFETY: both words are naturally aligned, disjoint and within the
    // mapping. The child has exited. No references survive munmap.
    unsafe {
        let start = map.cast::<u8>();
        assert_eq!(
            AtomicU32::from_ptr(start.add(65536).cast()).load(Ordering::Acquire),
            0xfedc_ba98_u32
        );
        assert_eq!(AtomicU16::from_ptr(start.add(65534).cast()).load(Ordering::Acquire), 49152);
        assert_eq!(libc::munmap(map, expected.len()), 0);
    }
    expected[65534..65536].copy_from_slice(&49152_u16.to_ne_bytes());
    expected[65536..].copy_from_slice(&0xfedc_ba98_u32.to_ne_bytes());
    assert_eq!(std::fs::read(path).unwrap(), expected);
}

#[test]
fn mapped_word_rejects_invalid_extents_values_and_access() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("meter.raw");
    std::fs::write(&path, [0xaa; 7]).unwrap();
    let mut host = Interpreter::new();
    let name = Value::Str(path.to_str().unwrap().to_owned().into());
    let reader = host.call_native_function_impl("io_open_read", std::slice::from_ref(&name));
    let editor = host.call_native_function_impl("io_open_update", &[name]);
    for (func, max) in [("io_handle_store_u16", 65535_i64), ("io_handle_store_u32", 4294967295)] {
        for (offset, n) in
            [(-4, 1), (1, 1), (6, 1), (8, 1), (i64::MAX - 1, 1), (0, -1), (0, max + 1)]
        {
            assert!(matches!(
                host.call_native_function_impl(
                    func,
                    &[editor.clone(), Value::Int(offset), Value::Int(n)]
                ),
                Value::Error(_)
            ));
        }
    }
    let closed = editor.clone();
    assert!(matches!(
        host.call_native_function_impl("io_handle_close", &[editor]),
        Value::Bool(true)
    ));
    for handle in [closed, reader, Value::Int(17)] {
        for func in ["io_handle_store_u16", "io_handle_store_u32"] {
            assert!(matches!(
                host.call_native_function_impl(
                    func,
                    &[handle.clone(), Value::Int(0), Value::Int(0)]
                ),
                Value::Error(_)
            ));
        }
        assert!(matches!(
            host.call_native_function_impl("io_handle_fence", &[handle]),
            Value::Error(_)
        ));
    }
    assert_eq!(std::fs::read(path).unwrap(), [0xaa; 7]);
}

#[test]
fn anonymous_audio_scratch_works_in_both_engines() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .current_dir(dir.path())
        .env("TMPDIR", dir.path())
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/io/temporary.kujo"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"mixed\n");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);

    let source = include_str!("fixtures/io/temporary.kujo");
    let mut parser = kujo::parser::Parser::new(kujo::lexer::tokenize(source).unwrap());
    let parsed = parser.parse_with_diagnostics();
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let mut interpreter = Interpreter::new();
    interpreter.eval_stmts(&parsed.stmts);
    assert!(interpreter.return_value.is_none(), "{:?}", interpreter.return_value);
    assert!(
        matches!(interpreter.env.get("clip").unwrap(), Value::Bytes(b) if b.as_slice() == [42, 0])
    );
}

#[test]
fn temporary_handles_require_both_capabilities_and_have_no_name() {
    use kujo::interpreter::RuntimeCapabilityPolicy;
    use std::os::unix::fs::MetadataExt;
    let mut host = Interpreter::new();
    let open = "io_open_temporary";
    for (read, write, denied) in
        [(true, false, "filesystem-write"), (false, true, "filesystem-read")]
    {
        let mut policy = RuntimeCapabilityPolicy::restricted();
        policy.filesystem_read = read;
        policy.filesystem_write = write;
        host.set_capability_policy(policy);
        assert!(
            matches!(host.call_native_function_impl(open, &[]), Value::Error(e) if e.contains(denied))
        );
    }
    let mut policy = RuntimeCapabilityPolicy::restricted();
    policy.filesystem_read = true;
    policy.filesystem_write = true;
    host.set_capability_policy(policy);
    assert!(matches!(host.call_native_function_impl(open, &[Value::Int(1)]), Value::Error(_)));
    let scratch = host.call_native_function_impl(open, &[]);
    let Value::FileHandle(handle) = &scratch else { panic!("{scratch:?}") };
    let metadata = handle.lock().unwrap().as_ref().unwrap().metadata().unwrap();
    assert!(metadata.is_file());
    assert_eq!(metadata.nlink(), 0);
    assert_eq!(metadata.len(), 0);
    assert!(matches!(
        host.call_native_function_impl("io_handle_close", &[scratch.clone()]),
        Value::Bool(true)
    ));
    assert!(handle.lock().unwrap().is_none());
}

#[test]
fn process_exit_without_drop_leaves_no_scratch_path() {
    const CHILD: &str = "KUJO_TEST_ANONYMOUS_EXIT_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let mut host = Interpreter::new();
        let file = host.call_native_function_impl("io_open_temporary", &[]);
        assert!(matches!(
            host.call_native_function_impl(
                "io_handle_write_at",
                &[file.clone(), Value::bytes(vec![0, 127, 255]), Value::Int(0)]
            ),
            Value::Bool(true)
        ));
        // Bypass destructors with the descriptor still open.
        std::process::exit(42);
    }
    let dir = tempfile::tempdir().unwrap();
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "process_exit_without_drop_leaves_no_scratch_path"])
        .env(CHILD, "1")
        .env("TMPDIR", dir.path())
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(child.status.code(), Some(42), "{child:?}");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn new_recording_works_in_vm_and_interpreter() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .current_dir(dir.path())
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/io/new_recording.kujo"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"recorded\n");
    let original = dir.path().join("take.raw");
    assert_eq!(std::fs::metadata(&original).unwrap().permissions().mode() & 0o777, 0o600);
    let copy = dir.path().join("copy.raw");
    let source = include_str!("fixtures/io/new_recording.kujo")
        .replace("\"take.raw\"", &serde_json::to_string(&copy).unwrap());
    let mut parser = kujo::parser::Parser::new(kujo::lexer::tokenize(&source).unwrap());
    let parsed = parser.parse_with_diagnostics();
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let mut interpreter = Interpreter::new();
    interpreter.eval_stmts(&parsed.stmts);
    assert!(interpreter.return_value.is_none(), "{:?}", interpreter.return_value);
    for path in [original, copy] {
        assert_eq!(std::fs::read(path).unwrap(), [3, 255, 0, 17]);
    }
}

#[test]
fn exclusive_creation_and_size_follow_the_original_descriptor() {
    use kujo::interpreter::RuntimeCapabilityPolicy;
    let dir = tempfile::tempdir().unwrap();
    let original = dir.path().join("sample");
    let moved = dir.path().join("moved");
    let name = [Value::Str(original.to_str().unwrap().to_owned().into())];
    let mut host = Interpreter::new();
    for (read, write, denied) in
        [(true, false, "filesystem-write"), (false, true, "filesystem-read")]
    {
        let mut policy = RuntimeCapabilityPolicy::restricted();
        policy.filesystem_read = read;
        policy.filesystem_write = write;
        host.set_capability_policy(policy);
        assert!(
            matches!(host.call_native_function_impl("io_open_new", &name), Value::Error(e) if e.contains(denied))
        );
        assert!(!original.exists());
    }
    let mut policy = RuntimeCapabilityPolicy::restricted();
    policy.filesystem_read = true;
    policy.filesystem_write = true;
    host.set_capability_policy(policy.clone());
    let file = [host.call_native_function_impl("io_open_new", &name)];
    assert!(matches!(file[0], Value::FileHandle(_)));
    std::fs::write(&original, b"sample").unwrap();
    assert!(matches!(host.call_native_function_impl("io_open_new", &name), Value::Error(_)));
    std::fs::rename(&original, &moved).unwrap();
    std::os::unix::fs::symlink("missing", &original).unwrap();
    assert!(matches!(host.call_native_function_impl("io_open_new", &name), Value::Error(_)));
    assert!(!dir.path().join("missing").exists());
    std::fs::remove_file(&original).unwrap();
    std::fs::write(&original, b"x").unwrap();
    assert!(matches!(host.call_native_function_impl("io_handle_size", &file), Value::Int(6)));
    assert_eq!(std::fs::read(moved).unwrap(), b"sample");
    policy.filesystem_read = false;
    host.set_capability_policy(policy.clone());
    assert!(
        matches!(host.call_native_function_impl("io_handle_size", &file), Value::Error(e) if e.contains("filesystem-read"))
    );
    policy.filesystem_read = true;
    policy.filesystem_write = false;
    host.set_capability_policy(policy);
    assert!(matches!(host.call_native_function_impl("io_handle_size", &file), Value::Int(6)));
    assert!(matches!(host.call_native_function_impl("io_handle_close", &file), Value::Bool(true)));
    assert!(matches!(host.call_native_function_impl("io_handle_size", &file), Value::Error(_)));
}

#[test]
fn structured_open_outcomes_survive_subsequent_io() {
    use kujo::interpreter::RuntimeCapabilityPolicy;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("take.raw");
    std::fs::write(&path, b"abc").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .current_dir(dir.path())
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/io/open_result.kujo"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"captured\n");
    assert_eq!(std::fs::read(&path).unwrap(), [91, 0, 255]);
    std::fs::write(&path, b"abc").unwrap();
    let source = include_str!("fixtures/io/open_result.kujo")
        .replace("\"take.raw\"", &serde_json::to_string(&path).unwrap());
    let mut parser = kujo::parser::Parser::new(kujo::lexer::tokenize(&source).unwrap());
    let parsed = parser.parse_with_diagnostics();
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let mut host = Interpreter::new();
    host.eval_stmts(&parsed.stmts);
    assert!(host.return_value.is_none(), "{:?}", host.return_value);
    assert_eq!(std::fs::read(&path).unwrap(), [91, 0, 255]);
    let link = dir.path().join("alias");
    std::os::unix::fs::symlink(&path, &link).unwrap();
    let arg = Value::Str(link.to_str().unwrap().to_owned().into());
    for op in ["io_try_open_read", "io_try_open_update"] {
        let Value::Dict(map) = host.call_native_function_impl(op, std::slice::from_ref(&arg))
        else {
            panic!("expected no-follow status");
        };
        assert!(matches!(map.get("handle"), Some(Value::Null)));
        assert!(matches!(map.get("os_error"), Some(Value::Int(n)) if *n == i64::from(libc::ELOOP)));
        assert!(matches!(host.call_native_function_impl(op, &[]), Value::Error(_)));
    }
    for (read, write) in [(false, false), (true, false), (false, true)] {
        let mut policy = RuntimeCapabilityPolicy::restricted();
        policy.filesystem_read = read;
        policy.filesystem_write = write;
        host.set_capability_policy(policy);
        let result =
            host.call_native_function_impl("io_try_open_update", std::slice::from_ref(&arg));
        assert!(matches!(result, Value::Error(_)));
        if !read {
            let result =
                host.call_native_function_impl("io_try_open_read", std::slice::from_ref(&arg));
            assert!(matches!(result, Value::Error(_)));
        }
    }
}

#[test]
fn grouped_shared_locks_keep_independent_viewers_visible() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .current_dir(dir.path())
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/io/group_range.kujo"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"coordinated readers\n");

    let source = include_str!("fixtures/io/group_range.kujo").replace(
        "\"timeline.raw\"",
        &serde_json::to_string(&dir.path().join("second.raw")).unwrap(),
    );
    let mut parser = kujo::parser::Parser::new(kujo::lexer::tokenize(&source).unwrap());
    let parsed = parser.parse_with_diagnostics();
    assert!(parsed.diagnostics.is_empty());
    let mut interpreter = Interpreter::new();
    interpreter.eval_stmts(&parsed.stmts);
    assert!(interpreter.return_value.is_none(), "{:?}", interpreter.return_value);
    assert!(dir.path().join("second.raw").exists());
}

#[test]
fn copy_palette_permissions_by_descriptor() {
    use std::os::unix::fs::PermissionsExt;
    let program = include_str!("fixtures/io/copy_palette_mode.kujo");
    for vm in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let seed = dir.path().join("palette.seed");
        std::fs::write(&seed, []).unwrap();
        std::fs::set_permissions(&seed, std::fs::Permissions::from_mode(0o4755)).unwrap();
        if vm {
            let output = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
                .current_dir(dir.path())
                .arg(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/io/copy_palette_mode.kujo"
                ))
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            assert_eq!(output.stdout, b"palette permissions passed\n");
        } else {
            let mut source = program.to_string();
            for name in ["palette.seed", "palette.raw", "old.seed", "old.raw"] {
                source = source.replace(
                    &format!("{name:?}"),
                    &serde_json::to_string(&dir.path().join(name)).unwrap(),
                );
            }
            let mut parser = kujo::parser::Parser::new(kujo::lexer::tokenize(&source).unwrap());
            let parsed = parser.parse_with_diagnostics();
            assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
            let mut host = Interpreter::new();
            host.eval_stmts(&parsed.stmts);
            assert!(host.return_value.is_none(), "{:?}", host.return_value);
        }
        let file = dir.path().join("old.raw");
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o7777, 0o777);
        assert_eq!(std::fs::read(file).unwrap(), [0, 127, 255]);
    }
    assert_eq!(Interpreter::native_function_capabilities("io_handle_copy_mode").len(), 2);
}

#[test]
fn recording_access_and_handle_errors() {
    use kujo::interpreter::RuntimeCapabilityPolicy;
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .current_dir(dir.path())
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/io/recording_access.kujo"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"recording access passed\n");

    let folder = dir.path().join("studio");
    std::fs::create_dir(&folder).unwrap();
    let source = include_str!("fixtures/io/recording_access.kujo")
        .replace("\".\"", &serde_json::to_string(&folder).unwrap());
    let mut parser = kujo::parser::Parser::new(kujo::lexer::tokenize(&source).unwrap());
    let parsed = parser.parse_with_diagnostics();
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let mut host = Interpreter::new();
    host.eval_stmts(&parsed.stmts);
    assert!(host.return_value.is_none(), "{:?}", host.return_value);

    let path = Value::Str(folder.join("recording.raw").to_str().unwrap().to_owned().into());
    let handle = host.call_native_function_impl("io_open_read", std::slice::from_ref(&path));
    assert!(matches!(handle, Value::FileHandle(_)));
    for mask in [-1, 8] {
        let result =
            host.call_native_function_impl("io_path_access", &[path.clone(), Value::Int(mask)]);
        assert!(matches!(result, Value::Error(_)));
    }
    let nul = Value::Str("recording.raw\0extra".to_owned().into());
    let result = host.call_native_function_impl("io_path_access", &[nul, Value::Int(0)]);
    assert!(matches!(result, Value::Error(_)));
    let mut policy = RuntimeCapabilityPolicy::restricted();
    policy.filesystem_write = true;
    host.set_capability_policy(policy);
    for (name, args) in
        [("io_path_access", vec![path, Value::Int(0)]), ("io_handle_last_error", vec![handle])]
    {
        let result = host.call_native_function_impl(name, &args);
        assert!(matches!(result, Value::Error(e) if e.contains("filesystem-read")));
    }
}
