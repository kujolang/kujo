#[path = "../utility_entry/mod.rs"]
mod utility_entry;

fn main() -> std::process::ExitCode {
    utility_entry::cli("jq", std::env::args_os().skip(1), true)
}
