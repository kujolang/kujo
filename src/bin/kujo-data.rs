//! Trusted scripts only. Never silently accept options intended for the full CLI.
use std::path::PathBuf;

const USAGE: &str = "Usage: kujo-data run FILE [-- ARGS...] (trusted scripts only)";

fn main() {
    let mut args = std::env::args_os().skip(1);
    let command = args.next();
    if command.as_deref() == Some("--version".as_ref()) {
        println!("kujo-data {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if command.as_deref() == Some("--help".as_ref()) {
        println!("{USAGE}");
        return;
    }
    let file = args.next().map(PathBuf::from);
    if command.as_deref() != Some("run".as_ref())
        || file.as_ref().is_none_or(|p| {
            p.as_os_str().is_empty() || p.as_os_str().as_encoded_bytes().starts_with(b"-")
        })
        || args.next().is_some_and(|sep| sep != "--")
    {
        eprintln!("{USAGE}");
        std::process::exit(2);
    }
    let Ok(tail) = args.map(|s| s.into_string()).collect::<Result<Vec<_>, _>>() else {
        eprintln!("Script arguments must be UTF-8");
        std::process::exit(2);
    };
    // Publish argv before constructing the VM or starting any threads.
    std::env::set_var("KUJO_SCRIPT_ARGS_JSON", serde_json::to_string(&tail).unwrap());
    if tail.is_empty() {
        std::env::remove_var("KUJO_SCRIPT_ARGS");
    } else {
        std::env::set_var("KUJO_SCRIPT_ARGS", tail.join("\x1f"));
    }
    let file = file.unwrap();
    if let Err(message) = stacker::grow(64 * 1024 * 1024, || kujo::data_runner::run(&file)) {
        eprintln!("Error: {message}");
        std::process::exit(1);
    }
}
