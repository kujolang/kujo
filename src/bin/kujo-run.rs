//! Lean, trusted launcher for latency-sensitive Kujo VM programs.
//!
//! This deliberately avoids the general-purpose `kujo` command router and its
//! broad command surface. The language parser, compiler, VM, builtins, imports,
//! async scheduler, and checked function plans are the same library components
//! used by `kujo run`.

use kujo::bytecode::BytecodeChunk;
use kujo::compiler::Compiler;
use kujo::errors::Diagnostic;
use kujo::parser::{self, Parser, SourceReadError};
use kujo::vm::{VmExecutionResult, VM};
use std::ffi::OsStr;
use std::fmt::Write;
use std::path::{Path, PathBuf};

const EXECUTION_STACK_SIZE: usize = 64 * 1024 * 1024;
const MAX_REPORTED_DIAGNOSTICS: usize = 8;
const USAGE: &str = "Usage: kujo-run [--jit | --safe-backend] FILE";

struct RunArgs {
    file: PathBuf,
}

fn parse_args() -> Result<Option<RunArgs>, String> {
    let mut args = std::env::args_os().skip(1);
    let Some(first) = args.next() else {
        return Err(USAGE.to_string());
    };

    if first == OsStr::new("--help") || first == OsStr::new("-h") {
        println!("{USAGE}");
        println!();
        println!("Run a trusted Kujo program with the low-latency VM launcher.");
        println!("Use -- to mark the following argument as the file path.");
        return Ok(None);
    }
    if first == OsStr::new("--version") || first == OsStr::new("-V") {
        println!("kujo-run {}", env!("CARGO_PKG_VERSION"));
        return Ok(None);
    }

    let jit = first == OsStr::new("--jit") || first == OsStr::new("--safe-backend");
    let file = if jit { args.next().ok_or_else(|| USAGE.to_string())? } else { first };
    let file =
        if file == OsStr::new("--") { args.next().ok_or_else(|| USAGE.to_string())? } else { file };
    if args.next().is_some() {
        return Err(USAGE.to_string());
    }

    Ok(Some(RunArgs { file: PathBuf::from(file) }))
}

fn render_source_errors(
    stage: &str,
    diagnostics: impl ExactSizeIterator<Item = Diagnostic>,
) -> String {
    let omitted = diagnostics.len().saturating_sub(MAX_REPORTED_DIAGNOSTICS);
    let mut message = format!("{stage} failed:");
    for diagnostic in diagnostics.take(MAX_REPORTED_DIAGNOSTICS) {
        let _ = write!(message, "\n{}", diagnostic.render_human());
    }
    if omitted > 0 {
        let _ = write!(message, "\n{omitted} additional diagnostics omitted.");
    }
    message
}

fn compile_file(file: &Path) -> Result<BytecodeChunk, String> {
    let filename = file.to_string_lossy();
    let source = parser::read_source_file(file).map_err(|error| match error {
        SourceReadError::Io(error) => format!("Failed to read '{}': {error}", file.display()),
        SourceReadError::TooLarge(diagnostic) => render_source_errors(
            "Parsing",
            std::iter::once(diagnostic.to_diagnostic(Some(&filename))),
        ),
    })?;
    let tokens =
        kujo::lexer::tokenize_with_file(&source, Some(&filename)).map_err(|diagnostics| {
            render_source_errors(
                "Lexing",
                diagnostics.iter().map(|diagnostic| diagnostic.to_diagnostic()),
            )
        })?;
    drop(source);
    let parsed = Parser::new(tokens).parse_with_diagnostics();
    if !parsed.diagnostics.is_empty() {
        return Err(render_source_errors(
            "Parsing",
            parsed.diagnostics.iter().map(|diagnostic| diagnostic.to_diagnostic(Some(&filename))),
        ));
    }
    Compiler::new().compile(&parsed.stmts).map_err(|error| format!("Compilation failed: {error}"))
}

fn run(args: RunArgs) -> Result<(), String> {
    let chunk = compile_file(&args.file)?;
    let execute = move || -> Result<(), String> {
        let mut vm = VM::new_for_script();
        for search_path in kujo::module::entry_script_search_paths(&args.file) {
            vm.add_module_search_path(search_path);
        }
        let result = match vm.execute_until_suspend(chunk)? {
            VmExecutionResult::Completed => Ok(()),
            VmExecutionResult::Suspended { .. } => vm.run_scheduler_until_complete_unbounded(),
        };
        if std::env::var_os("KUJO_TRACE_SAFE_BACKEND").is_some() {
            eprintln!("safe_backend_calls={}", vm.safe_backend_calls());
        }
        result
    };

    // Match the full CLI's stack size and supported stack-switch targets.
    // Keep panic translation identical to the worker-thread path.
    #[cfg(all(
        any(target_os = "linux", target_os = "macos"),
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        stacker::grow(EXECUTION_STACK_SIZE, execute)
    }));
    #[cfg(not(all(
        any(target_os = "linux", target_os = "macos"),
        any(target_arch = "x86_64", target_arch = "aarch64")
    )))]
    let result = std::thread::Builder::new()
        .name("kujo-runtime".to_string())
        .stack_size(EXECUTION_STACK_SIZE)
        .spawn(execute)
        .map_err(|error| format!("Failed to start runtime worker: {error}"))?
        .join();

    result.map_err(|_| "Runtime worker panicked".to_string())?
}

fn main() {
    let result = parse_args().and_then(|args| match args {
        Some(args) => run(args),
        None => Ok(()),
    });
    if let Err(error) = result {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
