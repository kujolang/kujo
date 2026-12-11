use std::io::Write;
use std::process::{Command, Output, Stdio};

fn search(directory: &std::path::Path, args: &[&str], input: Option<&[u8]>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
    command.arg("grep");
    run(command, directory, args, input)
}

fn run(
    mut command: Command,
    directory: &std::path::Path,
    args: &[&str],
    input: Option<&[u8]>,
) -> Output {
    command
        .current_dir(directory)
        .env_remove("RIPGREP_CONFIG_PATH")
        .env_remove("RIPGREP_THREADS")
        .args(args)
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    if let Some(input) = input {
        child.stdin.take().unwrap().write_all(input).unwrap();
    }
    child.wait_with_output().unwrap()
}

#[test]
fn cli_searches_without_project_and_respects_ignore_and_delimiter() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path();
    std::fs::write(path.join(".ignore"), "private\n").unwrap();
    std::fs::write(path.join("private"), "match\n").unwrap();
    std::fs::write(path.join("visible"), "before\n--match\nafter\n").unwrap();
    let listed = search(path, &["--files"], None);
    assert!(listed.status.success());
    assert_eq!(listed.stdout, b"visible\n");
    let selected = search(path, &["-nC1", "--", "--match"], None);
    assert!(selected.status.success(), "{:?}", selected);
    assert_eq!(selected.stdout, b"visible-1-before\nvisible:2:--match\nvisible-3-after\n");
    let explicit = search(path, &["-F", "match", "private"], None);
    assert_eq!(explicit.stdout, b"match\n");
    assert_eq!(search(path, &["impossible"], None).status.code(), Some(1));
    assert_eq!(search(path, &["--unsupported-flag"], None).status.code(), Some(2));
}

#[test]
fn implicit_input_distinguishes_a_null_device_from_a_pipe() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path();
    std::fs::write(path.join("source"), "match from disk\n").unwrap();

    let from_disk = search(path, &["match"], None);
    assert!(from_disk.status.success(), "{from_disk:?}");
    assert_eq!(from_disk.stdout, b"source:match from disk\n");

    let from_pipe = search(path, &["match"], Some(b"match from stdin\n"));
    assert!(from_pipe.status.success(), "{from_pipe:?}");
    assert_eq!(from_pipe.stdout, b"match from stdin\n");
}

#[cfg(unix)]
#[test]
fn implicit_input_accepts_a_unix_socket() {
    use std::net::Shutdown;
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;

    let directory = tempfile::tempdir().unwrap();
    let (reader, mut writer) = UnixStream::pair().unwrap();
    writer.write_all(b"match from socket\n").unwrap();
    writer.shutdown(Shutdown::Write).unwrap();
    let reader: OwnedFd = reader.into();
    let result = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .args(["grep", "match"])
        .current_dir(directory.path())
        .env_remove("RIPGREP_CONFIG_PATH")
        .env_remove("RIPGREP_THREADS")
        .stdin(Stdio::from(reader))
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"match from socket\n");
}

#[test]
fn json_carries_raw_bytes_and_stdin_offsets() {
    let directory = tempfile::tempdir().unwrap();
    let result =
        search(directory.path(), &["--json", "-a", "match", "-"], Some(b"no\n\xffmatch\n"));
    assert!(result.status.success(), "{:?}", result);
    let values: Vec<serde_json::Value> = result
        .stdout
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice(line).unwrap())
        .collect();
    assert_eq!(values.len(), 4);
    assert_eq!(values[1]["data"]["path"]["text"], "<stdin>");
    assert_eq!(values[1]["data"]["lines"]["bytes"], "/21hdGNoCg==");
    assert_eq!(values[1]["data"]["absolute_offset"], 3);
    assert_eq!(values[1]["data"]["submatches"][0]["start"], 1);
}

#[test]
fn multiline_only_matching_and_replacement_keep_record_boundaries() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    let input = b"foo\nbar\n";
    let replaced = search(directory, &["-Ur", "x", r"foo\n", "-"], Some(input));
    assert!(replaced.status.success(), "{:?}", replaced);
    assert_eq!(replaced.stdout, b"x\n");
    let only = search(directory, &["-Uo", r"foo\n", "-"], Some(input));
    assert!(only.status.success(), "{:?}", only);
    assert_eq!(only.stdout, b"foo\n");
}

#[cfg(feature = "search-rg")]
#[test]
fn optional_executable_uses_same_command_path() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    std::fs::write(directory.join("source"), "skip\nTODO one\nTODO two\n").unwrap();
    let args = ["-nC1", "--sort=path", "TODO", "."];
    let builtin = search(directory, &args, None);
    let standalone = run(Command::new(env!("CARGO_BIN_EXE_rg")), directory, &args, None);
    assert!(builtin.status.success(), "{:?}", builtin);
    assert_eq!(builtin.stdout, standalone.stdout);
    assert_eq!(builtin.stderr, standalone.stderr);
    assert_eq!(builtin.status, standalone.status);
}

#[test]
fn literal_chunk_prefilter_keeps_offsets_after_split_records() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    let mut contents = b"ordinary line\n".repeat(60_000);
    let offset = contents.len();
    contents.extend_from_slice(b"literal-hit\n");
    std::fs::write(directory.join("long.txt"), contents).unwrap();

    let result = search(directory, &["-nbF", "literal-hit", "long.txt"], None);
    assert!(result.status.success(), "{:?}", result);
    assert_eq!(result.stdout, format!("60001:{offset}:literal-hit\n").as_bytes());
}

#[cfg(unix)]
#[test]
fn explicit_preprocessor_receives_literal_path_and_open_input() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    let filter = directory.join("trusted filter");
    std::fs::write(&filter, "#!/bin/sh\nprintf '%s\n' \"$1\"\ncat\n").unwrap();
    std::fs::set_permissions(&filter, std::fs::Permissions::from_mode(0o700)).unwrap();
    let name = "filename with ; punctuation.txt";
    std::fs::write(directory.join(name), "original\n").unwrap();
    let result = search(
        directory,
        &["--pre", filter.to_str().unwrap(), "--pre-glob", "*.txt", "filename|original", name],
        None,
    );
    assert!(result.status.success(), "{:?}", result);
    assert_eq!(result.stdout, format!("{name}\noriginal\n").as_bytes());

    let result =
        search(directory, &["--pre", filter.to_str().unwrap(), "--no-pre", "filename", name], None);
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
}
