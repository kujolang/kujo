#[path = "support/bash.rs"]
mod bash;

use std::path::PathBuf;

#[test]
fn current_jit_unsafe_boundaries_have_lifetime_contracts() {
    let output = bash::bash_command()
        .arg("scripts/check_jit_safety_contracts.sh")
        .current_dir(repo_root())
        .output()
        .expect("run JIT safety contract checker");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

const MALFORMED_CONTRACT: &str = r#"pub unsafe extern "C" fn jit_ffi(ptr: *mut i64) -> i64 {
    // SAFETY:
    // - Preconditions: ptr is valid.
    unsafe { *ptr }
}
"#;

const MISSING_CONTRACT: &str = r#"pub unsafe extern "C" fn jit_ffi(ptr: *mut i64) -> i64 {
    unsafe { *ptr }
}
"#;

const TYPE_ALIAS_ONLY: &str = r#"pub type CompiledFn = unsafe extern "C" fn(*mut i64) -> i64;

pub fn noop() {}
"#;

const VALID_JIT_LIKE: &str = r#"// SAFETY:
// - Preconditions: ABI caller passes a valid `ptr` for one read during this call.
// - Postconditions: function does not take ownership and returns the pointed value.
pub unsafe extern "C" fn jit_ffi(ptr: *mut i64) -> i64 {
    // SAFETY:
    // - Preconditions: `ptr` is non-null, uniquely borrowed for this call, and points to initialized memory.
    // - Postconditions: reads one i64 value without taking ownership or storing aliases.
    unsafe { *ptr }
}

pub fn wrapper(raw: *mut i64) -> i64 {
    // SAFETY:
    // - Preconditions: `raw` comes from trusted VM context and remains valid for this read.
    // - Postconditions: no mutation; returned value mirrors pointed memory at call time.
    unsafe { *raw }
}
"#;

const WRONG_HEADINGS: &str = r#"pub unsafe extern "C" fn jit_ffi(ptr: *mut i64) -> i64 {
    // SAFETY:
    // - Precondition: ptr is valid.
    // - Postcondition: one value is read.
    unsafe { *ptr }
}
"#;

fn check(input: &str, options: &[&str]) -> std::process::Output {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = bash::bash_command()
        .current_dir(repo_root())
        .args(["scripts/check_jit_safety_contracts.sh", "--file", "-"])
        .args(options)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start checker");
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    child.wait_with_output().expect("run checker")
}

#[test]
fn checker_help_lists_schema_and_modes() {
    let output = bash::bash_command()
        .current_dir(repo_root())
        .args(["scripts/check_jit_safety_contracts.sh", "--help"])
        .output()
        .expect("failed to run help");

    assert!(output.status.success(), "help should succeed");
    let stdout = String::from_utf8(output.stdout).expect("utf-8 stdout");
    for expected in ["Canonical schema", "--allow-missing", "Exit codes"] {
        assert!(stdout.contains(expected), "help output should include {expected:?}");
    }
}

#[test]
fn checker_passes_on_valid_fixture() {
    let output = check(VALID_JIT_LIKE, &[]);

    assert!(
        output.status.success(),
        "expected checker success, status={:?}, stdout={}, stderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn checker_fails_on_missing_contract() {
    let output = check(MISSING_CONTRACT, &[]);

    assert!(!output.status.success(), "missing contract should fail");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("utf-8 stderr");
    assert!(stderr.contains("missing SAFETY contract"));
}

#[test]
fn checker_allow_missing_reports_but_succeeds() {
    let output = check(MISSING_CONTRACT, &["--allow-missing"]);

    assert!(
        output.status.success(),
        "allow-missing should succeed, status={:?}, stdout={}, stderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("utf-8 stdout");
    assert!(stdout.contains("missing contracts:"));
}

#[test]
fn checker_fails_on_malformed_contract() {
    let output = check(MALFORMED_CONTRACT, &[]);

    assert!(!output.status.success(), "malformed contract should fail");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("utf-8 stderr");
    assert!(stderr.contains("missing SAFETY contract"));
}

#[test]
fn checker_fails_on_wrong_heading_spelling() {
    let output = check(WRONG_HEADINGS, &[]);

    assert!(!output.status.success(), "wrong headings should fail");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("utf-8 stderr");
    assert!(stderr.contains("missing SAFETY contract"));
}

#[test]
fn checker_rejects_unknown_argument() {
    let output = bash::bash_command()
        .current_dir(repo_root())
        .args(["scripts/check_jit_safety_contracts.sh", "--nope"])
        .output()
        .expect("failed to run checker");

    assert!(!output.status.success(), "unknown argument should fail");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).expect("utf-8 stderr");
    assert!(stderr.contains("unsupported argument: --nope"));
}

#[test]
fn checker_ignores_unsafe_extern_type_aliases() {
    let output = check(TYPE_ALIAS_ONLY, &[]);

    assert!(
        output.status.success(),
        "type alias should not be treated as executable boundary, status={:?}, stdout={}, stderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("utf-8 stdout");
    assert!(stdout.contains("Checked 0 executable unsafe boundaries"));
}
