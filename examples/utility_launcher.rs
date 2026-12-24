//! Optional Linux package entry. Build with scripts/build_utility_launchers.sh.
//! Keep the static CLI and its dynamically linked Kujo runtime in one prefix.
#[cfg(kujo_deferred_cli)]
#[path = "../src/utility_entry/mod.rs"]
mod utility_entry;

#[cfg(kujo_deferred_cli)]
mod runtime_image {
    use std::{env, io, os::unix::process::CommandExt, process::Command};

    pub(super) fn run(command: u8) -> io::Result<u8> {
        // Resolve from the installed executable even when invoked via symlink.
        // Never search PATH, argv[0], the working directory or a system tool.
        let exe = env::current_exe()?;
        let bin = exe.parent().filter(|p| p.ends_with("bin")).ok_or_else(|| {
            io::Error::other("install the utility package with bin and libexec together")
        })?;
        let name = match command {
            0..=3 => "kujo",
            4 => "du",
            5 => "awk",
            6 => "jq",
            _ => return Err(io::Error::other("invalid utility entry")),
        };
        let engine = bin.with_file_name("libexec").join("kujolang").join(name);
        let mut args = env::args_os();
        let mut process = Command::new(engine);
        if let Some(program) = args.next() {
            process.arg0(program);
        }
        Err(process.args(args).exec())
    }
}

#[cfg(kujo_deferred_cli)]
fn main() -> std::process::ExitCode {
    use std::{env, process::ExitCode};
    let Ok(exe) = env::current_exe() else { return ExitCode::from(6) };
    let mut args = env::args_os().skip(1);
    let name = exe.file_name().and_then(|p| p.to_str());
    let standalone = name != Some("kujo");
    let command = if standalone { None } else { args.next() };
    let tool = if standalone { name } else { command.as_deref().and_then(|s| s.to_str()) };
    match tool {
        Some("du") => utility_entry::cli("du", args, standalone),
        Some("awk") => utility_entry::cli("awk", args, standalone),
        Some("jq") => utility_entry::cli("jq", args, standalone),
        _ if !standalone => match runtime_image::run(0) {
            Ok(status) => ExitCode::from(status),
            Err(err) => {
                eprintln!("Error loading Kujo runtime: {err}");
                ExitCode::from(6)
            }
        },
        _ => {
            eprintln!("Use scripts/build_utility_launchers.sh to assemble the Linux package");
            ExitCode::from(2)
        }
    }
}

#[cfg(not(kujo_deferred_cli))]
fn main() -> std::process::ExitCode {
    eprintln!("The utility launcher package requires a release Linux GNU deferred CLI build");
    std::process::ExitCode::from(2)
}
