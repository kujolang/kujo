use kujo::interpreter::{Interpreter, Value};
use std::process::Command;
#[test]
fn syncs_a_frame_without_truncating_neighbors() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .current_dir(dir.path())
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/io/synced.kujo"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"synced\n");
    assert_eq!(std::fs::read(dir.path().join("frames.raw")).unwrap(), [0, 1, 128, 255, 4]);
}
#[test]
fn requires_write_and_rejects_negative_offsets() {
    let name = "io_write_at_synced";
    assert_eq!(Interpreter::native_function_capability(name).unwrap().as_str(), "filesystem-write");
    let mut interp = Interpreter::new();
    let result = interp.call_native_function_impl(
        name,
        &[Value::Str("missing".to_owned().into()), Value::bytes(vec![1]), Value::Int(-1)],
    );
    assert!(matches!(result,Value::Error(s) if s.contains("non-negative")));
}
