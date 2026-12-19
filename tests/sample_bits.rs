use kujo::interpreter::{Interpreter, Value};
use std::process::Command;

#[test]
fn vm_preserves_binary64_samples() {
    let result = Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .arg("tests/fixtures/io/samples.kujo")
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"samples\n");
}

#[test]
fn interpreter_reinterprets_without_numeric_conversion() {
    let mut interp = Interpreter::new();
    for bits in [i64::MIN, 1, -1, 0x7ff8000000000042, i64::MAX] {
        let value = interp.call_native_function_impl("f64_from_bits", &[Value::Int(bits)]);
        let out = interp.call_native_function_impl("f64_to_bits", &[value]);
        assert!(matches!(out, Value::Int(n) if n == bits));
    }
    for (name, wrong) in [("f64_from_bits", Value::Float(1.0)), ("f64_to_bits", Value::Int(1))] {
        assert!(matches!(interp.call_native_function_impl(name, &[wrong]), Value::Error(_)));
    }
}
