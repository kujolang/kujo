// File: src/lib.rs
//
// Library interface for the Kujo interpreter.
// Exposes modules for integration testing and external use.
#![allow(clippy::all)]

pub mod agent_project;
pub mod analyzed_program;
pub mod ast;
pub mod benchmarks;
pub mod builtins;
pub mod bytecode;
pub mod cli_output;
pub mod compiler;
#[cfg(feature = "data-runner")]
pub mod data_runner;
pub mod doc_generator;
pub mod docgen;
#[cfg(feature = "runtime-network")]
mod ecosystem_golden_path;
pub mod errors;
pub mod find;
pub mod formatter;
pub mod http_request_utils;
pub mod interpreter;
#[cfg(feature = "runtime-jit")]
pub mod jit;
#[cfg(not(feature = "runtime-jit"))]
#[path = "jit_disabled.rs"]
pub mod jit;
pub mod lexer;
pub mod linter;
pub mod lsp_code_actions;
pub mod lsp_completion;
pub mod lsp_definition;
pub mod lsp_diagnostics;
pub mod lsp_hover;
pub mod lsp_references;
pub mod lsp_rename;
pub mod lsp_server;
#[cfg(feature = "runtime-network")]
mod mcp_make;
pub mod module;
mod native_api;
#[cfg(feature = "runtime-jit")]
mod native_owned;
mod native_scalar;
#[cfg(feature = "runtime-network")]
pub mod network_policy;
pub mod optimizer;
pub mod package_workflow;
pub mod parser;
pub mod path_security;
#[cfg(feature = "runtime-network")]
mod process_lifetime;
pub mod repl;
pub mod reserved_names;
#[doc(hidden)]
#[cfg(feature = "runtime-network")]
pub mod runtime_cli;
pub mod runtime_limits;
pub mod search;
pub mod serve_http;
pub mod type_checker;
#[cfg(feature = "runtime-network")]
mod upgrade;
pub mod utility;
pub mod vm;
pub mod workflow_pack;
#[cfg(feature = "runtime-archive")]
mod zip_compat;

#[cfg(kujo_runtime_image)]
#[no_mangle]
extern "C" fn kujo_runtime_cli_v2(command: u8) -> u8 {
    // Keep a Rust unwind within the runtime image and return the usual
    // process status for an uncaught Rust panic.
    std::panic::catch_unwind(|| {
        if command == 0 {
            runtime_cli::run();
            return 0;
        }
        // The launcher encodes the tool and whether argv includes a subcommand.
        let tool = match command {
            1 | 4 => "du",
            2 | 5 => "awk",
            3 | 6 => "jq",
            _ => return 6,
        };
        let standalone = command > 3;
        let status = utility::status(
            tool,
            std::env::args_os().skip(if standalone { 1 } else { 2 }),
            standalone,
        );
        // The image owns a separate stdout buffer. Its destructor doesn't run
        // when control returns to the launcher, so flush NUL and partial lines.
        if std::io::Write::flush(&mut std::io::stdout()).is_err() && status == 0 {
            return 5;
        }
        status
    })
    .unwrap_or(101)
}

// The private executable image receives the install path from the launcher,
// which resolves its own inode before exec, ignoring the caller's argv[0].
pub(crate) fn installed_exe() -> std::io::Result<std::path::PathBuf> {
    #[cfg(kujo_embedded_bin)]
    return std::env::args_os()
        .next()
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| std::io::Error::other("missing launcher path"));

    #[cfg(not(kujo_embedded_bin))]
    std::env::current_exe()
}
