#![cfg(feature = "runtime-jit")]
use std::process::Command;

#[test]
fn scaled_cells_keep_signed_wide_and_overflow_paths() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("stride.kujo");
    std::fs::write(
        &file,
        r#"
func scaled(n, seed) {
    mut values := [seed, 3, 5, 7, 9]
    mut total := 0
    mut i := 0
    while i < n {
        let k := (i*3) % 5
        values[k] = (values[k]*7+i) % 101
        total += values[k] + values[4-k]
        i += 1
    }
    return total
}
print(scaled(20000,17))
print(scaled(0,9223372036854775807))
print(scaled(3,-1001))
print(scaled(3,2147483647))
print(scaled(3,2147483648))
try { print(scaled(2,9223372036854775807)) } except e { print("overflow") }
print(scaled(20,8))
"#,
    )
    .unwrap();
    for mode in ["--vm", "--interpreter", "--jit", "--auto-jit"] {
        let run = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", "--scheduler-no-timeout", mode])
            .arg(&file)
            .env_remove("DISABLE_JIT")
            .env_remove("DISABLE_FUNCTION_JIT")
            .env("DEBUG_JIT", "1")
            .env("DEBUG_JIT_IR", "1")
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&run.stderr);
        assert!(run.status.success(), "{mode}: {log}");
        assert_eq!(
            String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
            "1998966\n0\n97\n164\n171\noverflow\n2391\n",
            "{mode}"
        );
        if mode == "--auto-jit" {
            assert!(log.contains("JIT IR kujo_closed_"), "{log}");
            // One reciprocal for the stride, one for the guarded update.
            assert!(log.matches("umulhi").count() >= 2, "{log}");
            assert!(log.contains("smulhi"), "missing signed path: {log}");
            assert!(log.contains("closed worker declined"), "missing overflow retry: {log}");
        }
    }
}
