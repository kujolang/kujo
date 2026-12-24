//! The policy controls generated code. Build-time source and destination
//! access are separate. No tests here execute an unsupported source.
#![cfg(feature = "experimental-aot")]

use std::{fs, path::Path, process::Command};

fn build(dir: &Path, source: &str, flags: &[&str], expected: i32) -> String {
    fs::write(dir.join("case.kujo"), source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(dir)
        .args(["native", "case.kujo", "-o", "app"])
        .args(flags)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(expected), "{source} {flags:?}: {output:?}");
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr.is_empty(), expected == 0);
    assert_eq!(dir.join("app").exists(), expected == 0);
    assert_eq!(fs::read_dir(dir).unwrap().count(), if expected == 0 { 2 } else { 1 });
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn trusted_restricted_and_narrow_grants() {
    let profiles: &[(&[&str], bool, bool)] = &[
        (&[], true, true),
        (&["--untrusted"], false, false),
        (&["--allow-stdin"], true, false),
        (&["--allow-stdout"], false, true),
        (&["--untrusted", "--allow-stdin"], true, false),
        (&["--untrusted", "--allow-stdout"], false, true),
        (&["--untrusted", "--allow-stdin", "--allow-stdout"], true, true),
    ];
    for (source, reads, writes) in [
        ("let n := len(\"ok\")", false, false),
        ("let s := read_stdin(4)", true, false),
        ("print(1)", false, true),
        ("print(read_stdin(4))", true, true),
    ] {
        let mut reference = None;
        for &(args, stdin, stdout) in profiles {
            let dir = tempfile::tempdir().unwrap();
            let ok = (!reads || stdin) && (!writes || stdout);
            let msg = build(dir.path(), source, args, if ok { 0 } else { 4 });
            if ok {
                let app = dir.path().join("app");
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    assert_eq!(fs::metadata(&app).unwrap().permissions().mode() & 0o7777, 0o700);
                }
                let bytes = fs::read(app).unwrap();
                assert_eq!(&bytes, reference.get_or_insert_with(|| bytes.clone()));
            } else {
                let missing = if reads && !stdin { "stdin" } else { "stdout" };
                assert!(msg.contains(&format!("native capability denied: {missing}")), "{msg}");
            }
        }
    }
}

#[test]
fn denial_precedes_optimization_and_publication() {
    for source in [
        "if false { print(\"PRIVATE_MARKER\") }",
        "func f() { print(\"PRIVATE_MARKER\") } f()",
        "let text := read_stdin(8)\nprint(\"PRIVATE_MARKER\")",
        "func f() {return 1 print(\"PRIVATE_MARKER\")} f()",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let msg = build(dir.path(), source, &["--allow-stdin"], 4);
        assert!(msg.contains("capability denied: stdout"), "{msg}");
        assert!(!msg.contains("PRIVATE_MARKER"));
    }
}

#[test]
fn library_names_never_grant_library_authority() {
    let denied = [
        "func write_all(x) { syscall(1,1,x,1) } write_all(1)",
        "func print_text(x) { return pointer(x) } print_text(\"hi\")",
        "func input_text(n) { return buffer(n) } input_text(1)",
        "let callback := syscall\ncallback(1,1,0,1)",
        "func call(cb) {return cb(0)} call(load8)",
        "let syscall := 1\nsyscall(1,1,1,1)",
        "from io import syscall\nsyscall(1,1,1,1)",
        "import io\nio.load8(0)",
        "store8(0, 1)",
        "load32(0)",
        "slice(0, 1)",
        "terminate(0)",
        "write_file(\"sentinel\", \"x\")",
        "read_file(\"case.kujo\")",
        "http_listen(\"127.0.0.1\", 8080)",
        "tcp_listen(\"127.0.0.1\", 8080)",
    ];
    for flags in [&[][..], &["--untrusted", "--allow-stdin", "--allow-stdout"]] {
        for source in denied {
            let dir = tempfile::tempdir().unwrap();
            let msg = build(dir.path(), source, flags, 4);
            assert!(msg.contains("case.kujo:"), "{msg}");
        }
    }
    for flag in [
        "--allow-net-server",
        "--allow-net",
        "--allow-fs-read",
        "--allow-fs-write",
        "--allow-process-exec",
        "--allow-all",
    ] {
        let dir = tempfile::tempdir().unwrap();
        build(dir.path(), "print(1)", &[flag], 2);
    }
}

#[test]
fn batch_and_table_dispatch_preserve_native_grants() {
    let src = "func echo(n) { print(n)\nreturn n }\nlet f := [echo][0]\nlet n := f(3)";
    for flags in [&["--batch", "--untrusted"][..], &["--batch", "--allow-stdin"]] {
        let dir = tempfile::tempdir().unwrap();
        build(dir.path(), src, flags, 4);
        let dir = tempfile::tempdir().unwrap();
        let msg = build(dir.path(), "if false { print(42) }", flags, 4);
        assert!(msg.contains("capability denied: stdout"));
    }
    let dir = tempfile::tempdir().unwrap();
    build(dir.path(), src, &["--batch", "--allow-stdout"], 0);
    let dir = tempfile::tempdir().unwrap();
    let msg = build(dir.path(), "print(read_stdin(8))", &["--batch", "--allow-stdout"], 4);
    assert!(msg.contains("capability denied: stdin"));
    let dir = tempfile::tempdir().unwrap();
    build(dir.path(), "let n := len(args())", &["--batch", "--untrusted"], 0);
}
