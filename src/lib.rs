// File: src/lib.rs
//
// Library interface for the Kujo interpreter.
// Exposes modules for integration testing and external use.
#![allow(clippy::all)]
#![forbid(unsafe_code)]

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
pub mod find;
pub mod formatter;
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

pub(crate) fn installed_exe() -> std::io::Result<std::path::PathBuf> {
    std::env::current_exe()
}
