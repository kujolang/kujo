use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const EXIT_USAGE_ERROR: i32 = 2;
const EXIT_LEX_PARSE_ERROR: i32 = 3;
const EXIT_VERIFICATION_ERROR: i32 = 3;
const EXIT_RUNTIME_ERROR: i32 = 4;
const EXIT_IO_ERROR: i32 = 5;

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("kujo_{prefix}_{nanos}"));
    fs::create_dir_all(&path).expect("failed to create temp directory");
    path
}

fn kujo_binary() -> String {
    env!("CARGO_BIN_EXE_kujo").to_string()
}

fn run_kujo(args: &[&str]) -> std::process::Output {
    Command::new(kujo_binary()).args(args).output().expect("failed to execute kujo binary")
}

fn run_kujo_in_dir(args: &[&str], cwd: &Path) -> std::process::Output {
    Command::new(kujo_binary())
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("failed to execute kujo binary")
}

fn write_fixture(path: &Path, content: &str) {
    fs::write(path, content).expect("failed to write fixture file");
}

#[test]
fn user_enum_matching_preserves_output_in_default_vm_and_interpreter() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("variants.kujo");
    write_fixture(
        &file,
        r#"
        enum Status { Success, Failure, Pending }
        enum Other { Failure }
        func failed() { return Status::Failure("bad", 503) }
        match failed() {
            case Other::Failure(m): { print("wrong enum") }
            case Status::Failure(m): { print(m) print(m_1) }
            default: { print("miss") }
        }
        match Status::Pending {
            case Status::Pending: { print("pending") }
        }
        match ["ok", "Status::Success"] {
            case Status::Success(m): { print("wrong array") }
            default: { print("array") }
        }
        print(failed())
        print(type(Status::Success("ok")))
        print(Status::Success("ok"))
    "#,
    );

    for (path, expected) in [
        ("examples/pattern_matching.kujo", "success: ok\nvalue: 42\n"),
        (
            file.to_str().unwrap(),
            "bad\n503\npending\narray\nStatus::Failure(bad,503)\ntagged\nStatus::Success(ok)\n",
        ),
    ] {
        for runtime in [None, Some("--vm"), Some("--interpreter")] {
            let mut args = vec!["run"];
            args.extend(runtime);
            args.push(path);
            let output = run_kujo(&args);
            assert!(
                output.status.success(),
                "{args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(
                String::from_utf8(output.stdout).unwrap().replace("\r\n", "\n"),
                expected,
                "{args:?}"
            );
        }
    }
}

#[test]
fn format_check_and_write_conflict_before_file_mutation() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("format_input.kujo");
    let source = "let value:=1\n";
    write_fixture(&file, source);

    for extra in [None, Some("--json")] {
        let mut args = vec!["format", file.to_str().unwrap(), "--check", "--write"];
        args.extend(extra);
        let output = run_kujo(&args);
        assert_eq!(output.status.code(), Some(EXIT_USAGE_ERROR));
        assert_eq!(fs::read_to_string(&file).unwrap(), source);
    }
}

#[test]
fn full_cli_source_limits_preserve_parse_and_read_error_categories() {
    const LIMIT: usize = kujo::parser::DEFAULT_MAX_SOURCE_BYTES;
    let root = tempfile::tempdir().unwrap();
    let script = root.path().join("input.kujo");
    let path = script.to_str().unwrap();
    fs::write(&script, vec![b' '; LIMIT + 1]).unwrap();

    for subcommand in ["check", "run"] {
        let output = run_kujo(&[subcommand, path]);
        assert_eq!(output.status.code(), Some(EXIT_LEX_PARSE_ERROR));
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains("[KUJOPARSE001]"));
        assert!(stderr.contains(&format!(
            "Source size {} bytes exceeds maximum allowed {LIMIT} bytes",
            LIMIT + 1
        )));
    }

    fs::write(&script, b"\xff").unwrap();
    let output = run_kujo(&["check", path]);
    assert_eq!(output.status.code(), Some(EXIT_IO_ERROR));
    assert!(String::from_utf8(output.stderr).unwrap().contains("valid UTF-8"));
}

