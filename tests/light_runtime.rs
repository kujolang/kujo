use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
const LIGHT: &str = env!("CARGO_BIN_EXE_kujo-light");
const FULL: &str = env!("CARGO_BIN_EXE_kujo-bytecode");
fn build(dir: &Path, body: &str) {
    fs::write(dir.join("test.kujo"), body).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(dir)
        .args(["build-bytecode", "test.kujo", "-o", "test.kujobc"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
}
fn run(dir: &Path, light: bool, flags: &[&str]) -> Output {
    let mut cmd = Command::new(if light { LIGHT } else { FULL });
    if light {
        cmd.arg("run-bytecode");
    }
    cmd.current_dir(dir)
        .env_remove("KUJO_EAGER_RUNTIME")
        .args(flags)
        .args(["test.kujobc", "--", "42"])
        .output()
        .unwrap()
}

#[test]
fn isolated_pure_jobs_and_missing_companion() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    let binary = dir.join(format!("isolated{}", std::env::consts::EXE_SUFFIX));
    fs::copy(LIGHT, &binary).unwrap();
    build(dir, "func twice(x) { return x * 2 }\nprint(twice(parse_int(args()[0])))");
    let out = Command::new(&binary)
        .current_dir(dir)
        .env_remove("KUJO_EAGER_RUNTIME")
        .args(["run-bytecode", "test.kujobc", "--", "21"])
        .output()
        .unwrap();
    assert_eq!(out.stdout, b"42\n", "{out:?}");
    let out = Command::new(&binary)
        .current_dir(dir)
        .env("KUJO_EAGER_RUNTIME", "1")
        .args(["run-bytecode", "test.kujobc"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(5));
    assert!(out.stdout.is_empty());
}

#[test]
fn no_replayed_output_or_effects_on_miss() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    build(
        dir,
        r#"print(1)
append_file("out","x")
append_file("out","y")
print(2)"#,
    );
    let denied = run(dir, true, &["--untrusted"]);
    assert_eq!(denied.status.code(), Some(4));
    assert!(!dir.join("out").exists());
    let ok = run(dir, true, &[]);
    assert_eq!(ok.stdout, b"1\n2\n", "{ok:?}");
    assert_eq!(fs::read(dir.join("out")).unwrap(), b"xy");
}

#[test]
fn fallback_preserves_diagnostics_and_arithmetic() {
    for code in [
        "print(3)\nprint(1 / 0)",
        "print(9223372036854775807 + parse_int(args()[0]))",
        "print(1)\nprint(read_file(\"absent\"))",
        "print(parse_json(\"[42]\")[0])",
        "func f(x) { mut y := x\ny[0] = 3\nreturn y[0] }\nlet a := [1]\nprint(f(a))\nprint(a[0])",
        "let f := len\nprint(f([1,2]))",
        "print(1)\nprint(unknown_name)",
    ] {
        let d = tempfile::tempdir().unwrap();
        build(d.path(), code);
        let eager = run(d.path(), false, &[]);
        let light = run(d.path(), true, &[]);
        assert_eq!(
            (light.status, light.stdout, light.stderr),
            (eager.status, eager.stdout, eager.stderr),
            "{code}"
        );
    }
}

#[test]
fn parallel_first_use_and_failure_are_independent() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    build(
        dir,
        r#"print(parse_json("[3]")[0])
print(parse_json("[4]")[0])"#,
    );
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| {
                let result = run(dir, true, &[]);
                assert_eq!(result.stdout, b"3\n4\n", "{result:?}");
            });
        }
    });
    fs::write(dir.join("test.kujobc"), b"bad").unwrap();
    assert_eq!(run(dir, true, &[]).status.code(), Some(4));
}

#[test]
fn source_cache_and_eager_switch() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    fs::write(dir.join("test.kujo"), "print(42)").unwrap();
    let cache = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(cache.path(), fs::Permissions::from_mode(0o700)).unwrap();
    }
    for eager in [true, false] {
        let mut cmd = Command::new(LIGHT);
        cmd.env_remove("KUJO_EAGER_RUNTIME");
        if eager {
            cmd.env("KUJO_EAGER_RUNTIME", "1");
        }
        let out = cmd
            .current_dir(dir)
            .env("KUJO_BYTECODE_CACHE", cache.path())
            .args(["run", "test.kujo"])
            .output()
            .unwrap();
        assert_eq!(out.stdout, b"42\n", "{out:?}");
    }
}

