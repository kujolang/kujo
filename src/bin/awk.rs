fn main() -> std::process::ExitCode {
    kujo::utility::cli("awk", std::env::args_os().skip(1), true)
}
