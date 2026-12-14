//! Opt-in fd compatibility executable.
fn main() -> std::process::ExitCode {
    kujo::find::cli_from_process_args(std::env::args_os().skip(1), 1, "fd")
}
