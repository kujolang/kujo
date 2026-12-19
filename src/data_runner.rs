//! One-shot VM runner for trusted batch jobs. The normal Kujo binary and
//! embedders retain their existing CLI, library and execution contracts.
use crate::{
    compiler::Compiler,
    lexer, module, parser,
    vm::{VmExecutionResult, VM},
};
use std::{path::Path, time::Duration};

/// Run one source file in a fresh VM without retaining globals after exit.
pub fn run(file: &Path) -> Result<(), String> {
    let filename = file.to_string_lossy();
    let source = parser::read_source_file(file).map_err(|error| match error {
        parser::SourceReadError::Io(error) => format!("{filename}: {error}"),
        parser::SourceReadError::TooLarge(error) => {
            error.to_diagnostic(Some(&filename)).render_human()
        }
    })?;
    let tokens = lexer::tokenize_with_file(&source, Some(&filename)).map_err(|errors| {
        errors
            .iter()
            .take(8)
            .map(|e| e.to_diagnostic().render_human())
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    let parsed = parser::Parser::new(tokens).parse_without_ast_spans();
    if !parsed.diagnostics.is_empty() {
        return Err(parsed
            .diagnostics
            .iter()
            .take(8)
            .map(|e| e.to_diagnostic(Some(&filename)).render_human())
            .collect::<Vec<_>>()
            .join("\n"));
    }
    let chunk = Compiler::new().compile(&parsed.stmts)?;
    drop((source, parsed));
    let mut vm = VM::new_for_script();
    vm.disposable_cli = true;
    for dir in module::entry_script_search_paths(file) {
        vm.add_module_search_path(dir);
    }
    match vm.execute_until_suspend(chunk)? {
        VmExecutionResult::Completed => Ok(()),
        VmExecutionResult::Suspended { .. } => {
            vm.run_scheduler_until_complete_with_timeout(Duration::from_secs(120))
        }
    }
}