#[test]
fn higher_order_callbacks_stop_at_the_first_runtime_error_in_both_modes() {
    let root = tempfile::tempdir().unwrap();
    let fixture = root.path().join("callback_failure.kujo");
    let source = r#"
func fail(value) {
    print(value)
    return value / 0
}
func fail_reduce(total, value) {
    return fail(value)
}
try { print(map([1, 2], fail)) } except err { print("map caught") }
try { print(filter([1, 2], fail)) } except err { print("filter caught") }
try { print(find([1, 2], fail)) } except err { print("find caught") }
try { print(any([1, 2], fail)) } except err { print("any caught") }
try { print(all([1, 2], fail)) } except err { print("all caught") }
try { print(reduce([1, 2], 0, fail_reduce)) } except err { print("reduce caught") }
print(map([1], func(value) { return Err(value) }))
"#;
    write_fixture(&fixture, source);
    for interpreter in [false, true] {
        let mut args = vec!["run", fixture.to_str().unwrap()];
        if interpreter {
            args.insert(1, "--interpreter");
        }
        let output = run_kujo(&args);
        assert!(output.status.success(), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(
            stdout.lines().take(12).collect::<Vec<_>>(),
            [
                "1",
                "map caught",
                "1",
                "filter caught",
                "1",
                "find caught",
                "1",
                "any caught",
                "1",
                "all caught",
                "1",
                "reduce caught"
            ]
        );
        assert_eq!(stdout.lines().skip(12).collect::<Vec<_>>(), ["[Err(1)]"], "{stdout:?}");
    }
}

#[test]
fn higher_order_calls_reject_extra_args_and_unique_uses_runtime_equality() {
    let root = tempfile::tempdir().unwrap();
    let fixture = root.path().join("collections.kujo");
    let file = fixture.to_str().unwrap();
    for interpreter in [false, true] {
        let mut args = vec!["run", file];
        if interpreter {
            args.insert(1, "--interpreter");
        }
        write_fixture(&fixture, "print(map([1], func(value) { return value }, 0))\n");
        let failure = run_kujo(&args);
        assert_eq!(failure.status.code(), Some(EXIT_RUNTIME_ERROR), "{failure:?}");
        assert!(String::from_utf8_lossy(&failure.stderr).contains("map expects 2 arguments, got 3"));

        write_fixture(
            &fixture,
            "print(unique([1.0, 1, 2, 1]))\nprint(unique([0.0, -0.0]))\nprint(unique([[1], [1.0], [2]]))\n",
        );
        let success = run_kujo(&args);
        assert!(success.status.success(), "{success:?}");
        assert_eq!(String::from_utf8(success.stdout).unwrap(), "[1, 2]\n[0]\n[[1], [2]]\n");
    }
}

#[test]
fn bench_rejects_empty_inputs_and_reports_failed_required_modes() {
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().to_str().unwrap();
    let no_source = run_kujo(&["bench", directory, "--iterations", "1", "--warmup", "0"]);
    assert_eq!(no_source.status.code(), Some(EXIT_IO_ERROR), "{no_source:?}");

    let fixture = root.path().join("bench.kujo");
    let file = fixture.to_str().unwrap();
    write_fixture(&fixture, "let x := 1\n");
    let zero = run_kujo(&["bench", file, "--iterations", "0"]);
    assert_eq!(zero.status.code(), Some(EXIT_USAGE_ERROR), "{zero:?}");
    let success = run_kujo(&["bench", file, "--iterations", "1", "--warmup", "0"]);
    assert!(success.status.success(), "{success:?}");

    write_fixture(&fixture, "let x := missing_name\n");
    let error = run_kujo(&["bench", file, "--iterations", "1", "--warmup", "0"]);
    assert_eq!(error.status.code(), Some(EXIT_RUNTIME_ERROR), "{error:?}");
    assert!(String::from_utf8_lossy(&error.stdout).contains("missing_name"));

    fs::File::create(&fixture).unwrap().set_len(1_048_577).unwrap();
    let oversize = run_kujo(&["bench", file, "--iterations", "1", "--warmup", "0"]);
    assert_eq!(oversize.status.code(), Some(EXIT_RUNTIME_ERROR), "{oversize:?}");
    assert!(String::from_utf8_lossy(&oversize.stdout).contains("exceeds 1048576 bytes"));
}

fn run_repl(source: &str) -> std::process::Output {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = Command::new(kujo_binary())
        .arg("repl")
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(source.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn repl_uses_lexer_continuation_and_keeps_submissions_independent() {
    let output = run_repl(concat!(
        "print(1) // {\n",
        "/* unclosed-looking \" [\n",
        "*/ print(2)\n",
        "func fail() { return 1 / 0 }\n",
        "fail(); print(999)\n",
        "if true { print(42) }\n",
        "let answer := 7\n",
        "let credential := secret(\"repl-example-value\")\n",
        ":vars\n",
        ":reset\n",
        ":vars\n",
        ":quit\n",
    ));
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = stdout.lines().map(|line| line.trim_start_matches("kujo> ")).collect();
    assert!(lines.contains(&"1"), "{stdout}");
    assert!(lines.contains(&"2"), "{stdout}");
    assert_eq!(stdout.matches("Division by zero").count(), 1, "{stdout}");
    assert!(!stdout.contains("999"), "{stdout}");
    assert!(lines.contains(&"42"), "{stdout}");
    assert!(stdout.contains("answer = 7"));
    assert!(stdout.contains("credential = \"***\""));
    assert!(!stdout.contains("repl-example-value"));
    assert_eq!(stdout.matches("answer = 7").count(), 1);
    assert!(stdout.contains("(No user bindings)"));
}

#[test]
fn repl_rejects_oversized_source_and_accepts_the_next_submission() {
    let source = format!("#{}\nprint(5)\n:quit\n", " ".repeat(1_048_576));
    let output = run_repl(&source);
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("REPL submission exceeds 1048576 bytes"), "{stdout}");
    assert!(stdout.lines().any(|line| line.trim_start_matches("kujo> ") == "5"));
}

#[test]
fn repl_reports_incomplete_submission_at_eof() {
    let result = run_repl("func incomplete() {\n");
    assert_eq!(result.status.code(), Some(EXIT_RUNTIME_ERROR), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stderr).contains("Incomplete REPL submission"));
}

#[test]
fn cli_help_exits_zero() {
    let output = run_kujo(&["--help"]);
    assert_eq!(output.status.code(), Some(0));

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    assert!(stdout.contains("Kujo: A modern programming language"));
}

#[test]
fn cli_version_exits_zero_and_prints_crate_version() {
    for flag in ["--version", "-V"] {
        let output = run_kujo(&[flag]);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(output.stdout, concat!("kujo ", env!("CARGO_PKG_VERSION"), "\n").as_bytes());
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn cli_run_missing_file_exits_with_io_error_code() {
    let dir = unique_temp_dir("cli_run_missing_file");
    let missing = dir.join("missing.kujo");

    let output = run_kujo(&["run", missing.to_str().expect("path should be utf-8")]);
    assert_eq!(output.status.code(), Some(EXIT_IO_ERROR));
    assert!(output.stdout.is_empty(), "run missing-file failure should not write stdout");

    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf-8");
    assert!(stderr.contains("Failed to read .kujo file"));
}

#[test]
fn cli_run_parse_error_exits_with_lex_parse_code() {
    let dir = unique_temp_dir("cli_run_parse_exit_code");
    let file = dir.join("broken.kujo");
    write_fixture(&file, "print((1 + 2)\n");

    let output = run_kujo(&["run", file.to_str().expect("path should be utf-8")]);
    assert_eq!(output.status.code(), Some(EXIT_LEX_PARSE_ERROR));
    assert!(output.stdout.is_empty(), "parse failure should not write stdout");

    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf-8");
    assert!(stderr.contains("[KUJOPARSE001]"));
}

#[test]
fn cli_run_runtime_error_exits_with_runtime_code() {
    let dir = unique_temp_dir("cli_run_runtime_exit_code");
    let file = dir.join("runtime_error.kujo");
    write_fixture(&file, "let denom := 0\nprint(1 / denom)\n");

    let output = run_kujo(&["run", file.to_str().expect("path should be utf-8")]);
    assert_eq!(output.status.code(), Some(EXIT_RUNTIME_ERROR));
    assert!(output.stdout.is_empty(), "runtime failure should not write stdout");

    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf-8");
    assert!(stderr.contains("Division by zero") || stderr.contains("divide by zero"));
}

#[test]
fn cli_run_runtime_error_json_mode_emits_stdout_payload() {
    let dir = unique_temp_dir("cli_run_runtime_json_error");
    let file = dir.join("runtime_error_json.kujo");
    write_fixture(&file, "denom := 0\nprint(1 / denom)\n");

    let output = run_kujo(&[
        "run",
        file.to_str().expect("path should be utf-8"),
        "--json-runtime-diagnostics",
    ]);
    assert_eq!(output.status.code(), Some(EXIT_RUNTIME_ERROR));
    assert!(output.stderr.is_empty(), "json runtime diagnostics should suppress stderr");

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    let parsed: Value =
        serde_json::from_str(&stdout).expect("run --json-runtime-diagnostics should emit JSON");
    assert_eq!(parsed["command"], "run");
    assert_eq!(parsed["status"], "error");
    assert_eq!(parsed["kind"], "runtime_diagnostic");
    assert_eq!(parsed["exit_code"], EXIT_RUNTIME_ERROR);
    assert!(parsed["diagnostic"].is_object());
}

#[test]
fn cli_usage_errors_use_usage_exit_code() {
    let output = run_kujo(&["run"]);
    assert_eq!(output.status.code(), Some(EXIT_USAGE_ERROR));
    assert!(output.stdout.is_empty());

    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf-8");
    assert!(stderr.contains("Usage:"));
}

#[test]
fn cli_scheduler_no_timeout_is_explicit_and_conflicts_with_a_deadline() {
    let dir = unique_temp_dir("cli_scheduler_no_timeout");
    let file = dir.join("async.kujo");
    write_fixture(&file, "p := async_sleep(30)\nawait p\nprint(\"completed\")\n");

    let completed =
        run_kujo(&["run", file.to_str().expect("path should be utf-8"), "--scheduler-no-timeout"]);
    assert_eq!(completed.status.code(), Some(0));
    assert_eq!(String::from_utf8(completed.stdout).unwrap(), "completed\n");

    let conflict = run_kujo(&[
        "run",
        file.to_str().expect("path should be utf-8"),
        "--scheduler-no-timeout",
        "--scheduler-timeout-ms",
        "1000",
    ]);
    assert_eq!(conflict.status.code(), Some(EXIT_USAGE_ERROR));
    let stderr = String::from_utf8(conflict.stderr).expect("stderr should be utf-8");
    assert!(stderr.contains("cannot be used with"));
}

#[test]
fn cli_lsp_diagnostics_json_is_valid_json() {
    let dir = unique_temp_dir("cli_lsp_diagnostics_json");
    let file = dir.join("broken.kujo");
    write_fixture(&file, "print((1 + 2)\n");

    let output =
        run_kujo(&["lsp-diagnostics", file.to_str().expect("path should be utf-8"), "--json"]);

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    let parsed: Value = serde_json::from_str(&stdout).expect("stdout should be valid JSON");
    assert!(parsed.is_array());
    assert!(output.stderr.is_empty(), "successful JSON diagnostics should not write stderr");
}

#[test]
fn cli_lsp_complete_plain_and_json_modes_are_stable() {
    let dir = unique_temp_dir("cli_lsp_complete_modes");
    let file = dir.join("complete.kujo");
    write_fixture(&file, "let alpha := 1\nprint(al)\n");

    let plain = run_kujo(&[
        "lsp-complete",
        file.to_str().expect("path should be utf-8"),
        "--line",
        "2",
        "--column",
        "8",
    ]);
    assert_eq!(plain.status.code(), Some(0));
    assert!(plain.stderr.is_empty(), "plain completion should not write stderr");
    let plain_stdout = String::from_utf8(plain.stdout).expect("stdout should be utf-8");
    assert_eq!(
        plain_stdout,
        [
            "abs\tbuiltin",
            "aes_decrypt\tbuiltin",
            "aes_decrypt_bytes\tbuiltin",
            "aes_decrypt_file_stream\tbuiltin",
            "aes_encrypt\tbuiltin",
            "aes_encrypt_bytes\tbuiltin",
            "aes_encrypt_file_stream\tbuiltin",
            "ai_chat\tbuiltin",
            "ai_count_tokens\tbuiltin",
            "ai_embedding\tbuiltin",
            "ai_fit_context\tbuiltin",
            "ai_image_url\tbuiltin",
            "ai_message\tbuiltin",
            "ai_request_hash\tbuiltin",
            "ai_stream_chat\tbuiltin",
            "ai_text\tbuiltin",
            "ai_tool_loop\tbuiltin",
            "all\tbuiltin",
            "alpha\tvariable",
            "any\tbuiltin",
            "append\tbuiltin",
            "append_file\tbuiltin",
            "arg_parser\tbuiltin",
            "args\tbuiltin",
            "array\tbuiltin",
            "assert\tbuiltin",
            "assert_contains\tbuiltin",
            "assert_equal\tbuiltin",
            "assert_false\tbuiltin",
            "assert_true\tbuiltin",
            "async_http_get\tbuiltin",
            "async_http_post\tbuiltin",
            "async_read_file\tbuiltin",
            "async_read_files\tbuiltin",
            "async_sleep\tbuiltin",
            "async_timeout\tbuiltin",
            "async_write_file\tbuiltin",
            "async_write_files\tbuiltin",
            "await_all\tbuiltin",
            "await_task\tbuiltin",
            "",
        ]
        .join("\n"),
        "plain completion rows should remain byte-compatible"
    );

    let json = run_kujo(&[
        "lsp-complete",
        file.to_str().expect("path should be utf-8"),
        "--line",
        "2",
        "--column",
        "8",
        "--json",
    ]);
    assert_eq!(json.status.code(), Some(0));
    assert!(json.stderr.is_empty(), "json completion should not write stderr");
    let json_stdout = String::from_utf8(json.stdout).expect("stdout should be utf-8");
    let parsed: Value =
        serde_json::from_str(&json_stdout).expect("json completion should be valid");
    assert!(parsed.is_array(), "json completion should be an array");
}

#[test]
fn cli_lsp_rename_invalid_identifier_uses_runtime_error_stderr() {
    let dir = unique_temp_dir("cli_lsp_rename_invalid_identifier");
    let file = dir.join("rename.kujo");
    write_fixture(&file, "let value := 1\nprint(value)\n");

    let output = run_kujo(&[
        "lsp-rename",
        file.to_str().expect("path should be utf-8"),
        "--line",
        "1",
        "--column",
        "5",
        "--new-name",
        "123bad",
    ]);
    assert_eq!(output.status.code(), Some(EXIT_RUNTIME_ERROR));
    assert!(output.stdout.is_empty(), "rename validation failure should not write stdout");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf-8");
    assert!(
        stderr.contains("start with a letter or underscore"),
        "rename validation message should be surfaced on stderr"
    );
}

#[test]
fn cli_lsp_rename_keyword_identifier_uses_runtime_error_stderr() {
    let dir = unique_temp_dir("cli_lsp_rename_keyword_identifier");
    let file = dir.join("rename_keyword.kujo");
    write_fixture(&file, "let value := 1\nprint(value)\n");

    let output = run_kujo(&[
        "lsp-rename",
        file.to_str().expect("path should be utf-8"),
        "--line",
        "1",
        "--column",
        "5",
        "--new-name",
        "if",
    ]);
    assert_eq!(output.status.code(), Some(EXIT_RUNTIME_ERROR));
    assert!(output.stdout.is_empty(), "rename validation failure should not write stdout");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf-8");
    assert!(
        stderr.contains("must not be a reserved keyword"),
        "keyword rename validation message should be surfaced on stderr"
    );
}

#[test]
fn cli_lsp_diagnostics_missing_file_uses_io_error_and_stderr() {
    let dir = unique_temp_dir("cli_lsp_missing_file");
    let missing = dir.join("missing.kujo");
    let output =
        run_kujo(&["lsp-diagnostics", missing.to_str().expect("path should be utf-8"), "--json"]);

    assert_eq!(output.status.code(), Some(EXIT_IO_ERROR));
    assert!(output.stdout.is_empty(), "missing-file diagnostics failure should not write stdout");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf-8");
    assert!(stderr.contains("Failed to read .kujo file"));
}

#[test]
fn cli_check_does_not_execute_script_side_effects() {
    let dir = unique_temp_dir("cli_check_no_side_effects");
    let file = dir.join("check_only.kujo");
    let marker = dir.join("marker.txt");
    let source = format!("write_file(\"{}\", \"created\", true)\n", marker.to_string_lossy());
    write_fixture(&file, &source);

    let output = run_kujo(&["check", file.to_str().expect("path should be utf-8")]);

    assert_eq!(output.status.code(), Some(0));
    assert!(!marker.exists(), "check command must not execute runtime side effects");
}

#[test]
fn cli_run_executes_program_output() {
    let dir = unique_temp_dir("cli_run_executes_output");
    let file = dir.join("prints.kujo");
    write_fixture(&file, "print(\"run-ok\")\n");

    let output = run_kujo(&["run", file.to_str().expect("path should be utf-8")]);

    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "successful run should not emit stderr");
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    assert!(stdout.contains("run-ok"), "run should execute and print script output");
}

#[test]
fn cli_test_discovers_and_runs_expected_fixtures() {
    let workspace = unique_temp_dir("cli_test_discovers_fixtures");
    let tests_dir = workspace.join("tests");
    fs::create_dir_all(&tests_dir).expect("failed to create tests directory");

    let fixture = tests_dir.join("sample.kujo");
    let snapshot = tests_dir.join("sample.out");
    write_fixture(&fixture, "print(\"fixture-ok\")\n");
    write_fixture(&snapshot, "fixture-ok\n");
    write_fixture(
        &tests_dir.join("framework.kujo"),
        "# Run with: kujo test-run tests/framework.kujo\nprint(\"not-discovered-here\")\n",
    );

    let output = run_kujo_in_dir(&["test"], &workspace);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "test command should report results on stdout");

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    assert!(stdout.contains("Passed 1/1 tests"), "test should discover and run fixture files");
    assert!(stdout.contains("[✓]"), "test should report passing fixture");
    assert!(
        stdout.contains("Fixture outcomes: passed=1, failed=0, skipped=1, expected_fail=0"),
        "test summary should distinguish passed, failed, skipped, and expected-fail counts"
    );
    assert!(
        stdout.contains("Runtime strategy: dual"),
        "test command without explicit --runtime should default to dual strategy"
    );
    assert!(
        stdout.contains("interpreter_fallback=0"),
        "dual default should report zero fallback usage for VM-clean fixtures"
    );
}

#[test]
fn cli_test_skips_provider_probes_without_executing_or_snapshotting_them() {
    for runtime in ["vm", "dual", "interpreter"] {
        let workspace = unique_temp_dir("cli_test_provider_skip");
        let tests_dir = workspace.join("tests");
        fs::create_dir_all(&tests_dir).unwrap();
        write_fixture(&tests_dir.join("sample.kujo"), "print(\"ok\")\n");
        write_fixture(&tests_dir.join("sample.out"), "ok\n");
        write_fixture(
            &tests_dir.join("provider.kujo"),
            "# Inventory: skip (requires an explicitly configured provider)\nwrite_file(\"probe-ran\", \"unexpected\")\n",
        );
        let output = run_kujo_in_dir(&["test", "--runtime", runtime], &workspace);
        assert!(output.status.success(), "{runtime}: {output:?}");
        assert!(!workspace.join("probe-ran").exists(), "provider probe must not execute");
        assert!(!tests_dir.join("provider.out").exists(), "skip must not create a snapshot");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout.contains(
                "passed=1, failed=0, skipped=1, expected_fail=0, runnable=1, discovered=2"
            ),
            "{stdout}"
        );
    }
}

