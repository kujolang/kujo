#[path = "support/checked_execution.rs"]
mod checked_execution;

use std::process::Command;

#[test]
fn debug_call_flag_changes_inside_a_callback_are_visible_on_return() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("debug_transition.kujo");
    std::fs::write(
        &source,
        r#"
func switch_debug() {
    env_set("DEBUG_JIT_CALL", "1")
    return 413
}
func call_switch() {
    mut i := 0
    while i < 2 { i += 1 }
    return switch_debug()
}
assert_equal(call_switch(),413)
assert_equal(env("DEBUG_JIT_CALL"),"1")
print("DEBUG TRANSITION PASS")
"#,
    )
    .unwrap();
    for mode in ["vm", "interpreter", "jit"] {
        let measurements = directory.path().join(format!("{mode}.json"));
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command
            .arg("run")
            .env_remove("DEBUG_JIT")
            .env_remove("DEBUG_JIT_LOOP")
            .env_remove("DEBUG_JIT_CALL")
            .env_remove("DISABLE_FUNCTION_JIT");
        match mode {
            "interpreter" => {
                command.arg("--interpreter");
            }
            "jit" => {
                command.arg("--jit").arg("--measurements").arg(&measurements);
            }
            _ => {}
        }
        let output = command.arg(&source).output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{mode}: {stderr}");
        assert_eq!(output.stdout, b"DEBUG TRANSITION PASS\n", "{mode}");
        if mode == "jit" {
            checked_execution::verify(&measurements, &stderr, "success", false, &[]);
        }
    }
}
