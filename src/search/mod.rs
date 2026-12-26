//! Byte-oriented matching, streaming search and filesystem selection.

mod args;
mod command;
mod context;
mod generate;
mod input;
#[cfg(target_os = "linux")]
mod literal_file;
#[cfg(target_os = "linux")]
mod miss_cache;
mod presentation;
mod probe;
#[cfg(target_os = "linux")]
mod raw_walk;
mod scan;
pub mod walk;
#[cfg(target_os = "linux")]
mod watch;

pub use command::cli;
pub use context::Context;
pub use input::reader as decode_input;
#[cfg(target_os = "linux")]
pub use literal_file::try_literal_file;
pub use scan::{
    content as record_content, scan, MatchCase, Matcher, PatternOptions, Record, RegexEngine,
    ScanOptions, ScanStats,
};