#[test]
fn cli_test_runtime_vm_mode_executes_vm_drift_fixture_without_snapshot_mismatch() {
    let workspace = unique_temp_dir("cli_test_runtime_vm_mode");
    let tests_dir = workspace.join("tests");
    fs::create_dir_all(&tests_dir).expect("failed to create tests directory");

    let fixture = tests_dir.join("sample.kujo");
    let snapshot = tests_dir.join("sample.out");
    write_fixture(
        &fixture,
        "print(\"start\")\nresult := assert_equal(5, 5)\nprint(\"after first\")\ntry {\n    result := assert_equal(5, 10)\n    print(\"unexpected\")\n} except error {\n    print(\"caught\")\n}\nprint(\"end\")\n",
    );
    write_fixture(&snapshot, "start\nafter first\ncaught\nend\n");

    let output = run_kujo_in_dir(&["test", "--runtime", "vm"], &workspace);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "test command should report results on stdout");

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    assert!(stdout.contains("Passed 1/1 tests"), "vm mode should pass snapshot for this fixture");
    assert!(stdout.contains("[✓]"), "vm mode should mark fixture as passed");
    assert!(
        stdout.contains("Runtime strategy: vm"),
        "vm mode should print runtime strategy summary"
    );
    assert!(
        !stdout.contains("[dual fallback: interpreter]"),
        "vm mode should not emit dual fallback marker"
    );
}

