#![cfg(feature = "runtime-jit")]
use std::process::Command;

fn compare(source: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private.kujo");
    std::fs::write(&path, source).unwrap();
    let run = |mode: &str, trace: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kujo"));
        cmd.env_remove("DEBUG_JIT");
        if trace {
            cmd.env("DEBUG_JIT", "1");
        }
        cmd.args(["run", mode])
            .arg(&path)
            .env_remove("DISABLE_JIT")
            .env_remove("DISABLE_FUNCTION_JIT")
            .output()
            .unwrap()
    };
    let vm = run("--vm", false);
    let ordinary = run("--auto-jit", false);
    assert_eq!(ordinary.status.code(), vm.status.code());
    assert_eq!(ordinary.stdout, vm.stdout);
    assert_eq!(ordinary.stderr, vm.stderr);
    let auto = run("--auto-jit", true);
    let log = String::from_utf8(auto.stderr).unwrap();
    assert_eq!(auto.status.code(), vm.status.code(), "{log}");
    assert_eq!(auto.stdout, vm.stdout, "{log}");
    if !vm.status.success() {
        assert_eq!(vm.status.code(), Some(4), "{log}");
        assert!(log.contains("[KUJOVM001]"), "{log}");
    }
    log
}

#[test]
fn nested_integer_workers_compile_once_and_guard_dynamic_divisors() {
    let source = r#"
        func step(x,i) { return x * 7 - i }
        func reduce(x,d) { return x % d }
        func work(n,seed,d) {
            mut x := seed
            mut i := 0
            while i < n { x = reduce(step(x,i), d) i += 1 }
            return x
        }
    "#;
    let cold = compare(&format!("{source} print(work(12,3,13))"));
    assert!(!cold.contains("closed worker"), "{cold}");
    let log = compare(&format!(
        "{source} print(work(5300,7,13)) print(work(60,3,-17)) print(work(10,2,0))"
    ));
    assert_eq!(log.matches("closed worker, VM fallback").count(), 1, "{log}");
    assert!(log.contains("closed worker declined"), "{log}");
    assert!(log.contains("automatic attempts=1 "), "{log}");
}

#[test]
fn closed_loop_type_drift_and_cold_errors_stay_observable() {
    let source = r#"
        func divide(n,x,d) {
            mut result := 0
            mut i := 0
            while i < n { result = x / d i += 1 }
            return result
        }
        print(divide(20000,-15,4))
        print(divide(3,7.5,2))
        print(divide(0,1,0))
        print(divide(1,7,0))
    "#;
    let log = compare(source);
    assert!(log.contains("closed worker, VM fallback"), "{log}");
    assert!(log.contains("closed worker declined"), "{log}");
}
