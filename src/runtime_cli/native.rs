//! Freestanding AOT backend. Lower typed Kujo to C, then use Clang for
//! instruction selection and LLD for static linking. Never execute the input.
mod lower;
use super::CliExitCode;
use crate::ast::Stmt;
use std::{fs, path::Path, process::Command};

type Failure = (String, CliExitCode);
fn io(error: std::io::Error) -> Failure {
    (error.to_string(), CliExitCode::IoError)
}
fn run(tool: &mut Command) -> Result<String, Failure> {
    let name = tool.get_program().to_string_lossy().into_owned();
    let result = tool
        .output()
        .map_err(|e| (format!("Cannot run {name}: {e}"), CliExitCode::InternalError))?;
    if !result.status.success() {
        return Err((
            format!("{name}: {}", String::from_utf8_lossy(&result.stderr)),
            CliExitCode::InternalError,
        ));
    }
    Ok(String::from_utf8_lossy(&result.stdout).trim().into())
}

fn linker() -> Result<Command, Failure> {
    if Command::new("ld.lld").arg("--version").output().is_ok_and(|o| o.status.success()) {
        return Ok(Command::new("ld.lld"));
    }
    let lib = run(Command::new("rustc").args(["--print", "target-libdir"]))?;
    let mut cmd = Command::new(Path::new(&lib).join("../bin/rust-lld"));
    cmd.args(["-flavor", "gnu"]);
    Ok(cmd)
}

pub(super) fn compile(program: &[Stmt], output: &Path) -> Result<(), Failure> {
    let source = lower::translate(program).map_err(|e| (e, CliExitCode::RuntimeError))?;
    let dir = tempfile::tempdir().map_err(io)?;
    fs::write(dir.path().join("program.c"), source).map_err(io)?;
    fs::write(dir.path().join("linux.ld"), include_str!("native/linux.ld")).map_err(io)?;
    run(Command::new("clang").current_dir(dir.path()).args([
        "--target=x86_64-linux-gnu",
        "-std=c11",
        "-Os",
        "-ffreestanding",
        "-fno-stack-protector",
        "-ffunction-sections",
        "-fdata-sections",
        "-fno-asynchronous-unwind-tables",
        "-fno-pic",
        "-c",
        "program.c",
        "-o",
        "program.o",
    ]))?;
    run(linker()?.current_dir(dir.path()).args([
        "-m",
        "elf_x86_64",
        "-T",
        "linux.ld",
        "--gc-sections",
        "-z",
        "nosectionheader",
        "-s",
        "program.o",
        "-o",
        "program",
    ]))?;
    let mut bytes = fs::read(dir.path().join("program")).map_err(io)?;
    // Some LLD builds retain a section-name table beyond the single LOAD
    // segment even with section headers disabled. Drop only unmapped bytes.
    if bytes.len() < 120
        || &bytes[..6] != b"\x7fELF\x02\x01"
        || bytes[56..58] != [1, 0]
        || bytes[40..48] != [0; 8]
        || bytes[64..72] != [1, 0, 0, 0, 5, 0, 0, 0]
    {
        return Err((
            "Expected a single RX ELF segment (use recent LLD)".into(),
            CliExitCode::InternalError,
        ));
    }
    let size = u64::from_le_bytes(bytes[96..104].try_into().unwrap()) as usize;
    if !(120..=bytes.len()).contains(&size) {
        return Err(("Invalid ELF segment length".into(), CliExitCode::InternalError));
    }
    bytes.truncate(size);
    let parent = output.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let staged = tempfile::NamedTempFile::new_in(parent).map_err(io)?;
    std::io::Write::write_all(&mut staged.as_file(), &bytes).map_err(io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        staged.as_file().set_permissions(fs::Permissions::from_mode(0o755)).map_err(io)?;
    }
    staged.persist_noclobber(output).map_err(|e| io(e.error))?;
    Ok(())
}