#[test]
fn cli_test_runtime_dual_mode_keeps_vm_primary_for_vm_drift_fixture() {
    let workspace = unique_temp_dir("cli_test_runtime_dual_mode");
    let tests_dir = workspace.join("tests");
    fs::create_dir_all(&tests_dir).expect("failed to create tests directory");

    let fixture = tests_dir.join("sample.kujo");
    let snapshot = tests_dir.join("sample.out");
    write_fixture(
        &fixture,
        "print(\"start\")\nresult := assert_equal(5, 5)\nprint(\"after first\")\ntry {\n    result := assert_equal(5, 10)\n    print(\"unexpected\")\n} except error {\n    print(\"caught\")\n}\nprint(\"end\")\n",
    );
    write_fixture(&snapshot, "start\nafter first\ncaught\nend\n");

    let output = run_kujo_in_dir(&["test", "--runtime", "dual"], &workspace);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "test command should report results on stdout");

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    assert!(
        stdout.contains("Passed 1/1 tests"),
        "dual mode should pass fixture on primary VM path"
    );
    assert!(stdout.contains("[✓]"), "dual mode should report passing fixture");
    assert!(
        stdout.contains("Runtime strategy: dual"),
        "dual mode should print runtime strategy summary"
    );
    assert!(
        stdout.contains("interpreter_fallback=0"),
        "dual mode should report zero fallback when VM output matches snapshot"
    );
    assert!(
        !stdout.contains("[dual fallback: interpreter]"),
        "dual mode should not emit fallback marker when interpreter fallback is unused"
    );
}

