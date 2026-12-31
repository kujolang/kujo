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
fn sealed_multi_symbol_imports() {
    let d = tempfile::tempdir().unwrap();
    let helper = d.path().join("helper.kujo");
    fs::write(&helper, "export left := 17\nexport right := 25\n").unwrap();
    compile(d.path(), "from helper import left, right\nprint(left + right)");
    fs::remove_file(helper).unwrap();
    let result = run(d.path(), &["program.kujobc"]);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"42\n");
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

#[test]
fn both_launchers_keep_exact_argv_and_skip_frontend() {
    let dir = tempfile::tempdir().unwrap();
    compile(dir.path(), "let a := args()\nprint(len(a))\nprint(a[0])\nprint(a[1])\nprint(a[2])");
    fs::remove_file(dir.path().join("entry.kujo")).unwrap();
    for (i, bin) in
        [env!("CARGO_BIN_EXE_kujo"), env!("CARGO_BIN_EXE_kujo-bytecode")].iter().enumerate()
    {
        let mut cmd = Command::new(bin);
        if i == 0 {
            cmd.arg("run-bytecode");
        }
        let path = dir.path().join(format!("measures-{i}.json"));
        let out = cmd
            .current_dir(dir.path())
            .arg("--measurements")
            .arg(&path)
            .args(["program.kujobc", "--", "", "--flag", "a\x1fb"])
            .output()
            .unwrap();
        assert_eq!(out.stdout, b"3\n\n--flag\na\x1fb\n", "{out:?}");
        let data: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(data["counters"]["source_parse_wall_ns"], 0);
        assert_eq!(data["counters"]["bytecode_compile_wall_ns"], 0);
    }
    for flag in ["--jit", "--auto-jit", "--interpreter"] {
        assert_eq!(run(dir.path(), &[flag, "program.kujobc"]).status.code(), Some(2));
    }
}

#[test]
fn runtime_diagnostics_match_source() {
    let d = tempfile::tempdir().unwrap();
    compile(d.path(), r#"print(read_file("absent.txt"))"#);
    let flags = ["--json-runtime-diagnostics", "--untrusted"];
    let source = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(d.path())
        .arg("run")
        .args(flags)
        .arg("entry.kujo")
        .output()
        .unwrap();
    let artifact = run(d.path(), &[flags[0], flags[1], "program.kujobc"]);
    assert_eq!(source.status.code(), Some(4));
    assert_eq!(artifact.status, source.status);
    assert_eq!(artifact.stdout, source.stdout);
    assert!(!artifact.stdout.is_empty());
}

#[test]
fn invalid_sources_never_create_an_artifact() {
    let d = tempfile::tempdir().unwrap();
    for (code, exit) in [
        ("let x :=", 3),
        ("from absent import item\nprint(item())", 5),
        (
            r#"let d := {"x": 1}
print(d)"#,
            4,
        ),
    ] {
        fs::write(d.path().join("entry.kujo"), code).unwrap();
        let output = build(d.path());
        assert_eq!(output.status.code(), Some(exit), "{output:?}");
        assert!(!d.path().join("program.kujobc").exists());
    }
}

#[test]
fn transitive_modules_are_sealed_and_use_launch_authority() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("helper.kujo"), "from leaf import answer\nexport answer\n").unwrap();
    fs::write(
        d.path().join("leaf.kujo"),
        r#"write_file("initialized","yes")
export answer := 42"#,
    )
    .unwrap();
    compile(d.path(), "from helper import answer\nprint(answer)");
    assert!(!d.path().join("initialized").exists());
    fs::remove_file(d.path().join("leaf.kujo")).unwrap();
    fs::remove_file(d.path().join("helper.kujo")).unwrap();
    let denied = run(d.path(), &["--untrusted", "program.kujobc"]);
    assert_eq!(denied.status.code(), Some(4), "{denied:?}");
    assert!(!d.path().join("initialized").exists());
    let ok = run(d.path(), &["--allow-fs-write", "program.kujobc"]);
    assert_eq!(ok.stdout, b"42\n", "{ok:?}");
    assert_eq!(fs::read(d.path().join("initialized")).unwrap(), b"yes");
}
