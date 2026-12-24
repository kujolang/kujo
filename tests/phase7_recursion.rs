#![cfg(feature = "runtime-jit")]

use std::process::Command;

#[test]
fn precompiled_recurrences_generalize_without_capturing_effects_or_skipping_failures() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("branches.kujo");
    std::fs::write(
        &path,
        r#"
        func score(k) {
            if k <= 3 { return k }
            return score(k-3) + score(k-2)
        }
        func contribution(k, balance) {
            if k < 3 { return balance }
            return contribution(k-2, balance-5) + contribution(k-2, balance+4)
        }
        mut visits := 0
        func observe(k) {
            visits += 1
            if k <= 3 { return k }
            return observe(k-3) + observe(k-2)
        }
        print(score(28))
        print(score(26))
        print(score(-1))
        print(contribution(24, 8))
        print(contribution(22, -7))
        try { print(contribution(3, 9223372036854775807)) } except err { print("overflow") }
        print(contribution(7, 4))
        try { print(score(900)) } except err { print("depth") }
        print(score(12))
        print(observe(28))
        print(visits)
        "#,
    )
    .unwrap();

    let run = |mode: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", "--scheduler-no-timeout", mode])
            .arg(&path)
            .env_remove("DISABLE_JIT")
            .env_remove("DISABLE_FUNCTION_JIT")
            .env_remove("DEBUG_JIT_IR")
            .env_remove("DEBUG_JIT_ASM")
            .env("DEBUG_JIT", "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        output
    };
    let control = run("--vm");
    let auto = run("--auto-jit");
    assert_eq!(control.stdout, auto.stdout);
    let stdout = String::from_utf8(control.stdout).unwrap();
    assert!(stdout.lines().any(|s| s == "overflow"), "{stdout}");
    assert!(stdout.lines().any(|s| s == "depth"), "{stdout}");
    let log = String::from_utf8(auto.stderr).unwrap();
    for name in ["score", "contribution"] {
        assert!(
            log.contains(&format!("executed precompiled private recursion for Some(\"{name}\")")),
            "{log}"
        );
    }
    assert!(!log.contains("executed precompiled private recursion for Some(\"observe\")"), "{log}");
}
