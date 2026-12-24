#![cfg(feature = "runtime-jit")]

use std::process::Command;

#[test]
fn inline_integer_calls_keep_rebinding_nested_evaluation_and_error_edges() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("integer_calls.kujo");
    std::fs::write(
        &path,
        r#"
        func step(x, i) { return (x*13+i)%65521 }
        func run_step(n, seed) {
            mut x := seed
            mut i := 0
            while i < n {
                x = step(x,i)
                i += 1
            }
            return x
        }
        func delta(x) { return x - 3 }
        func update(n, seed) {
            mut x := seed
            mut i := 0
            while i < n {
                x = delta(x)
                i += 1
            }
            return x
        }
        func emit() { print(run_step(9, 17)) }
        emit()
        print(run_step(0,12))
        print(update(8, 13))
        print(update(8, 13.5))
        try { run_step(2, 9223372036854775807) } except err { print("caught") }
        print(run_step(9, 17))
        func other(x,i) { return x - i }
        step = other
        emit()
        print(run_step(9,17))
        func advance(x, delta, divisor) {
            return (x * 37 + delta) % divisor
        }

        func calls(n, seed, width) {
            mut x := seed
            mut i := 0
            while i < n {
                x = advance(advance(x, i, 99991), width, 65521)
                i += 1
            }
            return x
        }

        print(calls(19, 17, 8))
        print(calls(19, -17, -8))
    "#,
    )
    .unwrap();
    for flag in [None, Some("--jit"), Some("--interpreter")] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.arg("run").arg(&path);
        if let Some(flag) = flag {
            command.arg(flag);
        }
        if flag == Some("--jit") {
            command.env("DEBUG_JIT", "1");
        }
        let result = command.output().unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(result.status.success(), "{flag:?}: {stderr}");
        assert_eq!(
            String::from_utf8_lossy(&result.stdout).lines().collect::<Vec<_>>(),
            ["41063", "12", "-11", "-10.5", "caught", "41063", "-19", "-19", "41724", "-11986"],
            "{flag:?}: {stderr}"
        );
        if flag == Some("--jit") {
            for name in ["run_step", "update", "calls"] {
                assert!(
                    stderr.contains(&format!("guarded integer leaf inlined into '{name}'")),
                    "{stderr}"
                );
            }
        }
    }
}

#[test]
fn arithmetic_decline_keeps_named_inputs_and_generic_jit_diagnostics() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("decline.kujo");
    std::fs::write(
        &path,
        r#"
        func divide(x,i) { return x / i }
        func work(n, seed) {
            mut x := seed
            mut i := n
            while i >= 0 {
                x = divide(x,i)
                i -= 1
            }
            return x
        }
        try { work(3,123) } except e { print(str(e)) }
    "#,
    )
    .unwrap();
    // Measurement mode runs the instrumented generic call path. Confirm the
    // speculative arithmetic exit reports that exact error and call stack.
    let mut outputs = Vec::new();
    for measured in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.args(["run", "--jit"]);
        if measured {
            command.arg("--measurements").arg(dir.path().join("measurements.json"));
        }
        let result = command.arg(&path).env("DEBUG_JIT", "1").output().unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(result.status.success(), "{stderr}");
        assert!(stderr.contains("guarded integer leaf inlined into 'work'"), "{stderr}");
        outputs.push(String::from_utf8(result.stdout).unwrap());
    }
    assert!(outputs[0].contains("divide"), "{outputs:?}");
    assert_eq!(outputs[0], outputs[1]);
}

#[test]
fn literal_and_variable_divisors_in_the_same_loop_keep_checked_arithmetic() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("divisors.kujo");
    std::fs::write(
        &script,
        r#"
        func rem(x, d) { return x % d }
        func mixed(n, x, divisor) {
            mut i := 0
            mut result := x
            while i < n {
                result = rem(rem(result, 127) + i, divisor)
                i += 1
            }
            return result
        }
        func zero(n, x) {
            mut i := 0
            mut result := x
            while i < n {
                result = rem(result, 0)
                i += 1
            }
            return result
        }
        print(mixed(8, -987654321, 51))
        print(mixed(3, 9223372036854775807, -17))
        try { print(mixed(3, 8, 0)) } except err { print("dynamic error") }
        print(zero(0, 7))
        try { print(zero(1, 7)) } except err { print("literal error") }
        print(mixed(8, -987654321, 51))
    "#,
    )
    .unwrap();
    let run = |mode: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", mode])
            .arg(&script)
            .env("DEBUG_JIT", "1")
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{log}");
        if mode == "--jit" {
            for name in ["mixed", "zero"] {
                assert!(
                    log.contains(&format!("selected guarded entry for Some(\"{name}\")")),
                    "{log}"
                );
            }
        }
        String::from_utf8(output.stdout).unwrap().replace("\r\n", "\n")
    };
    let expected = run("--interpreter");
    assert!(expected.contains("dynamic error\n7\nliteral error\n"), "{expected}");
    assert_eq!(run("--jit"), expected);
}
