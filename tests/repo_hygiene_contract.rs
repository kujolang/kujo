use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn stdout_text(output: &std::process::Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout should be utf-8")
}

fn stderr_text(output: &std::process::Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr should be utf-8")
}

fn collect_root_files_from_fs(root: &Path) -> Vec<String> {
    let mut files: Vec<String> = fs::read_dir(root)
        .expect("failed to read repository root")
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let metadata = entry.metadata().ok()?;
            if metadata.is_file() {
                path.file_name().and_then(|name| name.to_str()).map(ToOwned::to_owned)
            } else {
                None
            }
        })
        .filter(|name| !name.contains('/') && name != "blocked.txt" && name != ".DS_Store")
        .collect();
    files.sort();
    files
}

fn tracked_root_files(root: &Path) -> Vec<String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(["ls-files"])
        .output()
        .expect("failed to run git ls-files");
    if output.status.success() {
        let mut files: Vec<String> = stdout_text(&output)
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.contains('/'))
            .map(ToOwned::to_owned)
            .collect();
        files.sort();
        if !files.is_empty() {
            return files;
        }
    }

    collect_root_files_from_fs(root)
}

fn run_hygiene_audit(root: &Path) -> std::process::Output {
    // On Windows, System32/bash.exe is a WSL launcher, even on hosts
    // with no distributions. Git Bash accepts the native output paths.
    #[cfg(windows)]
    let mut cmd = {
        let mut discovered = None;
        if let Some(program_files) = std::env::var_os("ProgramFiles") {
            let git = PathBuf::from(program_files).join("Git");
            let shell = git.join("bin/bash.exe");
            if shell.is_file() {
                let path = std::env::var_os("PATH").unwrap_or_default();
                let local_git = std::env::var_os("LOCALAPPDATA")
                    .map(|local| PathBuf::from(local).join("Programs").join("Git").join("bin"))
                    .filter(|dir| dir.is_dir());
                let tools = local_git
                    .into_iter()
                    .chain(std::iter::once(git.join("usr/bin")))
                    .chain(std::env::split_paths(&path));
                let mut candidate = Command::new(shell);
                candidate.env("PATH", std::env::join_paths(tools).expect("Git tools PATH"));
                discovered = Some(candidate);
            }
        }
        discovered.unwrap_or_else(|| Command::new("bash"))
    };
    #[cfg(not(windows))]
    let mut cmd = Command::new("bash");

    cmd.arg(repo_root().join("scripts").join("repo_hygiene_audit.sh"))
        .arg("--root")
        .arg(root)
        .current_dir(root)
        .output()
        .expect("failed to execute repo hygiene audit")
}

fn seed_hygiene_policy_repo(root: &Path) {
    let policy_dir = root.join("docs");
    fs::create_dir_all(&policy_dir).expect("failed to create docs dir");
    fs::write(
        policy_dir.join("REPO_HYGIENE_POLICY.md"),
        fs::read_to_string(repo_root().join("docs/REPO_HYGIENE_POLICY.md"))
            .expect("failed to read canonical hygiene policy"),
    )
    .expect("failed to write policy file");

    for entry in [
        ".editorconfig",
        ".gitattributes",
        ".nvmrc",
        "AGENTS.md",
        "CHANGELOG.md",
        "CONTRIBUTING.md",
        "Cargo.lock",
        "Cargo.toml",
        "INSTALLATION.md",
        "LICENSE",
        "README.md",
        "ROADMAP.md",
        "THIRD_PARTY_NOTICES.md",
        "build.rs",
        "deny.toml",
        "install.ps1",
        "install.sh",
        "rustfmt.toml",
    ] {
        fs::write(root.join(entry), format!("seeded {entry}\n"))
            .expect("failed to write allowlisted root file");
    }
    fs::write(
        root.join(".gitignore"),
        fs::read_to_string(repo_root().join(".gitignore"))
            .expect("failed to read canonical .gitignore"),
    )
    .expect("failed to write allowlisted .gitignore");

    let output = Command::new("git")
        .current_dir(root)
        .args(["add", "."])
        .output()
        .expect("failed to stage temp hygiene repo");
    assert!(
        output.status.success(),
        "staging temp hygiene repo failed: stdout={} stderr={}",
        stdout_text(&output),
        stderr_text(&output)
    );
}

