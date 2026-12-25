#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    kujo::search::cli(std::env::args_os().skip(1), "rg")
}
