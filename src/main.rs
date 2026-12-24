// Native utility dispatch runs before loading the language CLI.
#![allow(clippy::all)]

#[cfg(all(kujo_deferred_cli, not(kujo_exec_launcher)))]
mod runtime_image;
#[cfg(kujo_exec_launcher)]
#[path = "runtime_exec.rs"]
mod runtime_image;
mod utility_entry;

use std::{io::Write, process::ExitCode};

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    match args.next().as_deref() {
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
            #[cfg(kujo_exec_launcher)]
            if let Some(status) = kujo::find::try_simple_cli(args, "kujo find") {
                return ExitCode::from(status);
            }
            #[cfg(not(kujo_exec_launcher))]
            return kujo::find::cli_from_process_args(args, 2, "kujo find");
        }
        Some(command) if (command == "--version" || command == "-V") && args.next().is_none() => {
            let version = concat!("kujo ", env!("CARGO_PKG_VERSION"), "\n");
            let _ = std::io::stdout().lock().write_all(version.as_bytes());
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    #[cfg(kujo_deferred_cli)]
    return match runtime_image::run(0) {
        Ok(status) => ExitCode::from(status),
        Err(error) => {
            eprintln!("Error loading Kujo runtime: {error}");
            ExitCode::from(6)
        }
    };

    #[cfg(not(kujo_deferred_cli))]
    {
        kujo::runtime_cli::run();
        ExitCode::SUCCESS
    }
}
