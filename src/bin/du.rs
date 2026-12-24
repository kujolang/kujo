#[cfg(kujo_deferred_cli)]
#[path = "../runtime_image.rs"]
mod runtime_image;
#[path = "../utility_entry/mod.rs"]
mod utility_entry;

fn main() -> std::process::ExitCode {
    utility_entry::cli("du", std::env::args_os().skip(1), true)
}
