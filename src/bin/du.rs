fn main() -> std::process::ExitCode {
    kujo::utility::cli("du", std::env::args_os().skip(1), true)
}
