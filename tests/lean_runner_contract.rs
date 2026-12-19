use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kujo-run"))
}

fn run(args: &[&str]) -> Output {
    command().args(args).output().expect("failed to execute kujo-run")
}

fn expected_output(path: &Path) -> String {
    fs::read_to_string(path).unwrap().trim_end().to_string()
}

#[test]
fn lean_runner_matches_runtime_matrix_outputs_with_and_without_jit() {
    let suite = repo_root().join("benchmarks/cross-language/kujo-go-runtime");
    for workload in ["startup", "prime_count", "integer_mix"] {
        let script = suite.join(format!("{workload}.kujo"));
        let expected = expected_output(&suite.join("expected").join(format!("{workload}.txt")));
        for prefix in [Vec::<&str>::new(), vec!["--jit"]] {
            let mut args = prefix;
            args.push(script.to_str().unwrap());
            let output = run(&args);
            assert!(output.status.success(), "{workload}: {output:?}");
            assert_eq!(String::from_utf8(output.stdout).unwrap().trim_end(), expected);
        }
    }
}

#[test]
fn lean_runner_help_version_and_usage_are_stable() {
    let help = run(&["--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8(help.stdout).unwrap().contains("Usage: kujo-run [--jit] FILE"));

    let version = run(&["--version"]);
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap().trim(),
        format!("kujo-run {}", env!("CARGO_PKG_VERSION"))
    );

    let invalid = run(&[]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(String::from_utf8(invalid.stderr).unwrap().contains("Usage: kujo-run"));
}

#[test]
fn lean_runner_enforces_the_shared_source_limit_and_utf8() {
    const LIMIT: usize = kujo::parser::DEFAULT_MAX_SOURCE_BYTES;
    let project = tempfile::tempdir().unwrap();
    let script = project.path().join("program.kujo");
    let mut bytes = b"print(\"exact limit\")\n#".to_vec();
    bytes.resize(LIMIT, b' ');
    fs::write(&script, &bytes).unwrap();
    let result = command().arg(&script).output().unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"exact limit\n");

    bytes.push(b' ');
    fs::write(&script, bytes).unwrap();
    let result = command().arg(&script).output().unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let error = String::from_utf8(result.stderr).unwrap();
    assert!(error.contains(&format!(
        "Source size {} bytes exceeds maximum allowed {LIMIT} bytes",
        LIMIT + 1
    )));

    fs::write(&script, b"\xff").unwrap();
    let result = command().arg(&script).output().unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8(result.stderr).unwrap().contains("valid UTF-8"));
}

#[test]
fn lean_runner_diagnostics_have_locations_and_a_preview_limit() {
    let project = tempfile::tempdir().unwrap();
    let script = project.path().join("program.kujo");
    fs::write(&script, "@\n".repeat(12)).unwrap();
    let result = command().arg(&script).output().unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let error = String::from_utf8(result.stderr).unwrap();
    assert!(error.contains("Lexing failed:"));
    assert!(error.contains("program.kujo:1:1"));
    assert_eq!(error.matches("  --> ").count(), 8);
    assert!(error.contains("4 additional diagnostics omitted."));

    fs::write(&script, "let value :=\n").unwrap();
    let result = command().arg(&script).output().unwrap();
    assert_eq!(result.status.code(), Some(1));
    let error = String::from_utf8(result.stderr).unwrap();
    assert!(error.contains("Parsing failed:"));
    assert!(error.contains("[KUJOPARSE001]"), "{error}");
    assert!(error.contains("program.kujo:"), "{error}");
}

#[test]
fn lean_runner_can_open_a_file_named_like_an_option() {
    let project = tempfile::tempdir().unwrap();
    fs::write(project.path().join("--help"), "print(\"from file\")\n").unwrap();
    for args in [&["--", "--help"][..], &["--jit", "--", "--help"][..]] {
        let result = command().current_dir(project.path()).args(args).output().unwrap();
        assert!(result.status.success(), "{result:?}");
        assert_eq!(result.stdout, b"from file\n");
    }
}

#[test]
fn lean_runner_resolves_the_project_root_for_a_relative_src_entry() {
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(
        project.path().join("src/start.kujo"),
        "from local_module import answer\nprint(answer())\n",
    )
    .unwrap();
    fs::write(project.path().join("local_module.kujo"), "export func answer() { return 42 }\n")
        .unwrap();
    let result = command()
        .current_dir(project.path())
        .env("KUJO_ISOLATED_IMPORTS", "1")
        .env_remove("KUJO_MODULE_PATH")
        .arg("src/start.kujo")
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"42\n");
}

#[cfg(unix)]
#[test]
fn lean_runner_accepts_and_bounds_source_streams() {
    use std::io::Write;
    use std::process::Stdio;

    let run_stream = |source: &[u8]| {
        let mut child = command()
            .arg("/dev/stdin")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(source).unwrap();
        child.wait_with_output().unwrap()
    };

    let result = run_stream(b"print(\"from stream\")\n");
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"from stream\n");

    let limit = kujo::parser::DEFAULT_MAX_SOURCE_BYTES;
    let result = run_stream(&vec![b' '; limit + 1]);
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let error = String::from_utf8(result.stderr).unwrap();
    assert!(error.contains(&format!("Source size (at least {} bytes) exceeds", limit + 1)));
}
