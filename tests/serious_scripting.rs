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

#[test]
fn process_fields_are_shared_by_checker_hover_and_completion() {
    use kujo::{lsp_completion, lsp_diagnostics, lsp_hover};
    for call in ["spawn_process([\"kujo\"])", "execute_status(\"kujo\", {})"] {
        let prefix = format!("let p := {call}\n");
        let items = lsp_completion::complete(&format!("{prefix}p.success"), 2, 3);
        assert_eq!(items.len(), 8, "{items:?}");
        for (name, ty) in [
            ("success", "bool"),
            ("cancelled", "bool"),
            ("timed_out", "bool"),
            ("stdout_truncated", "bool"),
            ("stderr_truncated", "bool"),
            ("stdout", "string"),
            ("stderr", "string"),
            ("exitcode", "int"),
        ] {
            let source = format!("{prefix}p.{name}");
            let item = items.iter().find(|item| item.label == name).unwrap();
            let hover = lsp_hover::hover(&source, 2, 4).unwrap();
            assert_eq!(Some(&hover.detail), item.detail.as_ref());
            let good = format!("{prefix}let x: {ty} := p.{name}");
            assert!(lsp_diagnostics::diagnose(&good).is_empty(), "{good}");
            let wrong = if ty == "bool" { "int" } else { "bool" };
            assert!(!lsp_diagnostics::diagnose(&format!("{prefix}let x: {wrong} := p.{name}"))
                .is_empty());
        }
        let errors = lsp_diagnostics::diagnose(&format!("{prefix}print(p.sucess)"));
        assert_eq!(errors[0].line, 2);
        assert!(errors[0].message.contains("sucess"));
    }
    for good in [
        "let t: string := pipe_commands([[\"kujo\"]], {})",
        "spawn_process([\"kujo\"], {})",
        "execute_status(\"kujo\")",
        "let n: int := ai_count_tokens(\"test\")",
    ] {
        assert!(lsp_diagnostics::diagnose(good).is_empty(), "{good}");
    }
    for bad in [
        "spawn_process()",
        "spawn_process(\"kujo\")",
        "pipe_commands([\"kujo\"])",
        "execute_status(1)",
        "let n: int := pipe_commands([[\"kujo\"]])",
    ] {
        assert!(!lsp_diagnostics::diagnose(bad).is_empty(), "{bad}");
    }
}

