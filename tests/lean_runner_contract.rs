use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kujo-run"))
        .args(args)
        .output()
        .expect("failed to execute kujo-run")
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
fn lean_runner_prelude_shares_state_across_entry_and_imported_functions() {
    let root = tempfile::tempdir().unwrap();
    let entry = root.path().join("main.kujo");
    fs::write(
        root.path().join("count_calls.kujo"),
        "mut calls := 0\nexport func len(value) { calls += 1 return calls }\n",
    )
    .unwrap();
    for name in ["left_counter", "right_counter"] {
        fs::write(
            root.path().join(format!("{name}.kujo")),
            format!("export func {name}() {{ return len(\"abcd\") }}\n"),
        )
        .unwrap();
    }
    fs::write(
        &entry,
        r#"from left_counter import left_counter
from right_counter import right_counter
print(left_counter())
print(len("abcd"))
print(right_counter())
print(left_counter())
"#,
    )
    .unwrap();
    for prefix in [vec![], vec!["--jit"]] {
        for (prelude, expected) in [
            (vec![], vec!["4", "4", "4", "4"]),
            (vec!["--prelude", "count_calls"], vec!["1", "2", "3", "4"]),
        ] {
            let mut args = prefix.clone();
            args.extend(prelude);
            args.push(entry.to_str().unwrap());
            let output = run(&args);
            assert!(output.status.success(), "{args:?}: {output:?}");
            let stdout = String::from_utf8(output.stdout).unwrap();
            assert_eq!(stdout.lines().collect::<Vec<_>>(), expected, "{args:?}");
        }
    }
}

#[test]
fn lean_runner_rejects_failed_preludes_before_running_entry() {
    let root = tempfile::tempdir().unwrap();
    let entry = root.path().join("main.kujo");
    fs::write(&entry, "print(\"entry ran\")\n").unwrap();
    fs::write(root.path().join("broken_prelude.kujo"), "export func broken(\n").unwrap();
    for (name, expected) in [
        ("missing_lean_prelude", "Module not found: missing_lean_prelude"),
        ("broken_prelude", "Failed to parse module 'broken_prelude'"),
        ("", "Usage: kujo-run"),
    ] {
        let output = run(&["--prelude", name, entry.to_str().unwrap()]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected), "{output:?}");
    }
}

#[test]
fn lean_runner_help_version_and_usage_are_stable() {
    let help = run(&["--help"]);
    assert!(help.status.success());
    let usage = String::from_utf8(help.stdout).unwrap();
    assert!(usage.contains("Usage: kujo-run [--jit] FILE"));
    assert!(usage.contains("kujo-run [--jit] --prelude MODULE FILE"));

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
