//! Opt-in batch launcher. Keep the complete runners beside this executable.
use std::{
    env,
    process::{Command, ExitCode},
};

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let source = match args.next().as_deref().and_then(|a| a.to_str()) {
        Some("run") => true,
        Some("run-bytecode") => false,
        _ => {
            eprintln!("Usage: kujo-light (run|run-bytecode) FILE [-- ARGS...]");
            return ExitCode::from(2);
        }
    };
    let tail: Vec<_> = args.collect();
    if let Some(code) = kujo::runtime_cli::light::try_batch(source, &tail) {
        return code;
    }
    let Ok(path) = env::current_exe() else { return ExitCode::from(5) };
    let sibling = if source { "kujo" } else { "kujo-bytecode" };
    let mut cmd =
        Command::new(path.with_file_name(format!("{sibling}{}", env::consts::EXE_SUFFIX)));
    if source {
        cmd.arg("run");
    }
    cmd.args(tail);
    #[cfg(unix)]
    let error = {
        use std::os::unix::process::CommandExt;
        cmd.exec()
    };
    #[cfg(not(unix))]
    let error = match cmd.status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(error) => error,
    };
    eprintln!("Cannot start companion {sibling}: {error}");
    ExitCode::from(5)
}