fn page(dir: &Path, query: &str, flags: &[&str]) -> serde_json::Value {
    let out = cli(dir, &[&["api", query, "--json"][..], flags].concat());
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn catalog_pagination_tracks_runtime_names_and_capabilities() {
    use kujo::interpreter::Interpreter;
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let mut expected = Interpreter::get_builtin_names();
    expected.sort_unstable();
    expected.dedup();
    let mut gradual = std::collections::BTreeMap::new();
    for line in include_str!("fixtures/native_gradual.txt").lines().filter(|l| !l.starts_with('#'))
    {
        let mut tokens = line.split_whitespace();
        let class = tokens.next().unwrap();
        for name in tokens {
            assert!(gradual.insert(name, class).is_none());
        }
    }
    let mut seen = Vec::new();
    for offset in (0..expected.len()).step_by(100) {
        let p = page(dir, "", &["--limit", "100", "--offset", &offset.to_string()]);
        assert_eq!(p["schema"], "kujo.api/v1");
        assert_eq!(p["total"], expected.len());
        assert_eq!(p["coverage"]["missing"], 0);
        for item in p["items"].as_array().unwrap() {
            let name = item["name"].as_str().unwrap();
            seen.push(name.to_owned());
            let baseline = gradual.remove(name).unwrap_or("precise");
            assert_eq!(
                item["coverage"], baseline,
                "Inspect registration and update the gradual baseline for {name}"
            );
            assert_eq!(item["canonical"], Interpreter::canonical_native_function_name(name));
            let flags: Vec<_> = Interpreter::native_function_capabilities(name)
                .iter()
                .map(|c| c.allow_flag())
                .collect();
            assert_eq!(item["allow_flags"], serde_json::json!(flags));
            if let Some(arity) = Interpreter::native_function_arity(name) {
                assert_eq!(item["arity"]["min"], arity.min_args);
                assert_eq!(item["arity"]["max"], serde_json::json!(arity.max_args));
            }
        }
    }
    assert_eq!(expected, seen);
    assert!(gradual.is_empty(), "{gradual:?}");
    assert_eq!(page(dir, "substr", &["--exact"])["items"][0]["canonical"], "substring");
    assert_eq!(page(dir, "not_a_builtin", &[])["total"], 0);
    let first = page(dir, "process", &["--limit", "2"]);
    assert_eq!(first, page(dir, "process", &["--limit", "2"]));
    assert_eq!(first["items"].as_array().unwrap().len(), 2);
    for limit in ["0", "101"] {
        assert_eq!(cli(dir, &["api", "--limit", limit]).status.code(), Some(2));
    }
    assert_eq!(
        page(dir, "db_query", &["--exact"])["items"][0]["feature_enabled"],
        cfg!(feature = "runtime-db")
    );
}

#[test]
fn process_discovery_example_checks_and_runs_with_least_permissions() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    for (name, flag) in [
        ("spawn_process", "--allow-process-exec"),
        ("execute_status", "--allow-shell-exec"),
        ("pipe_commands", "--allow-process-exec"),
    ] {
        let p = page(dir, name, &["--exact"]);
        let item = &p["items"][0];
        assert_eq!(item["allow_flags"], serde_json::json!([flag]));
        assert_eq!(item["arity"], serde_json::json!({"min":1,"max":2}));
        if name != "pipe_commands" {
            assert_eq!(item["fields"]["success"], "Bool");
        }
        let source = item["example"].as_str().unwrap();
        let hover = kujo::lsp_hover::hover(source, 1, source.find(name).unwrap() + 2).unwrap();
        assert_eq!(item["signature"], hover.detail);
        fs::write(dir.join("example.kujo"), source).unwrap();
        let checked = cli(dir, &["check", "--strict", "example.kujo"]);
        assert!(checked.status.success(), "{checked:?}");
        for interpreter in [false, true] {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_kujo"));
            cmd.current_dir(dir).args(["run", "example.kujo", "--untrusted"]);
            if interpreter {
                cmd.arg("--interpreter");
            }
            let denied = cmd.output().unwrap();
            assert!(!denied.status.success(), "{denied:?}");
            assert!(
                String::from_utf8_lossy(&denied.stderr).contains("Capability denied"),
                "{denied:?}"
            );
            let bin = Path::new(env!("CARGO_BIN_EXE_kujo")).parent().unwrap();
            let path = std::env::var_os("PATH").unwrap_or_default();
            let paths = std::env::join_paths(
                std::iter::once(bin.to_path_buf()).chain(std::env::split_paths(&path)),
            )
            .unwrap();
            let ok = cmd.env("PATH", paths).arg(flag).output().unwrap();
            assert!(ok.status.success(), "{ok:?}");
            let text = String::from_utf8(ok.stdout).unwrap();
            assert!(
                text.contains(if name == "pipe_commands" { "kujo " } else { "true" }),
                "{text}"
            );
        }
    }
}

#[test]
fn gradual_families_and_additive_catalog_fields() {
    let tmp = tempfile::tempdir().unwrap();
    for (name, result) in [
        ("read_file", "String"),
        ("json_schema_validate", "Dict<String, Any>"),
        ("http_request", "Result<Any, String>"),
        ("db_query", "Any"),
        ("ai_count_tokens", "Int"),
    ] {
        let mut p = page(tmp.path(), name, &["--exact"]);
        p["items"][0]["future"] = serde_json::json!(true);
        let result_for_v1 =
            |page: &serde_json::Value| page["items"][0]["result_type"].as_str().unwrap().to_owned();
        assert_eq!(result_for_v1(&p), result, "{name}");
    }
    for src in [
        "db_query(1)",
        "db_execute(1)",
        "http_request()",
        "json_schema_validate(1,2)",
        "ai_count_tokens()",
        "read_file(2)",
    ] {
        assert!(!kujo::lsp_diagnostics::diagnose(src).is_empty(), "{src}");
    }
}