#[test]
fn tracked_root_surface_matches_hygiene_allowlist() {
    let root = repo_root();
    let tracked = tracked_root_files(&root);
    let expected = vec![
        ".editorconfig".to_string(),
        ".gitattributes".to_string(),
        ".gitignore".to_string(),
        ".nvmrc".to_string(),
        "AGENTS.md".to_string(),
        "CHANGELOG.md".to_string(),
        "CONTRIBUTING.md".to_string(),
        "Cargo.lock".to_string(),
        "Cargo.toml".to_string(),
        "INSTALLATION.md".to_string(),
        "LICENSE".to_string(),
        "README.md".to_string(),
        "ROADMAP.md".to_string(),
        "THIRD_PARTY_NOTICES.md".to_string(),
        "build.rs".to_string(),
        "deny.toml".to_string(),
        "install.ps1".to_string(),
        "install.sh".to_string(),
        "rustfmt.toml".to_string(),
    ];

    assert_eq!(
        tracked, expected,
        "tracked root surface drifted; update policy+test together if intentional"
    );
}

#[test]
fn repo_hygiene_policy_lists_current_root_contract() {
    let policy_path = repo_root().join("docs/REPO_HYGIENE_POLICY.md");
    let content = fs::read_to_string(&policy_path).expect("failed to read REPO_HYGIENE_POLICY.md");

    for marker in [
        "# Repository Hygiene Policy",
        "## Root Surface Contract",
        "## Retention And Cleanup",
        "bash scripts/repo_hygiene_audit.sh",
        "cargo test --test repo_hygiene_contract",
        "*.db",
        "tmp/",
        "var/",
        "root clutter",
    ] {
        assert!(content.contains(marker), "missing policy marker: {marker}");
    }
}

#[test]
fn repo_hygiene_audit_rejects_disallowed_root_clutter_patterns() {
    let root = std::env::temp_dir()
        .join(format!("kujo_repo_hygiene_rejects_clutter_{}", std::process::id()));
    fs::create_dir_all(&root).expect("failed to create temp repo");
    let _ = Command::new("git")
        .current_dir(&root)
        .arg("init")
        .output()
        .expect("failed to init temp repo");
    seed_hygiene_policy_repo(&root);

    fs::write(root.join("scratch.db"), "sqlite").expect("failed to write clutter file");
    fs::create_dir_all(root.join("scratch_bundle")).expect("failed to create clutter dir");
    fs::write(root.join("scratch_bundle").join("payload.txt"), "payload")
        .expect("failed to write clutter payload");

    let output = run_hygiene_audit(&root);
    assert!(
        !output.status.success(),
        "repo hygiene audit should reject disallowed clutter: stdout={} stderr={}",
        stdout_text(&output),
        stderr_text(&output)
    );
    let combined_output = format!("{}\n{}", stdout_text(&output), stderr_text(&output));
    assert!(
        combined_output.contains("disallowed local root clutter"),
        "repo hygiene audit should explain clutter rejection, got stdout={} stderr={}",
        stdout_text(&output),
        stderr_text(&output)
    );
}

#[test]
fn repo_hygiene_audit_rejects_ignored_root_clutter_patterns() {
    let root = std::env::temp_dir()
        .join(format!("kujo_repo_hygiene_rejects_ignored_clutter_{}", std::process::id()));
    fs::create_dir_all(&root).expect("failed to create temp repo");
    let _ = Command::new("git")
        .current_dir(&root)
        .arg("init")
        .output()
        .expect("failed to init temp repo");
    seed_hygiene_policy_repo(&root);

    fs::write(root.join("blocked.txt"), "local denied write")
        .expect("failed to write ignored clutter file");

    let output = run_hygiene_audit(&root);
    assert!(
        !output.status.success(),
        "repo hygiene audit should reject ignored root clutter: stdout={} stderr={}",
        stdout_text(&output),
        stderr_text(&output)
    );
    let combined_output = format!("{}\n{}", stdout_text(&output), stderr_text(&output));
    assert!(
        combined_output.contains("blocked.txt"),
        "repo hygiene audit should name ignored root clutter, got stdout={} stderr={}",
        stdout_text(&output),
        stderr_text(&output)
    );
}

#[test]
fn repo_hygiene_audit_allows_practical_tmp_and_var_workflows() {
    let root =
        std::env::temp_dir().join(format!("kujo_repo_hygiene_allows_tmp_{}", std::process::id()));
    fs::create_dir_all(&root).expect("failed to create temp repo");
    let _ = Command::new("git")
        .current_dir(&root)
        .arg("init")
        .output()
        .expect("failed to init temp repo");
    seed_hygiene_policy_repo(&root);

    fs::create_dir_all(root.join("tmp").join("nested")).expect("failed to create tmp dir");
    fs::write(root.join("tmp").join("nested").join("payload.txt"), "scratch")
        .expect("failed to write tmp payload");
    fs::create_dir_all(root.join("var").join("cache")).expect("failed to create var dir");
    fs::write(root.join("var").join("cache").join("payload.db"), "scratch")
        .expect("failed to write var payload");

    let output = run_hygiene_audit(&root);
    assert!(
        output.status.success(),
        "repo hygiene audit should allow practical tmp/var workflows: stdout={} stderr={}",
        stdout_text(&output),
        stderr_text(&output)
    );
}
