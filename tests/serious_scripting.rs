use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn cli(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kujo")).args(args).current_dir(dir).output().unwrap()
}

#[test]
fn check_and_editor_compatibility_controls() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    for (param, arg, expected, warn) in [
        ("count: int", "\"three\"", "three", true),
        ("count: int", "3", "3", false),
        ("count", "\"three\"", "three", false),
    ] {
        fs::write(
            dir.join("copies.kujo"),
            format!("func copies({param}) -> int {{ return count }}\nprint(copies({arg}))"),
        )
        .unwrap();
        for flags in [
            &["check", "copies.kujo"][..],
            &["check", "--quiet", "copies.kujo"],
            &["check", "copies.kujo", "--json"],
        ] {
            let out = cli(dir, flags);
            assert!(out.status.success(), "{out:?}");
            if flags.contains(&"--json") {
                let body: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
                assert_eq!(body["status"], "ok");
                assert_eq!(body.as_object().unwrap().len(), 5);
            }
        }
        let out = cli(dir, &["run", "copies.kujo", "--untrusted"]);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), expected);
        let out = cli(dir, &["lsp-diagnostics", "copies.kujo", "--json"]);
        let diagnostics: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(diagnostics.len(), usize::from(warn));
        if warn {
            assert_eq!(diagnostics[0]["code"], "KUJOLSP002");
            assert_eq!(diagnostics[0]["severity"], "warning");
            assert_eq!(diagnostics[0]["line"], 2);
            assert_eq!(diagnostics[0]["column"], 7);
        }
    }
}

#[test]
fn strict_uses_editor_diagnostics_and_never_runs_the_script() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    fs::write(dir.join("helper.kujo"), "export func copies(count: int) -> int { return count }")
        .unwrap();
    for body in [
        "from helper import copies\nprint(copies(\"three\"))",
        "mut n: int := 1\nn = \"bad\"",
        "func count() -> int { return \"bad\" }",
        "let n: int := \"bad\"",
    ] {
        fs::write(dir.join("main.kujo"), format!("write_file(\"unexpected\", \"ran\")\n{body}"))
            .unwrap();
        let out = cli(dir, &["check", "--strict", "main.kujo", "--json"]);
        assert_eq!(out.status.code(), Some(4), "{body}: {out:?}");
        assert!(out.stdout.is_empty());
        let strict: Vec<serde_json::Value> = serde_json::from_slice(&out.stderr).unwrap();
        let editor = cli(dir, &["lsp-diagnostics", "main.kujo", "--json"]);
        let warnings: Vec<serde_json::Value> = serde_json::from_slice(&editor.stdout).unwrap();
        assert_eq!(strict.len(), 1, "{strict:?}");
        assert_eq!(strict[0]["file"], "main.kujo");
        assert_eq!(strict[0]["severity"], "error");
        for key in ["line", "column", "code", "message"] {
            assert_eq!(strict[0][key], warnings[0][key]);
        }
        assert!(!dir.join("unexpected").exists());
    }
    for body in [
        "from helper import copies\nprint(copies(3))",
        "func collect(x) { return [...x] }",
        "func copy(x) { return {...x} }",
        "print(1 == true)",
        "from optional_module import dynamic\nprint(dynamic(3))",
        "let n: int := 1\nif true { let n := \"x\" }\nprint(n)",
        "func identity(x) { return x }\nprint(identity(\"ok\"))",
    ] {
        fs::write(dir.join("main.kujo"), body).unwrap();
        let out = cli(dir, &["check", "main.kujo", "--strict", "--quiet"]);
        assert!(out.status.success(), "{body}: {out:?}");
        assert!(out.stdout.is_empty());
    }
}
