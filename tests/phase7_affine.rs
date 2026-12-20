#![cfg(feature = "runtime-jit")]

use std::process::Command;

#[test]
fn modular_workers_preserve_signed_inputs_rebinding_and_effects() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("sequence.kujo");
    let source = r#"
        func change(a,b) { return (a * 23 + b) % 7919 }
        func process_values(n,seed) {
            mut value := seed
            mut counter := 0
            while counter < n {
                value = change(value,counter)
                counter += 1
            }
            return value
        }
        func direct(seed,n) {
            mut counter := 3
            mut value := seed
            while counter < n {
                value = (value * 53 + counter) % 16384
                counter += 1
            }
            return value
        }
        print(process_values(17001,5))
        print(process_values(257,-43))
        print(direct(27,17000))
        print(direct(-8,256))
        try { print(process_values(1,9223372036854775807)) } except e { print("overflow") }
        func later(a,b) { print(b) return a-b }
        change = later
        print(process_values(3,19))
    "#;
    std::fs::write(&path, source).unwrap();
    let run = |mode: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", "--scheduler-no-timeout", mode])
            .arg(&path)
            .env_remove("DISABLE_JIT")
            .env_remove("DISABLE_FUNCTION_JIT")
            .env("DEBUG_JIT", "1")
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{mode} {log}");
        if mode == "--auto-jit" {
            assert!(log.contains("executed precompiled affine"), "{log}");
        }
        String::from_utf8(output.stdout).unwrap().replace("\r\n", "\n")
    };
    let vm = run("--vm");
    assert!(vm.ends_with("overflow\n0\n1\n2\n16\n"), "{vm}");
    assert_eq!(vm, run("--auto-jit"));
}
