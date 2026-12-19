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
