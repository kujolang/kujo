fn main() -> std::process::ExitCode {
    kujo::utility::cli("jq", std::env::args_os().skip(1), true)
}