#[test]
fn first_json_projection_does_not_need_a_companion() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    let binary = dir.join(format!("isolated{}", std::env::consts::EXE_SUFFIX));
    fs::copy(LIGHT, &binary).unwrap();
    build(dir, r#"print(parse_json("{\"x\":42}")["x"])"#);
    let out = Command::new(binary)
        .current_dir(dir)
        .env_remove("KUJO_EAGER_RUNTIME")
        .args(["run-bytecode", "test.kujobc"])
        .output()
        .unwrap();
    assert_eq!(out.stdout, b"42\n", "{out:?}");
}

#[test]
fn aliases_and_import_overrides_are_private() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    fs::write(dir.join("first.kujo"), "let len := 7\nexport func value() { return len }").unwrap();
    fs::write(dir.join("second.kujo"), "export func count() { return len([1,2]) }").unwrap();
    build(dir, "from first import value\nfrom second import count\nprint(value())\nprint(count())");
    for eager in [true, false] {
        let mut cmd = Command::new(LIGHT);
        cmd.env_remove("KUJO_EAGER_RUNTIME");
        if eager {
            cmd.env("KUJO_EAGER_RUNTIME", "1");
        }
        let out = cmd
            .current_dir(dir)
            .args(["run-bytecode", "--untrusted", "test.kujobc"])
            .output()
            .unwrap();
        assert_eq!(out.stdout, b"7\n2\n", "{out:?}");
    }
}

#[test]
fn local_updates_keep_branch_and_overflow_semantics() {
    for code in [
        "func f(n) { mut x := 0\nmut y := 0\nwhile x < n { y = x\nx += 1 }\nreturn y }\nprint(f(0))\nprint(f(25))",
        "func next(x) { mut y := x\ny += 1\nreturn y }\nprint(next(9223372036854775807))",
        "func f(a) { mut x := 0\nmut i := 0\nlet n := len(a)\nwhile i < n { x = a[i] - x\ni += 1 }\nreturn x }\nprint(f([3,4,5]))",
    ]{
        let d=tempfile::tempdir().unwrap();
        build(d.path(),code);
        let a=run(d.path(),false,&[]);
        let b=run(d.path(),true,&[]);
        assert_eq!((a.status,a.stdout,a.stderr),(b.status,b.stdout,b.stderr),"{code}");
    }
}

#[test]
fn register_loops_and_private_vectors_match_both_runtimes() {
    for (code, valid) in [
        ("func step(n) { mut i := 1\nmut x := 0\nwhile i <= n { x = (x + 13) % i\ni += 1 }\nreturn x }\nprint(step(1001))\nprint(step(6))",true),
        ("func count(b) { mut i := 0\nmut n := 0\nwhile i < len(b) && b[i] != 32 { n += b[i]\ni += 1 }\nreturn n }\nprint(count(utf8_encode(\"ab cd\")))\nprint(count(utf8_encode(\"\")))",true),
        ("func make(n) { mut a := []\nmut i := 0\nwhile i < n { a = push(a,i)\ni += 1 }\nreturn a }\nfunc f(k) { mut v := make(k)\nv[0] = k\nreturn v[0]+v[k-1] }\nprint(f(15))\nprint(f(2))",true),
        ("func f(x) { mut a := [x]\nlet b := a\na[0] = 8\nreturn b[0] }\nprint(f(1))",true),
        ("func f(x) { func g(y) { return x+y }\nreturn g(5) }\nprint(f(9))",true),
        ("func f(x) { return x+1 }\nprint(f(1))\nprint(f(9223372036854775807))",false),
        ("func f(x) { mut a := []\nreturn a[x] }\nprint(f(0))",false),
        ("func f(b) { return b[3] }\nprint(f(utf8_encode(\"ab\")))",false),
        ("func f(x) { return 5 % x }\nprint(f(2))\nprint(f(0))",false),
    ] {
        let d=tempfile::tempdir().unwrap();
        let dir=d.path();
        build(dir,code);
        let light=run(dir,true,&[]);
        let full=run(dir,false,&[]);
        assert_eq!((&light.status,&light.stdout,&light.stderr),(&full.status,&full.stdout,&full.stderr),"{code}");
        assert_eq!(light.status.success(),valid,"{code}: {light:?}");
        for runtime in [vec!["run","test.kujo"],vec!["run","--interpreter","test.kujo"]]{
            let output=Command::new(env!("CARGO_BIN_EXE_kujo")).current_dir(dir).args(runtime).output().unwrap();
            assert_eq!(output.status.success(),valid,"{code}: {output:?}");
            assert_eq!(output.stdout,light.stdout,"{code}");
        }
    }
}
