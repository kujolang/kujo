#![cfg(feature = "runtime-network")]

use std::process::Command;

#[test]
fn guarded_launch_agrees_with_explicit_runners_and_preserves_diagnostics() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ü guarded.kujo");
    std::fs::write(&path, "func f(n) { if n < 1 { return 0 } return 1+f(n-1) } print(f(80))")
        .unwrap();
    for flags in [&["run"][..], &["run", "--vm"], &["run", "--interpreter"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_kujo")).args(flags).arg(&path).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        assert_eq!(out.stdout, b"80\n");
    }
    let check = || {
        Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["check", "--quiet"])
            .arg(&path)
            .output()
            .unwrap()
    };
    let ok = check();
    assert!(ok.status.success() && ok.stdout.is_empty());
    std::fs::write(&path, "let broken := ").unwrap();
    let bad = check();
    assert_eq!(bad.status.code(), Some(3));
    assert!(!bad.stderr.is_empty());
}
