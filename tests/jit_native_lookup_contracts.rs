use std::process::Command;

#[test]
fn hot_builtin_calls_and_user_shadowing_agree_across_runtimes() {
    let dir = tempfile::tempdir().unwrap();
    for (name, source) in [
        (
            "native",
            r#"
func mask(value) { return bit_and(value, 4294967295) }
func shift(value) { return bit_shl(value, 2) }
mut i := 0
while i < 200 {
    assert_equal(mask(12345), 12345)
    assert_equal(shift(7), 28)
    i += 1
}
print("PASS")
"#,
        ),
        (
            "shadow",
            r#"
func bit_and(a, b) { return a + 7 }
func mask(value) { return bit_and(value, 4294967295) }
mut i := 0
while i < 200 { assert_equal(mask(12345), 12352) i += 1 }
print("PASS")
"#,
        ),
    ] {
        let path = dir.path().join(format!("{name}.kujo"));
        std::fs::write(&path, source).unwrap();
        for mode in [None, Some("--interpreter"), Some("--jit")] {
            let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
            command.arg("run").arg(&path).arg("--scheduler-no-timeout");
            if let Some(flag) = mode {
                command.arg(flag);
            }
            let output = command.output().unwrap();
            assert!(
                output.status.success(),
                "{name} {mode:?}: {:?}\n{}\n{}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "PASS");
        }
    }
}

#[cfg(feature = "runtime-jit")]
#[test]
fn compiled_local_len_preserves_live_roots_and_dynamic_results() {
    let dir = tempfile::tempdir().unwrap();
    for (name, source) in [
        (
            "live",
            r#"
func probe(data) {
    mut i := 0
    mut hits := 0
    while i < len(data) {
        if data[i] == 255 { hits += 1 }
        i += 1
    }
    return hits
}
func grow() {
    mut xs := [1]
    mut i := 0
    while i < len(xs) {
        if i < 4 { xs = push(xs, i) }
        i += 1
    }
    return i
}
func inspect(data) {
    mut i := 0
    while i < 1 { i += 1 }
    return len(data)
}
let original := bytes([255,0,255])
assert_equal(probe(original), 2)
assert_equal(probe(bytes([])), 0)
assert_equal(probe([0,255]), 1)
assert_equal(grow(), 5)
assert_equal(inspect(original), 3)
assert_equal(inspect("é"), 1)
assert_equal(inspect({"key":1}), 1)
mut caught := false
try { inspect(4) } except error { caught = true }
assert_equal(caught, true)
assert_equal(inspect(original), 3)
assert_equal(original[-1], 255)
print("PASS")
"#,
        ),
        (
            "shadow",
            r#"
mut calls := 0
func len(data) { calls += 1 return [data, calls] }
func probe(data) {
    mut i := 0
    while i < 1 { i += 1 }
    return len(data)
}
assert_equal(probe(bytes([1,2])), [bytes([1,2]),1])
assert_equal(probe([3]), [[3],2])
assert_equal(calls, 2)
print("PASS")
"#,
        ),
    ] {
        let path = dir.path().join(format!("{name}.kujo"));
        std::fs::write(&path, source).unwrap();
        for mode in [None, Some("--interpreter"), Some("--jit")] {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_kujo"));
            cmd.args(["run", "--untrusted"]).arg(&path);
            if let Some(flag) = mode {
                cmd.arg(flag);
            }
            let metrics = dir.path().join(format!("{name}.json"));
            if mode == Some("--jit") {
                cmd.env("DEBUG_JIT", "1").arg("--measurements").arg(&metrics);
            }
            let output = cmd.output().unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "{name} {mode:?}: {stderr}");
            assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "PASS");
            if mode == Some("--jit") {
                assert!(stderr.contains("Successfully compiled function 'probe'"), "{stderr}");
                let report: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(metrics).unwrap()).unwrap();
                assert!(report["counters"]["jit_native_function_entries"].as_u64().unwrap() >= 2);
            }
        }
    }
}
