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

#[test]
fn seeded_integer_expressions_agree_across_tiers_and_repeated_calls() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("seeded.kujo");
    let mut seed = 0x5ed5_5eed_u32;
    let mut source = String::new();
    let mut expected = String::new();
    for case in 0..12 {
        let mut draw = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            i64::from(seed)
        };
        let multiplier = 2 + draw() % 47;
        let offset = draw() % 2001 - 1000;
        let modulus = [2, 3, 7, 16, 31, 1000003][case % 6];
        let initial = draw() % 10001 - 5000;
        source.push_str(&format!(
            "func step{case}(n, x) {{ mut i := 0 mut a := x while i < n {{ a = (a * {multiplier} + ({offset}) - i) % {modulus} i += 1 }} return a }}\n"
        ));
        for n in [5, 4097, 4013, 0] {
            let mut a = initial;
            for i in 0..n {
                a = (a * multiplier + offset - i) % modulus;
            }
            expected.push_str(&format!("{a}\n"));
            source.push_str(&format!("print(step{case}({n}, {initial}))\n"));
        }
    }
    std::fs::write(&file, source).unwrap();
    for mode in ["vm", "interpreter", "jit", "auto-jit", "safe-backend"] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.args(["run", "--scheduler-no-timeout"]);
        if mode != "vm" {
            command.arg(format!("--{mode}"));
        }
        let out = command.arg(&file).output().unwrap();
        assert!(out.status.success(), "{mode}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(
            String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"),
            expected,
            "{mode}"
        );
    }
}

#[test]
fn native_rollout_and_vm_override_have_distinct_entry_policies() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("policy.kujo");
    std::fs::write(
        &script,
        "func tick(n,seed) { mut x := seed mut i := 0 while i < n { x += 1 i += 1 } return x } print(tick(20001,0))",
    )
    .unwrap();
    let run = |flags: &[&str], disabled: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kujo"));
        cmd.arg("run")
            .args(flags)
            .arg(&script)
            .env("DEBUG_JIT", "1")
            .env_remove("DEBUG_VM")
            .env_remove("DISABLE_JIT");
        if disabled {
            cmd.env("DISABLE_JIT", "1");
        }
        cmd.output().unwrap()
    };
    for (flags, disabled, expected) in [
        (&[][..], false, cfg!(feature = "native-default")),
        (&["--vm"], false, false),
        (&["--safe-backend"], false, false),
        (&["--untrusted"], false, false),
        (&["--auto-jit"], false, true),
        (&[], true, false),
    ] {
        let output = run(flags, disabled);
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{log}");
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "20001");
        assert_eq!(log.contains("Successfully compiled function 'tick'"), expected, "{log}");
    }
    for other in ["--vm", "--jit", "--auto-jit", "--interpreter"] {
        assert_eq!(run(&["--safe-backend", other], false).status.code(), Some(2));
    }
    for other in ["--jit", "--auto-jit", "--interpreter"] {
        assert_eq!(run(&["--vm", other], false).status.code(), Some(2));
    }
}

#[test]
fn local_dictionary_setup_can_precede_a_large_predicted_loop() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("dict.kujo");
    std::fs::write(
        &file,
        r#"
        func tally(n) {
            mut counts := {"ok":1}
            mut i := 0
            while i < n { counts["ok"] += 2 i += 1 }
            return counts["ok"]
        }
        print(tally(17000))
    "#,
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .args(["run", "--auto-jit"])
        .arg(file)
        .env("DEBUG_JIT", "1")
        .env_remove("DISABLE_JIT")
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{log}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "34001");
    assert!(log.contains("Function 'tally' hit threshold (1 calls)"), "{log}");
}

#[test]
fn short_call_loops_promote_as_one_function_on_reentry() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("calls.kujo");
    let source = r#"
        func add(x, y) { return x + y }
        func count(n) {
            mut i := 0
            mut x := 0
            while i < n { x = add(x, i) i += 1 }
            return x
        }
        print(count(6100))
    "#;
    for again in [false, true] {
        let second = if again { "print(count(6100))" } else { "" };
        std::fs::write(&file, format!("{source}{second}")).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", "--auto-jit"])
            .arg(&file)
            .env("DEBUG_JIT", "1")
            .env_remove("DISABLE_JIT")
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{log}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
            "18601950\n".repeat(1 + usize::from(again))
        );
        assert!(!log.contains("Successfully compiled hot loop"), "{log}");
        assert_eq!(log.contains("Successfully compiled function 'count'"), again, "{log}");
    }
}
