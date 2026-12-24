#![cfg(feature = "experimental-aot")]

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn compile(root: &Path, src: &str, name: &str) -> Output {
    fs::write(root.join("app.kujo"), src).unwrap();
    Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(root)
        .env("PATH", root)
        .args(["native", "--batch", "app.kujo", "-o", name])
        .output()
        .unwrap()
}

#[test]
fn rejects_unsupported_effects_and_aliases_without_publishing() {
    let d = tempfile::tempdir().unwrap();
    for src in [
        "write_file(\"bad\",\"x\")",
        "print(execute(\"echo hi\"))",
        "print(http_get(\"http://example.invalid\"))",
        "print(load8(0))",
        "print(argument_text(1))",
        "import missing",
        "mut a := []\nlet b := a\na = push(a,1)",
        "let a := []\na[0] = 1",
        "func f(a) { return f(a) }\nprint(f(1))",
        "func a(x) { return read_file(x) }\nlet f := [a][0]\nprint(f(2))",
        "func f(x) { return x }\nlet a := [f,3]\nprint(1)",
    ] {
        let out = compile(d.path(), src, "program");
        assert!(!out.status.success(), "{src}");
        assert!(out.stdout.is_empty() && !out.stderr.is_empty(), "{out:?}");
        assert!(!d.path().join("program").exists());
        assert!(!d.path().join("bad").exists());
    }
}

const ROUTER: &str = r#"
func scale(n) { return n * 3 }
func sum(b) {
    mut i := 0
    mut total := 0
    while i < len(b) && b[i] != 32 {
        total += b[i]
        i += 1
    }
    return total
}
let argv := args()
let index := parse_int(argv[0])
let selected := [sum,scale][index]
if contains([1,3],index) {
    print(selected(parse_int(argv[1])))
} else {
    print(selected(utf8_encode(argv[1])))
}
"#;

