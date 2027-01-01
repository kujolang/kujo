// File: src/lib.rs
//
// Library interface for the Kujo interpreter.
// Exposes modules for integration testing and external use.
#![allow(clippy::all)]
#![forbid(unsafe_code)]
// Helpers of the builtins that wasm32 leaves out have no callers there.
#![cfg_attr(target_family = "wasm", allow(dead_code, unused_imports, unused_variables))]

#[cfg(all(target_family = "wasm", not(feature = "runtime-wasm")))]
compile_error!(
    "WebAssembly support is experimental: build the library with \
     `--no-default-features --features runtime-wasm`"
);
#[cfg(all(
    target_family = "wasm",
    any(
        feature = "runtime-network",
        feature = "runtime-db",
        feature = "runtime-image",
        feature = "runtime-pdf",
        feature = "runtime-archive",
        feature = "data-runner"
    )
))]
compile_error!("only the `runtime-wasm` feature is supported on WebAssembly");

#[cfg(not(target_family = "wasm"))]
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
pub mod embedding;
pub mod errors;
#[cfg(not(target_family = "wasm"))]
pub mod find;
pub mod formatter;
#[cfg(not(target_family = "wasm"))]
pub mod http_request_utils;
pub mod interpreter;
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
mod native_scalar;
#[cfg(feature = "runtime-network")]
pub mod network_policy;
pub mod optimizer;
pub mod package_workflow;
pub mod parser;
pub mod path_security;
#[cfg(feature = "runtime-network")]
mod process_lifetime;
#[cfg(not(target_family = "wasm"))]
pub mod repl;
pub mod reserved_names;
#[doc(hidden)]
#[cfg(feature = "runtime-network")]
pub mod runtime_cli;
pub mod runtime_limits;
#[cfg(not(target_family = "wasm"))]
pub mod search;
#[cfg(not(target_family = "wasm"))]
pub mod serve_http;
pub mod type_checker;
#[cfg(feature = "runtime-network")]
mod upgrade;
pub mod utility;
pub mod vm;
pub mod workflow_pack;
#[cfg(feature = "runtime-archive")]
mod zip_compat;

pub(crate) fn installed_exe() -> std::io::Result<std::path::PathBuf> {
    std::env::current_exe()
}
