#![cfg(feature = "runtime-jit")]

use std::process::Command;

#[test]
fn recursive_integer_worker_preserves_types_depth_and_errors() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("recursion.kujo");
    std::fs::write(
        &file,
        r#"
        func sum_to(n) { if n <= 0 { return n } return n + sum_to(n - 1) }
        func product(n) { if n < 2 { return 1 } return n * product(n - 1) }
        func odd_steps(n) { if n < 1 { return 0 } if n == 1 { return 1 } return odd_steps(n - 2) }
        func branch(n) { if n < 2 { return n } return branch(n - 2) + branch(n - 1) }
        mut i := 0
        while i < 145 {
            assert_equal(sum_to(4), 10)
            assert_equal(product(5), 120)
            assert_equal(odd_steps(9), 1)
            assert_equal(branch(7), 13)
            i += 1
        }
        assert_equal(sum_to(2.5), 4.0)
        assert_equal(sum_to(10), 55)
        assert_equal(product(20), 2432902008176640000)
        mut caught := 0
        try { product(21) } except e { caught += 1 }
        try { sum_to(400) } except e { caught += 1 }
        try { sum_to(true) } except e { caught += 1 }
        assert_equal(caught, 3)
        assert_equal(sum_to(3), 6)
        print("PASS")
    "#,
    )
    .unwrap();
    for mode in ["vm", "jit", "diagnostic"] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.args(["run", "--scheduler-no-timeout"]);
        if mode != "vm" {
            command.arg("--jit").env("DEBUG_JIT_IR", "asm");
        }
        if mode == "diagnostic" {
            command.arg("--measurements").arg(dir.path().join("stats.json"));
        }
        let output = command.arg(&file).output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{mode}: {stderr}");
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "PASS");
        if mode != "vm" {
            assert!(stderr.contains("JIT machine code for sum_to ("), "{mode}: missing listing");
            for name in ["sum_to", "product", "odd_steps", "branch"] {
                assert!(
                    stderr.contains(&format!("'{name}' (integer recursion)")),
                    "{mode}: {name} missing"
                );
            }
        }
    }
}

#[test]
fn scalar_recursion_does_not_admit_effectful_or_mixed_expressions() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("mixed.kujo");
    std::fs::write(
        &file,
        r#"
        mut visits := 0
        func effect(n) { visits += 1 if n < 1 { return 0 } return effect(n - 1) }
        func mix(n) { if n < 1 { return 0.5 } return mix(n - 1) + 1 }
        mut i := 0
        while i < 150 {
            assert_equal(effect(2), 0)
            assert_equal(mix(2), 2.5)
            i += 1
        }
        print(visits)
    "#,
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .args(["run", "--jit"])
        .arg(file)
        .env("DEBUG_JIT_IR", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "450");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("(integer recursion)"));
}

#[test]
fn branching_leaf_preserves_constant_results_and_logical_exhaustion() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("terminal.kujo");
    std::fs::write(
        &file,
        r#"
        func count(n) {
            if n <= 0 { return 3 }
            return count(n-1) + count(0)
        }
        func reverse(n) {
            if n >= 0 { return n }
            return reverse(n+1) + reverse(2)
        }
        mut i := 0
        while i < 200 {
            assert_equal(count(4),15)
            assert_equal(reverse(-5),10)
            i += 1
        }
        try { print(count(500)) } except e { print("depth") }
        print(reverse(-3))
        print(count(1))
    "#,
    )
    .unwrap();
    for mode in ["--vm", "--jit", "--auto-jit"] {
        let out = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", mode, "--scheduler-no-timeout"])
            .arg(&file)
            .output()
            .unwrap();
        assert!(out.status.success(), "{mode}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), "depth\n6\n6\n");
    }
}
