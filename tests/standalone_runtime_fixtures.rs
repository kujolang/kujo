// Framework suites and programs with measured durations have their own
// success criteria. Run them alongside the deterministic snapshot tests.
use std::process::Command;

fn run(mode: &str, fixture: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([mode, &format!("tests/{fixture}.kujo")])
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "{fixture}: {stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

#[test]
fn generators() {
    assert!(run("test-run", "generators_test").contains("Tests: 40 total, 40 passed, 0 failed"));
}

#[test]
fn iterators() {
    assert!(run("test-run", "iterators_test").contains("Tests: 10 total, 10 passed, 0 failed"));
}

#[test]
fn direct_recursion_and_ignored_initializers() {
    let output = run("run", "jit_direct_recursion");
    assert!(output.contains("=== All JIT Direct Recursion Tests PASSED ==="));
}

#[test]
fn loop_results() {
    let output = run("run", "jit_loop_tests");
    assert!(!output.contains("FAIL:"), "{output}");
    assert_eq!(output.matches("PASS:").count(), 5);
}

#[test]
fn register_locals() {
    assert!(
        run("run", "jit_register_locals").contains("All JIT register-based locals tests passed!")
    );
}

#[test]
fn crypto_round_trips() {
    let output = run("run", "stdlib_crypto_test");
    assert!(output.contains("Test Results: 30/30 passed"), "{output}");
}

#[test]
fn ignored_initializers_execute_once_and_preserve_the_stack() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("discard.kujo");
    std::fs::write(
        &file,
        "func observe(n) { print(n) return n }
         let _ := observe(7)
         func call(n) { let _ := observe(n) return 5 }
         print(call(11))",
    )
    .unwrap();
    for mode in ["--vm", "--safe-backend", "--interpreter"] {
        let out = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", mode])
            .arg(&file)
            .output()
            .unwrap();
        assert!(out.status.success(), "{mode}: {out:?}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).lines().collect::<Vec<_>>(),
            ["7", "11", "5"]
        );
    }
}
