#![cfg(feature = "runtime-jit")]

use std::process::Command;
fn measure(source: &str, disabled: bool) -> u64 {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("tier.kujo");
    let report = dir.path().join("stats.json");
    std::fs::write(&script, source).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
    command.args(["run", "--auto-jit", "--measurements"]).arg(&report).arg(&script);
    if disabled {
        command.env("DISABLE_JIT", "1");
    }
    let result = command.output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    assert_eq!(String::from_utf8_lossy(&result.stdout).trim(), "42");
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(report).unwrap()).unwrap();
    json["counters"]["jit_native_boundary_entries"].as_u64().unwrap()
}

#[test]
fn tiering_skips_cold_code_and_promotes_hot_regions() {
    let cold = "func count(n) { mut i := 0 while i < n { i += 1 } return i } print(count(42))";
    assert_eq!(measure(cold, false), 0);
    let hot =
        "func count(n) { mut i := 0 while i < n { i += 1 } return i } print(count(40042)-40000)";
    assert!(measure(hot, false) > 0);
    assert_eq!(measure(hot, true), 0);
    assert!(
        measure(
            "func inc(n) { return n+1 } mut i := 0 while i < 5000 { i = inc(i) } print(i-4958)",
            false
        ) > 0
    );
}

#[test]
fn auto_jit_conflicts_with_explicit_runtime_and_preserves_restrictions() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("tier.kujo");
    std::fs::write(&script,"func run(n) { if n == 0 { return time_ns() } return n } mut i := 0 while i < 6000 { i = run(i+1) } print(run(0))").unwrap();
    for flag in ["--interpreter", "--jit", "--untrusted"] {
        let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", "--auto-jit", flag])
            .arg(&script)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(if flag == "--untrusted" { 4 } else { 2 }),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