#[test]
fn cli_test_reports_fixture_failures_with_verification_exit_code() {
    for runtime in ["vm", "dual"] {
        let workspace = unique_temp_dir(&format!("cli_test_exit_code_{runtime}"));
        let tests_dir = workspace.join("tests");
        fs::create_dir_all(&tests_dir).expect("failed to create tests directory");

        let fixture = tests_dir.join("failing.kujo");
        let snapshot = tests_dir.join("failing.out");
        write_fixture(&fixture, "print(\"actual-output\")\n");
        write_fixture(&snapshot, "expected-output\n");

        let output = run_kujo_in_dir(&["test", "--runtime", runtime], &workspace);
        assert_eq!(
            output.status.code(),
            Some(EXIT_VERIFICATION_ERROR),
            "kujo test --runtime {runtime} should return verification failure exit code"
        );
        let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
        assert!(
            stdout.contains("[✗]"),
            "kujo test --runtime {runtime} should report failing fixtures"
        );
        assert!(
            stdout.contains("Fixture outcomes: passed=0, failed=1, skipped=0, expected_fail=0"),
            "kujo test --runtime {runtime} should summarize failed fixtures"
        );
        assert!(
            stdout.contains("Expected:"),
            "kujo test --runtime {runtime} should print expected output on mismatch"
        );
    }
}

#[test]
fn cli_test_reports_nonzero_fixture_exit_codes_as_failures() {
    let workspace = unique_temp_dir("cli_test_nonzero_fixture_exit");
    let tests_dir = workspace.join("tests");
    fs::create_dir_all(&tests_dir).expect("failed to create tests directory");

    let fixture = tests_dir.join("runtime_error.kujo");
    let snapshot = tests_dir.join("runtime_error.out");
    write_fixture(
        &fixture,
        "print(\"before runtime failure\")\n\
db := db_connect(\"sqlite\", \":memory:\")\n\
db_execute(db, \"CREATE TABLE test (id INTEGER)\", [])\n\
db_begin(db)\n\
db_begin(db)\n",
    );
    write_fixture(&snapshot, "before runtime failure\n");

    let output = run_kujo_in_dir(&["test", "--runtime", "vm"], &workspace);
    assert_eq!(
        output.status.code(),
        Some(EXIT_VERIFICATION_ERROR),
        "kujo test should surface nonzero fixture exits as verification failures"
    );

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    assert!(
        stdout.contains("runtime_error.kujo"),
        "kujo test should report the failing fixture name"
    );
}

#[test]
fn cli_check_verbose_and_quiet_output_are_deterministic() {
    let dir = unique_temp_dir("cli_check_verbosity");
    let file = dir.join("valid.kujo");
    write_fixture(&file, "let value := args()\n");

    let quiet = run_kujo(&["check", file.to_str().expect("path should be utf-8"), "--quiet"]);
    assert_eq!(quiet.status.code(), Some(0));
    assert!(quiet.stdout.is_empty(), "check --quiet should suppress success output on stdout");
    assert!(quiet.stderr.is_empty(), "check --quiet success should not write stderr");

    let verbose = run_kujo(&["check", file.to_str().expect("path should be utf-8"), "--verbose"]);
    assert_eq!(verbose.status.code(), Some(0));
    assert!(verbose.stderr.is_empty(), "check --verbose success should not write stderr");
    let verbose_stdout = String::from_utf8(verbose.stdout).expect("stdout should be utf-8");
    assert!(
        verbose_stdout.contains("check passed"),
        "check --verbose should emit deterministic success summary"
    );
    assert!(
        verbose_stdout.contains("statements="),
        "check --verbose should include statement-count metadata"
    );
}

