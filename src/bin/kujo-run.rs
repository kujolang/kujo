//! Lean, trusted launcher for latency-sensitive Kujo VM/JIT programs.
//!
//! This deliberately avoids the general-purpose `kujo` command router and its
//! broad command surface. The language parser, compiler, VM, builtins, imports,
//! async scheduler, and optional regional JIT are the same library components
//! used by `kujo run`.

use kujo::bytecode::BytecodeChunk;
use kujo::compiler::Compiler;
use kujo::errors::Diagnostic;
use kujo::interpreter::{Environment, Value};
use kujo::parser::{self, Parser, SourceReadError};
use kujo::vm::{VmExecutionResult, VM};
use std::ffi::OsStr;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const EXECUTION_STACK_SIZE: usize = 64 * 1024 * 1024;
const MAX_REPORTED_DIAGNOSTICS: usize = 8;
const USAGE: &str = "Usage: kujo-run [--jit] FILE";

struct RunArgs {
    file: PathBuf,
    jit: bool,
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

    let jit = first == OsStr::new("--jit");
    let file = if jit { args.next().ok_or_else(|| USAGE.to_string())? } else { first };
    let file =
        if file == OsStr::new("--") { args.next().ok_or_else(|| USAGE.to_string())? } else { file };
    if args.next().is_some() {
        return Err(USAGE.to_string());
    }

    Ok(Some(RunArgs { file: PathBuf::from(file), jit }))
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
    let runner = std::thread::Builder::new()
        .name("kujo-runtime".to_string())
        .stack_size(EXECUTION_STACK_SIZE)
        .spawn(move || -> Result<(), String> {
            let mut vm = VM::new();
            for search_path in kujo::module::entry_script_search_paths(&args.file) {
                vm.add_module_search_path(search_path);
            }
            vm.set_jit_enabled(args.jit && std::env::var("DISABLE_JIT").is_err());

            let env = Arc::new(Mutex::new(Environment::new()));
            {
                let mut globals = env.lock().map_err(|error| error.to_string())?;
                for (name, value) in kujo::builtins::get_builtins() {
                    globals.set(name, value);
                }
                globals.set("null".to_string(), Value::Null);
            }
            vm.set_globals(env);

            match vm.execute_until_suspend(chunk)? {
                VmExecutionResult::Completed => Ok(()),
                VmExecutionResult::Suspended { .. } => vm.run_scheduler_until_complete_unbounded(),
            }
        })
        .map_err(|error| format!("Failed to start runtime worker: {error}"))?;

    runner.join().map_err(|_| "Runtime worker panicked".to_string())?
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