#[test]
fn deterministic_batch_executable() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["first", "second"] {
        let out = compile(dir.path(), ROUTER, name);
        assert!(out.status.success(), "{out:?}");
        assert!(out.stdout.is_empty() && out.stderr.is_empty());
    }
    assert_eq!(
        fs::read(dir.path().join("first")).unwrap(),
        fs::read(dir.path().join("second")).unwrap()
    );
    assert!(!compile(dir.path(), ROUTER, "first").status.success());
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn native_and_vm_agree_on_runtime_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let check = |src: &str, cases: &[&[&str]]| {
        let out = compile(dir.path(), src, "app");
        assert!(out.status.success(), "{src}: {out:?}");
        for argv in cases {
            let vm = Command::new(env!("CARGO_BIN_EXE_kujo"))
                .current_dir(dir.path())
                .args(["run", "--untrusted", "app.kujo", "--"])
                .args(*argv)
                .output()
                .unwrap();
            let machine = Command::new(dir.path().join("app")).args(*argv).output().unwrap();
            assert_eq!(
                (&vm.stdout, vm.status.code()),
                (&machine.stdout, machine.status.code()),
                "{src} {argv:?}: {vm:?}, {machine:?}"
            );
            assert!(machine.stderr.is_empty());
        }
        fs::remove_file(dir.path().join("app")).unwrap();
    };
    check(
        ROUTER,
        &[
            &["0", ""],
            &["0", "café"],
            &["0", "abc def"],
            &["1", "-14"],
            &["1", "\u{2003}+17\t"],
            &["2", "a"],
        ],
    );
    check(
        "let n := parse_int(args()[0])\nlet d := parse_int(args()[1])\nprint(n/d)\nprint(n%d)",
        &[
            &["-17", "5"],
            &["17", "-5"],
            &["-9223372036854775808", "1"],
            &["1", "0"],
            &["-9223372036854775808", "-1"],
        ],
    );
    check("mut a := []\nmut i := 0\nwhile i < 12 { a = push(a,i*i)\ni += 1 }\na[2] = a[3]+5\nprint(a[parse_int(args()[0])])",
          &[&["2"],&["11"],&["12"]]);
    check(
        r#"
        let args_in := args()
        mut a := parse_int(args_in[0])
        let b := parse_int(args_in[1])
        mut values := []
        values = push(values, b)
        if values[0] + 1 < a { a = values[0] + 1 }
        print(a)
        if a < b { a = b }
        if b != a { a += 1 }
        print(a)
    "#,
        &[&["6", "2"], &["-8", "-4"], &["9223372036854775807", "1"], &["0", "9223372036854775807"]],
    );
    check(
        "mut x := 9223372036854775807\nif args()[0] == \"yes\" { x += 1 }\nprint(x)",
        &[&["yes"], &["no"]],
    );
    check(
        "func noisy() { print(7)\nreturn 1 }\nmut n := 2\nif noisy() < n { n = noisy() }\nprint(n)",
        &[&["0"]],
    );
    // First iteration, carried neighbor, empty loop, negative first read
    // and a failing later store. The stride-two loop must not forward.
    let prefix = r#"
        mut a := []
        a = push(a, 4)
        a = push(a, 7)
        a = push(a, 1)
        a = push(a, 2)
        mut j := parse_int(args()[0])
        let end := parse_int(args()[1])
        while j < end {
            a[j] = a[j-1] + 3
            j += 1
        }
        print(a[1])
        print(a[3])
    "#;
    check(
        "mut a := []\na = push(a, 7)\na[-1] = 8\nprint(a[-1])\nprint(utf8_encode(args()[0])[-1])",
        &[&["z"], &["é"]],
    );
    check(
        prefix,
        &[
            &["1", "4"],
            &["0", "0"],
            &["0", "1"],
            &["1", "2"],
            &["1", "5"],
            &["-4", "0"],
            &["-2", "3"],
        ],
    );
    check(&prefix.replace("j += 1", "j += 2"), &[&["1", "4"]]);
    check(&prefix.replace("a[j] =", "a[0] = j\na[j] ="), &[&["1", "4"]]);
    check("print(41)\nprint(parse_int(args()[0])+1)", &[&["0"], &["9223372036854775807"]]);
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn bounded_failures_return_runtime_status() {
    for (source, arg) in [
        ("print(parse_int(args()[0]))", "9223372036854775808"),
        ("print(parse_int(args()[0]))", "-"),
        ("print(args()[1])", "x"),
        ("mut a := []\nmut i := 0\nwhile i < 1025 { a = push(a,i)\ni += 1 }", "x"),
        ("mut a := []\na = push(a, 7)\na[parse_int(args()[0])] = 9", "-2"),
        ("let unused := utf8_encode(args()[0])[3]", "abc"),
        ("print(utf8_encode(args()[0])[1])", "a"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let out = compile(dir.path(), source, "app");
        assert!(out.status.success(), "{out:?}");
        let out = Command::new(dir.path().join("app")).arg(arg).output().unwrap();
        assert_eq!(out.status.code(), Some(4), "{source} {out:?}");
        assert!(out.stdout.is_empty());
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn batch_output_crosses_pages_and_flushes_before_traps() {
    let dir = tempfile::tempdir().unwrap();
    let text = "x".repeat(5000);
    let src = format!("mut i := 0\nwhile i < 3000 {{ print(i)\ni += 1 }}\nprint(\"{text}\")\nprint(23)\nprint(args()[0])");
    let out = compile(dir.path(), &src, "app");
    assert!(out.status.success(), "{out:?}");
    let out = Command::new(dir.path().join("app")).output().unwrap();
    let mut expected: String = (0..3000).map(|i| format!("{i}\n")).collect();
    expected.push_str(&format!("{text}\n23\n"));
    assert_eq!(out.status.code(), Some(4));
    assert_eq!(out.stdout, expected.as_bytes());
}