#[test]
fn cli_check_json_success_is_valid_json() {
    let dir = unique_temp_dir("cli_check_json");
    let file = dir.join("valid.kujo");
    write_fixture(&file, "print(\"json-check\")\n");

    let output = run_kujo(&["check", file.to_str().expect("path should be utf-8"), "--json"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "check --json success should not write stderr");

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    let parsed: Value = serde_json::from_str(&stdout).expect("check --json output should be JSON");
    assert_eq!(parsed["command"], "check");
    assert_eq!(parsed["status"], "ok");
    assert_eq!(parsed["file"], file.display().to_string());
    assert!(parsed["statement_count"].is_u64());
    assert!(parsed["bytecode_instruction_count"].is_u64());
}

#[test]
fn cli_pack_run_executes_pack_local_command_and_supports_json() {
    let workspace = unique_temp_dir("cli_pack_run_json");
    let pack_dir = workspace.join(".kujo").join("packs").join("acme-tools");
    let commands_dir = pack_dir.join("commands");
    fs::create_dir_all(&commands_dir).expect("failed to create pack command directory");

    write_fixture(
        &pack_dir.join("kujo-pack.yaml"),
        r#"id: acme-tools
namespace: acme
name: Acme Tools
version: 0.1.0
commands:
  - name: status
    summary: Status check.
    entry: commands/status.kujo
"#,
    );
    let source = "print(\"{\\\"pack\\\":\\\"acme-tools\\\",\\\"namespace\\\":\\\"acme\\\",\\\"command\\\":\\\"status\\\",\\\"status\\\":\\\"pass\\\",\\\"summary\\\":{\\\"pass\\\":1,\\\"warn\\\":0,\\\"fail\\\":0,\\\"skip\\\":0,\\\"info\\\":0},\\\"checks\\\":[]}\")\n";
    write_fixture(&commands_dir.join("status.kujo"), source);

    let output = run_kujo_in_dir(&["pack", "run", "acme", "status", "--json"], &workspace);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "pack run --json success should not write stderr");

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    let parsed: Value =
        serde_json::from_str(&stdout).expect("pack run --json output should be JSON");
    assert_eq!(parsed["namespace"], "acme");
    assert_eq!(parsed["command"], "status");
    assert_eq!(parsed["status"], "pass");

    let env_pack = workspace.join("explicit pack");
    fs::rename(&pack_dir, &env_pack).unwrap();
    let pack_paths = std::env::join_paths([workspace.join("missing"), env_pack.clone()]).unwrap();
    let run_env_pack = || {
        Command::new(kujo_binary())
            .args(["pack", "run", "acme", "status", "--json"])
            .current_dir(&workspace)
            .env("KUJO_PACK_PATH", &pack_paths)
            .output()
            .unwrap()
    };
    let env_output = run_env_pack();
    assert_eq!(env_output.status.code(), Some(0), "{env_output:?}");
    assert!(env_output.stderr.is_empty());
    assert_eq!(serde_json::from_slice::<Value>(&env_output.stdout).unwrap(), parsed);

    let entry = env_pack.join("commands/status.kujo");
    write_fixture(&entry, &format!("{source}exit(7)\n"));
    let failure = run_env_pack();
    assert_eq!(failure.status.code(), Some(EXIT_RUNTIME_ERROR));
    assert!(failure.stdout.is_empty());
    assert!(String::from_utf8_lossy(&failure.stderr)
        .contains("exited with code 7 without reporting failure"));

    let fail_source = source.replace(r#"\"status\":\"pass\""#, r#"\"status\":\"fail\""#);
    write_fixture(&entry, &format!("{fail_source}exit(1)\n"));
    let report_failure = run_env_pack();
    assert_eq!(report_failure.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&report_failure.stdout).unwrap();
    assert_eq!(report["status"], "fail");
}

#[test]
fn cli_reserved_alias_name_is_rejected_before_workflow_routing() {
    let output = run_kujo(&["dev"]);
    assert_eq!(output.status.code(), Some(EXIT_USAGE_ERROR));
    assert!(output.stdout.is_empty(), "reserved alias rejection should not write stdout");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf-8");
    assert!(stderr.contains("reserved"), "expected reserved-name rejection, got: {stderr}");
}

#[test]
fn cli_pack_run_rejects_reserved_namespace() {
    let output = run_kujo(&["pack", "run", "kujo", "status"]);
    assert_eq!(output.status.code(), Some(EXIT_USAGE_ERROR));
    assert!(output.stdout.is_empty(), "reserved namespace rejection should not write stdout");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf-8");
    assert!(stderr.contains("Namespace 'kujo' is reserved"));
}

#[test]
fn cli_doctor_json_contract_is_stable() {
    let workspace = unique_temp_dir("cli_doctor_json_contract");
    let output = run_kujo_in_dir(&["doctor", "--json"], &workspace);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "doctor --json should not write stderr on success");

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    let parsed: Value = serde_json::from_str(&stdout).expect("doctor --json must emit valid JSON");
    assert_eq!(parsed["tool"], "kujo-doctor");
    assert_eq!(parsed["command"], "doctor");
    assert_eq!(parsed["profile"], "generic");
    assert_eq!(parsed["schema_version"], "0.1.0");
    assert!(parsed["checks"].is_array());
    assert!(parsed["summary"].is_object());
}

#[test]
fn cli_doctor_lists_profiles() {
    let workspace = unique_temp_dir("cli_doctor_profiles");
    let output = run_kujo_in_dir(&["doctor", "--list-profiles"], &workspace);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "doctor --list-profiles should not write stderr");
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    assert!(stdout.contains("generic"), "expected default doctor profile listing");
}

#[test]
fn cli_doctor_marks_git_status_preview_as_truncated() {
    let workspace = tempfile::tempdir().unwrap();
    let initialized = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(workspace.path())
        .output()
        .unwrap();
    assert!(initialized.status.success());
    for index in 0..80 {
        write_fixture(&workspace.path().join(format!("path-{index:03}.txt")), "");
    }
    let staged = Command::new("git")
        .args(["add", "--force", "--", "."])
        .current_dir(workspace.path())
        .output()
        .unwrap();
    assert!(staged.status.success());

    let output = run_kujo_in_dir(&["doctor", "--json"], workspace.path());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let working_tree = report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|check| check["id"] == "repo.working_tree")
        .unwrap();
    assert_eq!(working_tree["status"], "warn");
    assert_eq!(working_tree["observed"], "changed paths (preview truncated)");
}

