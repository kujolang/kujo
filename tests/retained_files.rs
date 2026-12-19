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
