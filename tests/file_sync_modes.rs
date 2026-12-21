#![cfg(any(target_os = "linux", target_os = "macos"))]

use kujo::interpreter::{Interpreter, RuntimeCapabilityPolicy, Value};
use std::process::Command;

const SYNC: &str = "io_handle_sync_mode";

#[test]
fn audio_frame_syncs_in_vm_and_interpreter() {
    // Both modes operate on the same retained file, including through an alias.
    // Reopening checks the bytes, not storage behavior after a power failure.
    let program = r#"
let track := io_open_new("frame.raw")
let alias := track
assert_equal(io_handle_write_at(track, bytes([0, 255, 128]), 1), true)
assert_equal(io_handle_sync_mode(alias, "normal"), true)
assert_equal(io_handle_write_at(alias, bytes([3]), 0), true)
assert_equal(io_handle_sync_mode(track, "full"), true)
assert_equal(io_handle_size(track), 4)
assert_equal(io_handle_close(alias), true)
print("saved")
"#;
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("record.kujo");
    std::fs::write(&script, program).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .current_dir(dir.path())
        .arg(script)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"saved\n");

    let copy = dir.path().join("copy.raw");
    let source = program.replace("\"frame.raw\"", &serde_json::to_string(&copy).unwrap());
    let mut parser = kujo::parser::Parser::new(kujo::lexer::tokenize(&source).unwrap());
    let parsed = parser.parse_with_diagnostics();
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let mut host = Interpreter::new();
    host.eval_stmts(&parsed.stmts);
    assert!(host.return_value.is_none(), "{:?}", host.return_value);
    for path in [dir.path().join("frame.raw"), copy] {
        assert_eq!(std::fs::read(path).unwrap(), [3, 0, 255, 128]);
    }
}

fn text(s: &str) -> Value {
    Value::Str(s.to_owned().into())
}

#[test]
fn rejects_bad_modes_bad_arguments_and_closed_handles() {
    let mut host = Interpreter::new();
    let file = host.call_native_function_impl("io_open_temporary", &[]);
    assert!(matches!(file, Value::FileHandle(_)));
    for args in [
        vec![],
        vec![file.clone()],
        vec![file.clone(), text("normal"), text("full")],
        vec![text("path"), text("normal")],
        vec![file.clone(), Value::Int(2)],
        vec![file.clone(), text("")],
        vec![file.clone(), text("fast")],
    ] {
        assert!(matches!(host.call_native_function_impl(SYNC, &args), Value::Error(_)));
    }
    assert!(matches!(
        host.call_native_function_impl("io_handle_sync", std::slice::from_ref(&file)),
        Value::Bool(true)
    ));
    assert!(matches!(
        host.call_native_function_impl("io_handle_close", std::slice::from_ref(&file)),
        Value::Bool(true)
    ));
    for mode in ["normal", "full"] {
        assert!(matches!(
            host.call_native_function_impl(SYNC, &[file.clone(), text(mode)]),
            Value::Error(msg) if msg.contains("closed file handle")
        ));
    }
}

#[test]
fn changing_policy_rechecks_write_permission_on_retained_handles() {
    assert_eq!(Interpreter::native_function_capability(SYNC).unwrap().as_str(), "filesystem-write");
    assert_eq!(Interpreter::native_function_capabilities(SYNC).len(), 1);
    let mut host = Interpreter::new();
    let file = host.call_native_function_impl("io_open_temporary", &[]);
    assert!(matches!(file, Value::FileHandle(_)));
    for mode in ["normal", "full"] {
        let args = [file.clone(), text(mode)];
        let mut read_only = RuntimeCapabilityPolicy::restricted();
        read_only.filesystem_read = true;
        host.set_capability_policy(read_only);
        assert!(matches!(
            host.call_native_function_impl(SYNC, &args),
            Value::Error(msg) if msg.contains("filesystem-write")
        ));
        let mut write_only = RuntimeCapabilityPolicy::restricted();
        write_only.filesystem_write = true;
        host.set_capability_policy(write_only);
        assert!(matches!(host.call_native_function_impl(SYNC, &args), Value::Bool(true)));
    }
}
