//! Standalone driver for the Tiny Builds compiler, sharing Kujo's frontend.
#![forbid(unsafe_code)]
mod native;
use clap::Parser;
use kujo::{ast, lexer, parser};
use std::{io::Read, path::PathBuf, process::ExitCode};

enum CliExitCode {
    Parse = 3,
    RuntimeError = 4,
    IoError = 5,
    InternalError = 6,
}

#[derive(Parser)]
enum Command {
    /// Build a standalone Linux x86-64 ELF without running the program.
    Native {
        file: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        /// Allow the program to open input files.
        #[arg(long)]
        allow_fs_read: bool,
        /// Allow output redirection, including creation and truncation.
        #[arg(long)]
        allow_fs_write: bool,
        /// Allow the program to launch other processes.
        #[arg(long)]
        allow_process_exec: bool,
        /// Use the original Batch 1 outlining and loop inlining policy.
        #[arg(long)]
        batch1_layout: bool,
    },
}

fn run() -> Result<(), (String, CliExitCode)> {
    let Command::Native {
        file,
        output,
        allow_fs_read,
        allow_fs_write,
        allow_process_exec,
        batch1_layout,
    } = Command::parse();
    let name = file.display().to_string();
    let mut source = String::new();
    const MAX: u64 = 1_048_576;
    std::fs::File::open(&file)
        .and_then(|f| f.take(MAX + 1).read_to_string(&mut source))
        .map_err(|e| (format!("{name}: {e}"), CliExitCode::IoError))?;
    if source.len() as u64 > MAX {
        return Err((format!("{name}: source exceeds {MAX} bytes"), CliExitCode::Parse));
    }
    let tokens = lexer::tokenize_with_file(&source, Some(&name)).map_err(|errors| {
        let e = &errors[0];
        (format!("{name}:{}:{}: {}", e.line, e.column, e.message), CliExitCode::Parse)
    })?;
    let parsed = parser::Parser::new(tokens).parse_with_diagnostics();
    if let Some(e) = parsed.diagnostics.first() {
        return Err((format!("{name}:{}:{}: {}", e.line, e.column, e.message), CliExitCode::Parse));
    }
    native::compile(
        &parsed.stmts,
        &output,
        allow_fs_read,
        allow_fs_write,
        allow_process_exec,
        batch1_layout,
    )
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err((message, code)) => {
            eprintln!("{message}");
            ExitCode::from(code as u8)
        }
    }
}
