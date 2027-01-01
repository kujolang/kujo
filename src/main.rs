// Native utility dispatch runs before loading the language CLI.
#![allow(clippy::all)]
#![forbid(unsafe_code)]
mod tiny;
mod utility_entry;

use std::{io::Write, process::ExitCode};

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    match args.next().as_deref() {
        Some(command) if command.to_str().is_some_and(tiny::known) => {
            return tiny::cli(command.to_str().unwrap(), args)
        }
        Some(command) if command == "du" => return utility_entry::cli("du", args, false),
        Some(command) if command == "awk" => return utility_entry::cli("awk", args, false),
        Some(command) if command == "jq" => return utility_entry::cli("jq", args, false),
        Some(command) if command == "grep" => {
            #[cfg(target_os = "linux")]
            if let Some(status) = kujo::search::try_literal_file(std::env::args_os().skip(2)) {
                return status;
            }
            return kujo::search::cli(args, "kujo grep");
        }
        Some(command) if command == "find" => {
            if std::env::args_os().nth(2).is_some_and(|s| s == "--tiny") {
                return tiny::find(args.skip(1));
            }
            return kujo::find::cli_from_process_args(args, 2, "kujo find");
        }
        Some(command) if (command == "--version" || command == "-V") && args.next().is_none() => {
            let version = concat!("kujo ", env!("CARGO_PKG_VERSION"), "\n");
            let _ = std::io::stdout().lock().write_all(version.as_bytes());
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    kujo::runtime_cli::run();
    ExitCode::SUCCESS
}
