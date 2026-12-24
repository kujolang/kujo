use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn build(dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(dir)
        .args(["build-bytecode", "entry.kujo", "-o", "program.kujobc"])
        .output()
        .unwrap()
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kujo-bytecode")).current_dir(dir).args(args).output().unwrap()
}

fn compile(dir: &Path, code: &str) -> Vec<u8> {
    fs::write(dir.join("entry.kujo"), code).unwrap();
    let output = build(dir);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty());
    fs::read(dir.join("program.kujobc")).unwrap()
}

#[test]
fn deterministic_source_free_and_restricted() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    let code = r#"write_file("effect", "done")
print(42)"#;
    assert_eq!(compile(a.path(), code), compile(b.path(), code));
    assert!(!a.path().join("effect").exists());
    assert_eq!(build(a.path()).status.code(), Some(5));
    fs::remove_file(a.path().join("entry.kujo")).unwrap();
    let denied = run(a.path(), &["--untrusted", "program.kujobc"]);
    assert_eq!(denied.status.code(), Some(4), "{denied:?}");
    assert!(!a.path().join("effect").exists());
    let ok = run(a.path(), &["--allow-fs-write", "program.kujobc"]);
    assert_eq!(ok.stdout, b"42\n", "{ok:?}");
    assert_eq!(fs::read(a.path().join("effect")).unwrap(), b"done");
}

#[test]
fn rejects_damage_and_abi_drift_without_fallback() {
    use sha2::{Digest, Sha256};
    let d = tempfile::tempdir().unwrap();
    let bytes = compile(d.path(), "print(42)");
    let mut incompatible = bytes.clone();
    let start = incompatible.windows(7).position(|w| w == br#""abi":""#).unwrap() + 7;
    incompatible[start] = b'x';
    let digest = Sha256::digest(&incompatible[40..]);
    incompatible[8..40].copy_from_slice(&digest);
    for bad in [&bytes[..3], &bytes[..bytes.len() - 1], &incompatible] {
        fs::write(d.path().join("program.kujobc"), bad).unwrap();
        let result = run(d.path(), &["program.kujobc"]);
        assert_eq!(result.status.code(), Some(4), "{result:?}");
        assert!(result.stdout.is_empty());
    }
}

#[test]
fn sealed_imports() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("helper.kujo"), "export func answer() { return 42 }").unwrap();
    compile(d.path(), "from helper import answer\nprint(answer())");
    fs::write(d.path().join("helper.kujo"), "print(99)").unwrap();
    let result = run(d.path(), &["program.kujobc"]);
    assert_eq!(result.stdout, b"42\n", "{result:?}");
}
