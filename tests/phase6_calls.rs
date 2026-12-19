#![cfg(feature = "runtime-jit")]

use std::process::Command;

#[test]
fn recursive_literal_ranges_preserve_order_and_outside_values() {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("literals.kujo");
    for (a, x, b, y) in [(2, 1, 3, 2), (3, 1, 2, 2), (2, 8, 3, 8), (3, 5, 2, 11), (1, 7, 3, 1)] {
        // With non-adjacent keys, decrement by two so the initial tree
        // visits only odd arguments. The hole must trigger the VM error.
        let step = if a == 1 { 2 } else { 1 };
        let source = format!(
            r#"
            func descend(n) {{
                if n == {a} {{ return {x} }}
                if n == {b} {{ return {y} }}
                return descend(n-{step}) + descend(n-2)
            }}
            print(descend(21))
            print(descend(11))
            print(descend({a}))
            print(descend({b}))
            try {{ print(descend(2)) }} except e {{ print("depth") }}
            try {{ print(descend(0)) }} except e {{ print("depth") }}
        "#
        );
        std::fs::write(&program, source).unwrap();
        let run = |mode: &str| {
            Command::new(env!("CARGO_BIN_EXE_kujo"))
                .args(["run", "--scheduler-no-timeout", mode])
                .arg(&program)
                .env_remove("DISABLE_JIT")
                .env_remove("DISABLE_FUNCTION_JIT")
                .env("DEBUG_JIT", "1")
                .output()
                .unwrap()
        };
        let vm = run("--vm");
        let auto = run("--auto-jit");
        let trace = String::from_utf8_lossy(&auto.stderr);
        assert!(vm.status.success() && auto.status.success(), "{source} {trace}");
        assert_eq!(vm.stdout, auto.stdout, "{source}");
        assert!(trace.contains("function 'descend' (private recursion"), "{source} {trace}");
        assert!(trace.contains("private recursion declined"), "{source} {trace}");
    }
}