#[test]
fn cli_doctor_profile_preserves_large_structured_output_and_deep_argument() {
    let workspace = unique_temp_dir("cli_doctor_profile_context");
    let pack_dir = workspace.join(".kujo").join("packs").join("email-doctor");
    let commands_dir = pack_dir.join("commands");
    fs::create_dir_all(&commands_dir).expect("failed to create doctor profile directory");
    write_fixture(
        &pack_dir.join("kujo-pack.yaml"),
        r#"id: email-doctor
namespace: email
name: Email Doctor
version: 0.1.0
commands: []
contributes:
  doctor_profiles:
    - name: email
      summary: Email readiness checks.
      entry: commands/doctor-email.kujo
"#,
    );
    write_fixture(
        &commands_dir.join("doctor-email.kujo"),
        r#"let argv := args()
mut deep := false
for arg in argv { if arg == "--deep" { deep = true } }
mut checks := []
mut index := 0
while index < 80 {
    checks = push(checks, {
        "id": "email.fixture." + to_string(index),
        "label": "Bounded profile check " + to_string(index),
        "status": "pass",
        "severity": "info",
        "observed": "deterministic-structured-profile-output"
    })
    index += 1
}
print(to_json({
    "pack": "email-doctor",
    "namespace": "doctor",
    "command": "email",
    "status": "pass",
    "summary": {"pass": 80, "warn": 0, "fail": 0, "skip": 0, "info": 0},
    "checks": checks,
    "readiness": "READY",
    "production_send_enabled": deep,
    "profile_data": {"deep": deep}
}))
"#,
    );

    let output = run_kujo_in_dir(&["doctor", "email", "--deep", "--json"], &workspace);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "doctor profile should not write stderr");
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf-8");
    assert!(stdout.len() > 4096, "fixture should exceed the legacy preview limit");
    let parsed: Value =
        serde_json::from_str(&stdout).expect("doctor profile output should remain valid JSON");
    assert_eq!(parsed["profile"], "email");
    assert_eq!(parsed["readiness"], "READY");
    assert_eq!(parsed["production_send_enabled"], true);
    assert_eq!(parsed["profile_data"]["deep"], true);
    assert!(parsed["checks"].as_array().is_some_and(|checks| checks.len() >= 80));
}

#[test]
fn cli_doctor_rejects_unknown_profile() {
    let workspace = unique_temp_dir("cli_doctor_unknown_profile");
    let output = run_kujo_in_dir(&["doctor", "unknown-profile"], &workspace);
    assert_eq!(output.status.code(), Some(EXIT_USAGE_ERROR));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf-8");
    assert!(stderr.contains("Unknown doctor profile"));
}

#[test]
fn upgrade_is_a_native_reserved_command() {
    let output = run_kujo(&["upgrade", "--help"]);
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    for flag in ["--check", "--json", "--allow-downgrade"] {
        assert!(help.contains(flag));
    }
    for value in ["^1.2.3", "1.2", "1.2.3-rc.1", "v1.2.3+build"] {
        let output = run_kujo(&["upgrade", value]);
        assert_eq!(output.status.code(), Some(EXIT_USAGE_ERROR));
    }
}

#[test]
fn cli_test_interpreter_snapshots_are_exact_and_do_not_override_vm() {
    let workspace = unique_temp_dir("interpreter_snapshot_contract");
    let tests_dir = workspace.join("tests");
    fs::create_dir_all(&tests_dir).unwrap();
    write_fixture(&tests_dir.join("sample.kujo"), "print(\"actual\")\n");
    write_fixture(&tests_dir.join("sample.out"), "wrong-vm\n");
    write_fixture(&tests_dir.join("sample.interpreter.out"), "actual\n");
    assert!(run_kujo_in_dir(&["test", "--runtime", "interpreter"], &workspace).status.success());
    assert!(!run_kujo_in_dir(&["test", "--runtime", "vm"], &workspace).status.success());
    let dual = run_kujo_in_dir(&["test", "--runtime", "dual"], &workspace);
    assert!(dual.status.success());
    assert!(String::from_utf8_lossy(&dual.stdout).contains("interpreter_fallback=1"));
    write_fixture(&tests_dir.join("sample.interpreter.out"), "wrong-interpreter\n");
    assert!(!run_kujo_in_dir(&["test", "--runtime", "interpreter"], &workspace).status.success());
    fs::remove_dir_all(workspace).unwrap();
}

#[test]
fn captured_vm_stderr_excludes_debug_optimizer_statistics() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("arithmetic.kujo");
    fs::write(&script, "print(1 + 2)\nif true {print(4)} else {print(5)}").unwrap();
    let output = Command::new(kujo_binary()).args(["run", "--vm"]).arg(script).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"3\n4\n");
    assert!(output.stderr.is_empty(), "{output:?}");
}
#[test]
fn formatter_preview_matches_written_bytes_and_rejects_excessive_indentation() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("format.kujo");
    let source = "func f(){\nif true {\nprint(1)\n}\n}\n";
    fs::write(&input, source).unwrap();
    let path = input.to_str().unwrap();
    let excessive = usize::MAX.to_string();
    let invalid = run_kujo(&["format", path, "--indent", &excessive, "--write"]);
    assert_eq!(invalid.status.code(), Some(EXIT_RUNTIME_ERROR), "{invalid:?}");
    assert_eq!(fs::read_to_string(&input).unwrap(), source);

    let preview = run_kujo(&["format", path]);
    assert!(preview.status.success(), "{preview:?}");
    assert!(run_kujo(&["format", path, "--write"]).status.success());
    assert_eq!(preview.stdout, fs::read(&input).unwrap());
}

