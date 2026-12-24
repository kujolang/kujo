#![cfg(feature = "runtime-network")]

use std::process::Command;

#[test]
fn preview_is_opt_in_and_script_arguments_still_work() {
    let dir = tempfile::tempdir().unwrap();
    let help = Command::new(env!("CARGO_BIN_EXE_kujo")).arg("--help").output().unwrap();
    assert!(help.status.success());
    assert_eq!(
        String::from_utf8_lossy(&help.stdout)
            .lines()
            .any(|l| l.split_whitespace().next() == Some("native")),
        cfg!(feature = "experimental-aot")
    );
    std::fs::write(dir.path().join("example.kujo"), "print(42)").unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(dir.path())
        .args(["run", "example.kujo", "--", "native"])
        .output()
        .unwrap();
    assert!(run.status.success(), "{run:?}");
    assert_eq!(run.stdout, b"42\n");
}

#[cfg(feature = "experimental-aot")]
mod preview {
    use super::Command;
    use std::{fs, path::Path};

    fn compile(dir: &Path, source: &str, output: &str, code: i32) -> String {
        fs::write(dir.join("input.kujo"), source).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(dir)
            .env("PATH", dir)
            .args(["native", "input.kujo", "-o", output])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(code), "{result:?}");
        assert!(result.stdout.is_empty());
        assert_eq!(result.stderr.is_empty(), code == 0, "{source}: {result:?}");
        String::from_utf8(result.stderr).unwrap()
    }

    #[test]
    fn rejects_effects_and_unsupported_constructs_before_publication() {
        let d = tempfile::tempdir().unwrap();
        for expr in [
            "syscall(60, 0)",
            "print(load8(1))",
            "print(pointer(\"abc\"))",
            "write_file(\"sentinel\", \"bad\")",
            "http_listen(\"127.0.0.1\", 8080)",
            "read_stdin(65537)",
            "read_stdin(0)",
            "print([1])",
            "print(1 + true)",
            "func recurse(n) { return recurse(n) }\nprint(recurse(1))",
            "let x := 1\nx = 2",
            "print(missing)",
            "if true { read_stdin(1) }",
            "func unused() { print(1) }",
            "print(2 / 1)",
            "if 1 { print(1) }",
            "print(\"a\" + \"b\")",
            "let max := 4\nprint(read_stdin(max))",
            "func capture() { return external }\nlet external := 3\nprint(capture())",
        ] {
            let message = compile(d.path(), expr, "out", 4);
            assert!(message.contains("input.kujo:"), "{message}");
            assert!(!d.path().join("out").exists());
            assert!(!d.path().join("sentinel").exists());
        }
        assert!(compile(d.path(), "print(1)\nprint(missing)", "out", 4).contains("input.kujo:2:1"));
        compile(d.path(), "func (", "out", 3);
        compile(d.path(), &" ".repeat(1_048_577), "out", 3);
        let limit = compile(d.path(), &"read_stdin(65536)\n".repeat(4), "out", 4);
        assert!(limit.contains("stack buffer limit"), "{limit}");
        let invalid = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(d.path())
            .args(["native", "input.kujo", "--target", "macos", "-o", "out"])
            .output()
            .unwrap();
        assert_eq!(invalid.status.code(), Some(2));
        assert!(!d.path().join("out").exists());
    }

    #[test]
    fn native_compilation_never_resolves_modules_or_packages() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path();
        for name in ["kujo.toml", "kujo.lock", "dependency.kujo"] {
            fs::write(dir.join(name), "print(42)").unwrap();
        }
        for form in [
            "import dependency",
            "from dependency import value",
            "from src.util import value",
            "export func identity(x) { return x }",
        ] {
            let message = compile(dir, form, "out", 4);
            assert!(message.contains("excludes imports and exports"), "{form}: {message}");
            assert!(!dir.join("out").exists());
        }
        for name in [".", "kujo.toml", "kujo.lock"] {
            let result = Command::new(env!("CARGO_BIN_EXE_kujo"))
                .current_dir(dir)
                .args(["native", name, "-o", "out"])
                .output()
                .unwrap();
            assert_eq!(result.status.code(), Some(4), "{result:?}");
            assert!(String::from_utf8_lossy(&result.stderr).contains("package input"));
            assert!(result.stdout.is_empty());
            assert!(!dir.join("out").exists());
        }
        // Ambient package metadata is irrelevant to a standalone source.
        compile(dir, "print(1)", "out", 0);
        for name in ["kujo.toml", "kujo.lock", "dependency.kujo"] {
            assert_eq!(fs::read(dir.join(name)).unwrap(), b"print(42)");
        }
    }

    #[test]
    fn rejected_families_parse_but_never_publish() {
        let d = tempfile::tempdir().unwrap();
        let cases = [
            ("array", "let a := [1, 2]"),
            ("dictionary", r#"let d := {"key": 1}"#),
            ("allocation", "let a := buffer(8)"),
            ("owned text", r#"print("a" + "b")"#),
            ("closure", "let f := func(x) { return x }\nprint(f(1))"),
            ("recursion", "func a() {return b()} func b() {return a()} a()"),
            ("float", "print(1.5)"),
            ("exception", "try { throw(1) } except err { print(err) }"),
            ("async", "async func f() { return 1 } f()"),
            ("generator", "func* gen() { yield 7 } gen()"),
            ("dynamic", "print(null)"),
            ("let", "let x := 1\nx = 2"),
            ("const", "const x := 1\nx = 2"),
            ("type change", "mut x := 1\nif true { x = false }"),
            ("arity", "func f(x) {return x} f()"),
            ("capture", "let x := 1\nfunc f() {return x} print(f())"),
            ("returns", "func f(b) {if b {return 1} else {return false}} print(f(true))"),
            ("fallthrough", "func f(b) {if b {return 1}} print(f(false))"),
            ("truthiness", "if 1 {print(1)}"),
            ("implicit binding", "x := 1"),
            ("dynamic callee", "func f() {return 1} let g := f\ng()"),
            ("unreachable effect", "if false { write_file(\"sentinel\", \"bad\") }"),
        ];
        for (family, source) in cases {
            let message = compile(d.path(), source, "out", 4);
            assert!(message.contains("input.kujo:"), "{family}: {message}");
            assert!(!d.path().join("out").exists(), "{family}");
            assert!(!d.path().join("sentinel").exists());
        }
        println!("{} excluded cases rejected before publication", cases.len());
    }

    #[test]
    fn excluded_examples_are_not_counted_as_execution_passes() {
        let dir = tempfile::tempdir().unwrap();
        // Companion to the five admitted examples in native_subset.rs.
        let excluded = [
            "await_test",
            "decode_uri_component",
            "minimal_async",
            "scoping_simple",
            "test_if_assign",
            "test_if_else",
            "test_print",
            "test_simple_func",
            "try_throw",
            "vm_func_test",
            "vm_print_correct",
            "vm_print_noargs",
            "vm_print_test",
            "vm_print_test2",
            "vm_ultra_simple",
        ];
        for name in excluded {
            let source = fs::read_to_string(format!("examples/{name}.kujo")).unwrap();
            let message = compile(dir.path(), &source, "out", 4);
            assert!(message.contains("input.kujo:"), "{name}: {message}");
            assert!(!dir.path().join("out").exists());
        }
        println!("Unsupported examples: {}. Skipped examples: 0.", excluded.len());
    }

    #[test]
    fn output_conflicts_are_non_destructive() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        fs::write(path.join("existing"), b"keep").unwrap();
        fs::hard_link(path.join("existing"), path.join("alias")).unwrap();
        for name in ["existing", "alias", "missing/out", "."] {
            compile(path, "print(42)", name, 5);
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("absent", path.join("link")).unwrap();
            compile(path, "print(42)", "link", 5);
            assert!(path.join("link").is_symlink());
            assert!(!path.join("absent").exists());
        }
        assert_eq!(fs::read(path.join("existing")).unwrap(), b"keep");
    }

    #[test]
    fn deterministic_freestanding_elf() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        compile(dir, "print(42)", "one", 0);
        compile(
            dir,
            r#"
            const limit := 3
            mut n := 0
            while true {
                n = n + 1
                if n == limit { break }
            }
            if !(n < limit) { let n := 42 print(n) }
            print(n)
        "#,
            "scope",
            0,
        );
        compile(dir, "print(42)", "two", 0);
        compile(dir, "print(\"other\")", "one", 5);
        let bytes = fs::read(dir.join("one")).unwrap();
        assert_eq!(bytes, fs::read(dir.join("two")).unwrap());
        assert!(bytes.len() < 1024);
        assert_eq!(&bytes[..7], b"\x7fELF\x02\x01\x01");
        assert_eq!(&bytes[16..20], &[2, 0, 62, 0]); // ET_EXEC, EM_X86_64
        assert_eq!(&bytes[56..58], &[2, 0]); // LOAD and GNU_STACK
        assert_eq!(&bytes[64..72], &[1, 0, 0, 0, 5, 0, 0, 0]); // PT_LOAD, R-X
        assert_eq!(&bytes[96..104], &(bytes.len() as u64).to_le_bytes());
        compile(dir, include_str!("fixtures/native/input.kujo"), "input", 0);
        compile(dir, include_str!("fixtures/native/pressure.kujo"), "pressure", 0);
        compile(dir, "print(9223372036854775807 + 1)", "overflow", 0);
        let input = fs::read(dir.join("input")).unwrap();
        assert!(!input.windows(5).any(|w| w == b"HTTP/"));
        compile(dir, "print(\"hello\")", "hello", 0);
        #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
        {
            use std::{io::Write, process::Stdio};
            assert_eq!(Command::new(dir.join("overflow")).status().unwrap().code(), Some(4));
            let pressure =
                Command::new(dir.join("pressure")).stdin(Stdio::null()).output().unwrap();
            assert!(pressure.status.success());
            assert_eq!(
                pressure.stdout,
                b"91\n171\n12\ntrue\ntrue\ntrue\n-9223372036854775808\n9223372036854775807\nx\n"
            );
            assert_eq!(Command::new(dir.join("hello")).output().unwrap().stdout, b"hello\n");
            assert_eq!(Command::new(dir.join("scope")).output().unwrap().stdout, b"42\n3\n");
            for data in [vec![255], vec![b'x'; 257]] {
                let mut child = Command::new(dir.join("input"))
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .unwrap();
                child.stdin.take().unwrap().write_all(&data).unwrap();
                let output = child.wait_with_output().unwrap();
                assert_eq!(output.status.code(), Some(4));
                assert!(output.stdout.is_empty());
            }
            for (data, expected) in [("café", "26\n"), ("skip", "skipped\n"), ("abc", "10\n")] {
                let mut child = Command::new(dir.join("input"))
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .unwrap();
                child.stdin.take().unwrap().write_all(data.as_bytes()).unwrap();
                let output = child.wait_with_output().unwrap();
                assert!(output.status.success());
                assert_eq!(output.stdout, expected.as_bytes());
            }
        }
    }
}

