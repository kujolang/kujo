//! Opt-in fd compatibility executable.
fn main() -> std::process::ExitCode {
    kujo::find::cli(std::env::args_os().skip(1), "fd")
}
