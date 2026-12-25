//! Cold-start lowering for the static subset of the embedded utility plans.
//! Never consume stdin or commit output before deciding to use the full VM.
use std::{
    ffi::OsString,
    io::{self, Write},
    process::ExitCode,
};
#[cfg(target_os = "linux")]
mod disk;
mod records;

const LIMIT: usize = 8 << 20;

pub fn cli(tool: &'static str, args: impl Iterator<Item = OsString>, standalone: bool) -> ExitCode {
    let argv: Vec<_> = args.collect();
    // Capability, event, help and other extended modes always enter the VM.
    if !argv.first().is_some_and(|a| a.as_encoded_bytes().starts_with(b"--")) {
        let result = match tool {
            #[cfg(target_os = "linux")]
            "du" => disk::run(&argv),
            "awk" | "jq" => records::run(tool, &argv),
            _ => None,
        };
        if let Some(result) = result {
            return match result {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("{tool}: {err}");
                    ExitCode::from(if tool == "jq" { 5 } else { 1 })
                }
            };
        }
    }
    kujo::utility::cli(tool, argv.into_iter(), standalone)
}

fn output(bytes: &[u8]) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(bytes)?;
    out.flush()
}
