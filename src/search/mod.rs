//! Byte-oriented matching, streaming search and filesystem selection.

mod args;
mod command;
#[cfg(any(target_os = "linux", all(test, unix)))]
mod write_behind;
mod context;
mod generate;
mod input;
mod presentation;
mod probe;
#[cfg(target_os = "linux")]
mod raw_walk;
mod scan;
pub mod walk;

pub use command::cli;
pub use context::Context;
pub use input::reader as decode_input;
pub use scan::{
    content as record_content, scan, MatchCase, Matcher, PatternOptions, Record, RegexEngine,
    ScanOptions, ScanStats,
};