#[cfg(feature = "experimental-aot")]
#[test]
fn layout_statistics_follow_publication_and_match_the_elf() {
    use std::fs;
    let dir = tempfile::tempdir().unwrap();
    let build = || {
        Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(dir.path())
            .args(["native", "case.kujo", "--stats", "-o", "program"])
            .output()
            .unwrap()
    };
    fs::write(dir.path().join("case.kujo"), include_str!("../benchmarks/aot-preview/spills.kujo"))
        .unwrap();
    let result = build();
    assert!(result.status.success(), "{result:?}");
    assert!(result.stderr.is_empty());
    let text = String::from_utf8(result.stdout).unwrap();
    let fields: Vec<_> = text.split_whitespace().map(|s| s.split_once('=').unwrap()).collect();
    assert_eq!(
        fields.iter().map(|f| f.0).collect::<Vec<_>>(),
        ["header_bytes", "code_bytes", "literal_bytes", "total_bytes", "spill_bytes"]
    );
    let values: Vec<usize> = fields.iter().map(|f| f.1.parse().unwrap()).collect();
    let bytes = fs::read(dir.path().join("program")).unwrap();
    assert_eq!(values[0], 176);
    assert_eq!(values[0] + values[1] + values[2], bytes.len());
    assert_eq!(values[3], bytes.len());
    assert!(values[1] > 0 && values[2] > 0 && values[4] > 0);
    let conflict = build();
    assert_eq!(conflict.status.code(), Some(5));
    assert!(conflict.stdout.is_empty());
    assert_eq!(bytes, fs::read(dir.path().join("program")).unwrap());
}
