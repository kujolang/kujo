//! Freestanding AOT compiler. The host needs only the Kujo frontend and
//! filesystem access. All instruction selection and ELF layout happen here.
mod ir;
mod lower;
mod x64;
use super::CliExitCode;
use crate::ast::Stmt;
use std::path::Path;

type Failure = (String, CliExitCode);
fn io(error: std::io::Error) -> Failure {
    (error.to_string(), CliExitCode::IoError)
}

pub(super) fn compile(
    program: &[Stmt],
    output: &Path,
    allow_fs_read: bool,
    allow_fs_write: bool,
    allow_process_exec: bool,
    batch1_layout: bool,
) -> Result<(), Failure> {
    let ir =
        lower::translate(program, allow_fs_read, allow_fs_write, allow_process_exec, batch1_layout)
            .map_err(|e| (e, CliExitCode::RuntimeError))?;
    let bytes = x64::emit(&ir).map_err(|e| (e, CliExitCode::InternalError))?;
    let parent = output.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let staged = tempfile::NamedTempFile::new_in(parent).map_err(io)?;
    std::io::Write::write_all(&mut staged.as_file(), &bytes).map_err(io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        staged.as_file().set_permissions(std::fs::Permissions::from_mode(0o755)).map_err(io)?;
    }
    staged.persist_noclobber(output).map_err(|e| io(e.error))?;
    Ok(())
}