#[cfg(unix)]
#[test]
fn format_and_lint_publish_source_edits_atomically_through_symlinks() {
    use std::io::Read;
    use std::os::unix::fs::{symlink, PermissionsExt};

    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target.kujo");
    let alias = dir.path().join("alias.kujo");
    symlink(&target, &alias).unwrap();
    let path = alias.to_str().unwrap();

    for (command, flag, source, expected) in [
        ("format", "--write", "let x:=1\n", "let x := 1\n"),
        ("lint", "--fix", "let unused := 1\r", "let _unused := 1\r"),
    ] {
        fs::write(&target, source).unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o640)).unwrap();
        let mut previous_handle = fs::File::open(&target).unwrap();
        let edited = run_kujo(&[command, path, flag]);
        assert!(edited.status.success(), "{edited:?}");
        let mut previous = String::new();
        previous_handle.read_to_string(&mut previous).unwrap();
        assert_eq!(previous, source);
        assert_eq!(fs::read_to_string(&alias).unwrap(), expected);
        assert!(fs::symlink_metadata(&alias).unwrap().is_symlink());
        assert_eq!(fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o640);
    }
}

#[test]
fn benchmark_reports_required_runtime_failures_with_a_nonzero_exit() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("bench.kujo");
    let path = input.to_str().unwrap();
    fs::write(&input, "let malformed := \n").unwrap();

    let result = run_kujo(&["bench", path, "-i", "1", "-w", "0"]);
    assert_eq!(result.status.code(), Some(EXIT_RUNTIME_ERROR), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("Parse error"));

    let result = run_kujo(&["bench", path, "-i", "0"]);
    assert_eq!(result.status.code(), Some(EXIT_USAGE_ERROR), "{result:?}");

    fs::write(&input, "let usable := 1\n").unwrap();
    let result = run_kujo(&["bench", path, "-i", "1", "-w", "0"]);
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn lean_launcher_applies_the_source_limit_before_decoding() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("source.kujo");
    let limit = kujo::parser::DEFAULT_MAX_SOURCE_BYTES;
    let mut source = vec![b' '; limit];
    source[0] = b'#';
    fs::write(&file, &source).unwrap();

    let launch = || Command::new(env!("CARGO_BIN_EXE_kujo-run")).arg(&file).output().unwrap();
    assert!(launch().status.success());

    source.push(0xff);
    fs::write(&file, &source).unwrap();
    let output = launch();
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(diagnostic.contains("[KUJOPARSE001]"), "{diagnostic}");
    assert!(diagnostic.contains("1048577 bytes exceeds maximum allowed 1048576"), "{diagnostic}");
}

#[test]
fn fixture_checks_exit_code_even_when_stdout_matches_and_preserves_snapshots() {
    let workspace = tempfile::tempdir().unwrap();
    let tests = workspace.path().join("tests");
    fs::create_dir(&tests).unwrap();
    write_fixture(&tests.join("status.kujo"), "print(\"identical\")\nexit(7)\n");
    let snapshot = tests.join("status.out");
    write_fixture(&snapshot, "identical\n");

    for extra in [None, Some("--update")] {
        let mut args = vec!["test", "--runtime", "vm"];
        args.extend(extra);
        let result = run_kujo_in_dir(&args, workspace.path());
        assert_eq!(result.status.code(), Some(EXIT_VERIFICATION_ERROR), "{result:?}");
        assert_eq!(fs::read_to_string(&snapshot).unwrap(), "identical\n");
    }
    write_fixture(&tests.join("status.exit"), "7\n");
    let result = run_kujo_in_dir(&["test", "--runtime", "vm"], workspace.path());
    assert!(result.status.success(), "{result:?}");
}

#[test]
fn fixture_reports_snapshot_publication_failure_and_discovery_order() {
    let workspace = tempfile::tempdir().unwrap();
    let tests = workspace.path().join("tests");
    fs::create_dir(&tests).unwrap();
    for name in ["z", "a"] {
        write_fixture(&tests.join(format!("{name}.kujo")), "print(1)\n");
    }
    fs::create_dir(tests.join("z.out")).unwrap();

    let result =
        run_kujo_in_dir(&["test", "--runtime", "vm", "--update", "--verbose"], workspace.path());
    assert_eq!(result.status.code(), Some(EXIT_VERIFICATION_ERROR), "{result:?}");
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert!(stdout.find("a.kujo").unwrap() < stdout.find("z.kujo").unwrap());
    assert!(stdout.contains("Cannot write"), "{stdout}");
    assert_eq!(fs::read_to_string(tests.join("a.out")).unwrap(), "1");
    assert!(tests.join("z.out").is_dir());
}

#[test]
fn fixture_rejects_unreadable_snapshots_and_truncated_child_output() {
    let workspace = tempfile::tempdir().unwrap();
    let tests = workspace.path().join("tests");
    fs::create_dir(&tests).unwrap();
    let source = tests.join("fixture.kujo");
    let snapshot = tests.join("fixture.out");
    write_fixture(&source, "let value := 1\n");
    fs::write(&snapshot, [0xff]).unwrap();
    let args = ["test", "--runtime", "vm"];
    let result = run_kujo_in_dir(&args, workspace.path());
    assert_eq!(result.status.code(), Some(EXIT_VERIFICATION_ERROR), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("Cannot read"));
    assert_eq!(fs::read(&snapshot).unwrap(), [0xff]);

    fs::remove_file(&snapshot).unwrap();
    let block = "x".repeat(4096);
    write_fixture(
        &source,
        &format!("let payload := \"{block}\"\nfor item in range(0, 260) {{ print(payload) }}\n"),
    );
    let result = run_kujo_in_dir(&args, workspace.path());
    assert_eq!(result.status.code(), Some(EXIT_VERIFICATION_ERROR), "{result:?}");
    assert!(
        String::from_utf8_lossy(&result.stdout).contains("Fixture output exceeds"),
        "{result:?}"
    );
    assert!(!snapshot.exists());
}

#[test]
fn lint_rejects_oversized_inputs_without_publishing_an_edit() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("large.kujo");
    let size = kujo::runtime_limits::MAX_FILE_IO_BYTES as u64 + 1;
    fs::File::create(&file).unwrap().set_len(size).unwrap();
    let output = run_kujo(&["lint", file.to_str().unwrap(), "--fix"]);
    assert_eq!(output.status.code(), Some(EXIT_IO_ERROR));
    assert_eq!(fs::metadata(file).unwrap().len(), size);
}
