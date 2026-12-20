#![cfg(feature = "runtime-jit")]
use std::process::Command;

#[test]
fn independent_weighted_loops_keep_their_outputs_and_execute_the_selected_worker() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("generated.kujo");
    for seed in [37_u32, 16271, 64193] {
        let m = seed % 43 + 2;
        let b = seed % 19 + 2;
        let d = seed % 1301 + 1303;
        let source = format!(
            r#"
func stream{seed}(n, seed) {{
    mut acc := seed
    mut j := 2
    while j < n {{
        acc = (acc * {m} + j * {b}) % {d}
        j += 1
    }}
    return acc
}}
print(stream{seed}(1001, -971))
print(stream{seed}(2003, 17))
try {{ print(stream{seed}(257,9223372036854775807)) }} except e {{ print("caught") }}
"#
        );
        std::fs::write(&file, source).unwrap();
        let run = |mode: &str| {
            let out = Command::new(env!("CARGO_BIN_EXE_kujo"))
                .args(["run", mode])
                .arg(&file)
                .env_remove("DISABLE_JIT")
                .env_remove("DISABLE_FUNCTION_JIT")
                .env_remove("DEBUG_JIT_IR")
                .env_remove("DEBUG_JIT_ASM")
                .env("DEBUG_JIT", "1")
                .output()
                .unwrap();
            let trace = String::from_utf8_lossy(&out.stderr);
            assert!(out.status.success(), "{mode}: {trace}");
            if mode == "--auto-jit" {
                assert_eq!(trace.matches("executed precompiled affine").count(), 2, "{trace}");
            }
            String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n")
        };
        let vm = run("--vm");
        assert!(vm.ends_with("caught\n"));
        assert_eq!(vm, run("--auto-jit"));
        assert_eq!(vm, run("--jit"));
    }
}
