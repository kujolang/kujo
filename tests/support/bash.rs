#[cfg(windows)]
use std::path::PathBuf;
use std::process::Command;

/// Returns a `bash` command that works on Unix and Windows.
///
/// On Windows, `System32\bash.exe` is a WSL launcher even on hosts with no
/// distributions installed, so prefer Git Bash and expose its POSIX utilities
/// on `PATH` for scripts that use `cat`, `grep`, `awk`, or `sha256sum`.
pub fn bash_command() -> Command {
    #[cfg(windows)]
    {
        let mut git_roots = Vec::new();
        if let Some(root) = std::env::var_os("ProgramFiles") {
            git_roots.push(PathBuf::from(root).join("Git"));
        }
        if let Some(root) = std::env::var_os("ProgramFiles(x86)") {
            git_roots.push(PathBuf::from(root).join("Git"));
        }
        if let Some(root) = std::env::var_os("LOCALAPPDATA") {
            git_roots.push(PathBuf::from(root).join("Programs").join("Git"));
        }

        let path = std::env::var_os("PATH").unwrap_or_default();
        for git in git_roots {
            for shell in [git.join("bin/bash.exe"), git.join("usr/bin/bash.exe")] {
                if shell.is_file() {
                    let mut cmd = Command::new(shell);
                    let tools =
                        std::iter::once(git.join("usr/bin")).chain(std::env::split_paths(&path));
                    if let Ok(path) = std::env::join_paths(tools) {
                        cmd.env("PATH", path);
                    }
                    return cmd;
                }
            }
        }
    }

    Command::new("bash")
}
