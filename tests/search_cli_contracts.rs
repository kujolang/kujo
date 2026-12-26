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

    std::fs::create_dir(path.join("-")).unwrap();
    for args in [&["-j2", "match"][..], &["-j2", "match", "-"][..]] {
        let from_pipe = search(path, args, Some(b"match from stdin\n"));
        assert!(from_pipe.status.success(), "{from_pipe:?}");
        assert_eq!(from_pipe.stdout, b"match from stdin\n");
    }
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

#[cfg(target_os = "linux")]
#[test]
fn serial_raw_walk_matches_the_standard_walk_and_skips_stdout_aliases() {
    // Default builds only provide kujo. The feature-enabled suite also
    // tests the standalone executable against the same search engine.
    let command = || {
        #[cfg(feature = "search-rg")]
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_rg"));
        #[cfg(not(feature = "search-rg"))]
        let mut cmd = {
            let mut kujo = Command::new(env!("CARGO_BIN_EXE_kujo"));
            kujo.arg("grep");
            kujo
        };
        cmd.env_remove("RIPGREP_CONFIG_PATH").env_remove("RIPGREP_THREADS");
        cmd
    };
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let tree = root.join("tree");
    std::fs::create_dir_all(tree.join("nested")).unwrap();
    std::fs::write(tree.join("nested/data"), b"needle\nother\n").unwrap();
    std::fs::write(tree.join(".hidden"), b"needle\n").unwrap();
    std::fs::write(tree.join("empty"), b"").unwrap();
    std::os::unix::fs::symlink("nested", tree.join("link")).unwrap();

    for mode in ["-Fl", "-Fc"] {
        let args = ["-j1", "--no-ignore", mode, "needle", tree.to_str().unwrap()];
        let mut ordinary = command();
        ordinary.env("KUJO_EXPERIMENT_RAW_DIRECTORY_WALK", "0");
        let mut raw = command();
        raw.env("KUJO_EXPERIMENT_RAW_DIRECTORY_WALK", "1");
        let ordinary = run(ordinary, root, &args, None);
        let raw = run(raw, root, &args, None);
        assert_eq!(raw.status, ordinary.status);
        assert_eq!(raw.stdout, ordinary.stdout);
        assert_eq!(raw.stderr, ordinary.stderr);
    }

    let destination = root.join("output");
    let output =
        std::fs::OpenOptions::new().create_new(true).append(true).open(&destination).unwrap();
    std::fs::write(&destination, b"needle\n").unwrap();
    std::fs::hard_link(&destination, tree.join("alias")).unwrap();
    let result = command()
        .env("KUJO_EXPERIMENT_RAW_DIRECTORY_WALK", "1")
        .args(["-j1", "--no-ignore", "-Fl", "needle", tree.to_str().unwrap()])
        .stdin(Stdio::null())
        .stdout(Stdio::from(output))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let expected = format!("needle\n{}\n", tree.join("nested/data").display());
    assert_eq!(std::fs::read(&destination).unwrap(), expected.as_bytes());
}

#[test]
fn recursive_fixed_counts_preserve_binary_bom_and_include_zero_output() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let tree = root.join("tree");
    std::fs::create_dir(&tree).unwrap();
    std::fs::write(tree.join("ascii"), b"needle needle\nother\nneedle").unwrap();
    std::fs::write(tree.join("binary"), b"needle\nno\0text\n").unwrap();
    let utf16: Vec<_> = [0xff, 0xfe]
        .into_iter()
        .chain("needle\n".encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    std::fs::write(tree.join("bom"), utf16).unwrap();
    std::fs::write(tree.join("empty"), b"").unwrap();

    let result = search(
        root,
        &["-j1", "-Fc", "--null", "--include-zero", "--sort", "path", "needle", "tree"],
        None,
    );
    assert!(result.status.success(), "{result:?}");
    let records: Vec<_> = result.stdout.split_inclusive(|&b| b == b'\n').collect();
    let mut expected =
        [b"tree/ascii\x002\n".to_vec(), b"tree/bom\x001\n".to_vec(), b"tree/empty\x000\n".to_vec()];
    if cfg!(windows) {
        for line in &mut expected {
            line[4] = b'\\';
        }
    }
    assert_eq!(records, expected.each_ref().map(Vec::as_slice));

    let stats = search(root, &["-j1", "-Fc", "--stats", "needle", "tree"], None);
    assert!(stats.status.success(), "{stats:?}");
    let stats = std::str::from_utf8(&stats.stdout).unwrap();
    assert!(stats.contains("\n4 files searched\n"), "{stats}");
    assert!(!stats.contains("binary"), "{stats}");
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

#[cfg(unix)]
fn write_search_helper(directory: &std::path::Path, body: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let helper = directory.join("helper");
    std::fs::write(&helper, format!("#!/bin/sh\n{body}")).unwrap();
    std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
    helper
}

#[cfg(unix)]
#[test]
fn preprocessor_failure_preserves_output_and_bounds_diagnostics_on_early_close() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    let helper = write_search_helper(
        directory,
        &format!(
            "printf 'needle\\n'\nprintf 'helper failure\\n' >&2\nprintf '%s' '{}' >&2\nexit 7\n",
            "x".repeat(64 * 1024),
        ),
    );
    std::fs::write(directory.join("sample"), "input\n").unwrap();
    std::fs::write(directory.join("another"), "input\n").unwrap();
    let helper = helper.to_str().unwrap();
    for (args, expected) in [
        (vec!["-j1", "needle", "sample"], &b"needle\n"[..]),
        (vec!["-m1", "needle", "sample"], &b"needle\n"[..]),
        (vec!["-l", "needle", "sample"], &b"sample\n"[..]),
        (
            vec!["-j2", "-m1", "needle", "sample", "another"],
            &b"sample:needle\nanother:needle\n"[..],
        ),
    ] {
        let arguments: Vec<_> = ["--pre", helper].into_iter().chain(args).collect();
        let output = search(directory, &arguments, None);
        assert_eq!(output.status.code(), Some(2));
        let ordered_lines = |bytes: &[u8]| {
            let mut lines: Vec<_> =
                bytes.split(|&byte| byte == b'\n').map(<[u8]>::to_vec).collect();
            lines.sort();
            lines
        };
        assert_eq!(ordered_lines(&output.stdout), ordered_lines(expected));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("helper failure"), "{stderr}");
        assert!(stderr.contains("[stderr truncated]"));
        assert!(output.stderr.len() <= 34 * 1024);
    }
}

#[cfg(unix)]
#[test]
fn leader_exit_closes_inherited_helper_pipes() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    let helper = write_search_helper(
        directory,
        "(sleep 1; printf 'needle from descendant\\n') &\nprintf 'needle from leader\\n'\n",
    );
    std::fs::write(directory.join("sample"), "input\n").unwrap();
    let result = search(directory, &["--pre", helper.to_str().unwrap(), "needle", "sample"], None);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"needle from leader\n");
    assert!(result.stderr.is_empty());
}

#[cfg(unix)]
#[test]
fn preprocessor_cleanup_preserves_broken_stdout_pipe() {
    let directory = tempfile::tempdir().unwrap();
    let directory = directory.path();
    let helper = write_search_helper(
        directory,
        "printf 'needle\\n'\nprintf 'helper would fail\\n' >&2\nsleep 1\nexit 7\n",
    );
    std::fs::write(directory.join("sample"), "input\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(directory)
        .env_remove("RIPGREP_CONFIG_PATH")
        .env_remove("RIPGREP_THREADS")
        .args(["grep", "--pre", helper.to_str().unwrap(), "--line-buffered", "needle", "sample"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let result = child.wait_with_output().unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stderr.is_empty());
}

#[test]
fn search_generates_manual_and_shell_completion_entries() {
    let directory = tempfile::tempdir().unwrap();
    for (kind, marker) in [
        ("man", ".SH SYNOPSIS"),
        ("complete-bash", "complete -o default"),
        ("complete-zsh", "#compdef kujo"),
        ("complete-fish", "complete -c kujo"),
        ("complete-powershell", "Register-ArgumentCompleter"),
        ("complete-nushell", "export extern \"kujo grep\""),
    ] {
        let output = search(directory.path(), &["--generate", kind], None);
        assert!(output.status.success(), "{kind}: {output:?}");
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains(marker), "{kind}: missing {marker}");
        assert!(text.contains("regexp"), "{kind}: missing search options");
    }
}

#[test]
fn search_debug_and_trace_add_stderr_diagnostics_without_changing_matches() {
    let directory = tempfile::tempdir().unwrap();
    for (flags, expected) in [
        (&["--debug"][..], "DEBUG|"),
        (&["--trace"][..], "TRACE|"),
        (&["--trace", "--debug"][..], "DEBUG|"),
    ] {
        let args: Vec<_> = flags.iter().copied().chain(["TODO", "-"]).collect();
        let output = search(directory.path(), &args, Some(b"TODO\n"));
        assert!(output.status.success());
        assert_eq!(output.stdout, b"TODO\n");
        let diagnostics = String::from_utf8(output.stderr).unwrap();
        assert!(diagnostics.contains(expected), "{diagnostics:?}");
        assert_eq!(diagnostics.contains("TRACE|"), expected == "TRACE|");
    }
}

#[cfg(unix)]
#[test]
fn interrupts_cancel_active_helper_process_groups() {
    use rustix::process::{kill_process, Pid, Signal};
    use std::time::{Duration, Instant};

    for (signal, status) in [(Signal::INT, 130), (Signal::TERM, 143)] {
        let directory = tempfile::tempdir().unwrap();
        let directory = directory.path();
        let helper = write_search_helper(
            directory,
            "(sleep 1; printf complete > descendant-finished) &\nprintf ready > helper-ready\nwait\n",
        );
        std::fs::write(directory.join("sample"), "input\n").unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(directory)
            .env_remove("RIPGREP_CONFIG_PATH")
            .env_remove("RIPGREP_THREADS")
            .args(["grep", "--pre", helper.to_str().unwrap(), "needle", "sample"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !directory.join("helper-ready").exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        if !directory.join("helper-ready").exists() {
            panic!("search helper did not start: {:?}", child.wait_with_output().unwrap());
        }
        kill_process(Pid::from_child(&child), signal).unwrap();
        let result = child.wait_with_output().unwrap();
        assert_eq!(result.status.code(), Some(status), "{result:?}");
        assert!(result.stderr.is_empty(), "{result:?}");
        // The helper's orphan would write this after its natural deadline.
        std::thread::sleep(Duration::from_millis(1100));
        assert!(!directory.join("descendant-finished").exists());
    }
}

#[test]
fn parallel_output_preserves_complete_records_after_spool_rollover() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let names = ["first", "second", "third", "fourth", "fifth", "sixth"];
    for (index, name) in names.into_iter().enumerate() {
        let records = if index % 3 == 0 {
            let records = format!("{name} needle {}\n", "x".repeat(152)).repeat(28_000);
            assert!(records.len() > 4 * 1024 * 1024);
            records
        } else {
            format!("{name} needle\n")
        };
        std::fs::write(root.join(name), records).unwrap();
    }
    let run = |threads| {
        let args: Vec<_> = [threads, "-Fn", "needle"].into_iter().chain(names).collect();
        let output = search(root, &args, None);
        assert!(output.status.success(), "{:?}", output.stderr);
        assert!(output.stderr.is_empty());
        output.stdout
    };
    let serial = run("-j1");
    assert_eq!(serial, run("-j2"));

    let recursive = search(root, &["-j2", "-Fn", "needle"], None);
    assert!(recursive.status.success(), "{:?}", recursive.stderr);
    assert!(recursive.stderr.is_empty());
    let mut records: Vec<_> = recursive.stdout.split_inclusive(|byte| *byte == b'\n').collect();
    let mut expected: Vec<_> = serial.split_inclusive(|byte| *byte == b'\n').collect();
    records.sort_unstable();
    expected.sort_unstable();
    assert_eq!(records.len(), expected.len());
    assert!(records == expected, "recursive search changed record bytes");
}

#[cfg(unix)]
#[test]
fn parallel_tree_keeps_match_status_when_stdout_closes() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let records = b"hello needle in a matching record\n".repeat(8_000);
    std::fs::write(root.join("first.txt"), &records).unwrap();
    std::fs::write(root.join("second.txt"), &records).unwrap();

    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .args(["grep", "-j4", "-F", "needle", "."])
        .current_dir(root)
        .env_remove("RIPGREP_CONFIG_PATH")
        .env_remove("RIPGREP_THREADS")
        .stdin(Stdio::null())
        .stdout(Stdio::from(writer))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[cfg(target_os = "linux")]
#[test]
fn uncached_numbered_tree_matches_serial_across_boundaries_and_ignores() {
    use std::fs::{create_dir, write};
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("src");
    create_dir(&root).unwrap();
    write(root.join(".ignore"), "*.skip\n").unwrap();
    for i in 0..12 {
        let dir = root.join(i.to_string());
        create_dir(&dir).unwrap();
        write(dir.join(".ignore"), "excluded\n").unwrap();
        for name in ["excluded", "a.skip", ".hidden"] {
            write(dir.join(name), "X_tail\n").unwrap();
        }
        write(dir.join("empty"), []).unwrap();
        write(dir.join("miss"), b"no\nmatch").unwrap();
        write(dir.join("binary"), b"abc\0X_tail\n").unwrap();
        write(dir.join("short"), b"X").unwrap();
        write(dir.join("bom"), b"\xff\xfeX\0_\0t\0a\0i\0l\0").unwrap();
        let mut bytes = b"abc\n".repeat(16384);
        bytes.extend_from_slice(b"X_tail\nno\nX_tail");
        write(dir.join("split"), bytes).unwrap();
        let mut large = b"abc\n".repeat(65537);
        large.extend_from_slice(b"X_tail\n");
        write(dir.join("late"), large).unwrap();
        symlink("split", dir.join("link")).unwrap();
    }
    for pattern in ["X_tail", "[A-Z]+_tail"] {
        let collect = |jobs| {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_kujo"));
            cmd.arg("grep").env_remove("KUJO_GREP_CACHE").env_remove("KUJO_GREP_WATCH");
            let out = run(cmd, tmp.path(), &[jobs, "-n", pattern, "src"], None);
            assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
            let mut rows: Vec<_> =
                String::from_utf8(out.stdout).unwrap().lines().map(str::to_owned).collect();
            rows.sort();
            rows
        };
        let expected = collect("-j1");
        assert_eq!(expected.len(), 48);
        assert_eq!(collect("-j4"), expected);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn inverted_streaming_search_keeps_files_without_the_literal() {
    let tmp = tempfile::tempdir().unwrap();
    for i in 0..12 {
        let dir = tmp.path().join(i.to_string());
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("miss"), "keep this line\n").unwrap();
    }
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kujo"));
    cmd.arg("grep").env_remove("KUJO_GREP_CACHE").env_remove("KUJO_GREP_WATCH");
    let out = run(cmd, tmp.path(), &["-j4", "-n", "-v", "needle", "."], None);
    assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.lines().count(), 12);
    assert!(text.lines().all(|line| line.ends_with("/miss:1:keep this line")));
}

#[cfg(unix)]
#[test]
fn rooted_rules_keep_precedence_in_a_single_subtree() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    std::fs::create_dir(root.join(".git")).unwrap();
    std::fs::create_dir(root.join("scan")).unwrap();
    std::fs::create_dir(root.join("outside")).unwrap();
    std::fs::write(
        root.join(".gitignore"),
        "/outside/omit.txt\n/scan/skip.txt\n*.tmp\n!/scan/keep.tmp\n",
    )
    .unwrap();
    for name in ["scan/keep.tmp", "scan/keep.txt", "scan/skip.txt", "outside/omit.txt"] {
        std::fs::write(root.join(name), "needle\n").unwrap();
    }
    let relative = search(&root, &["--files", "--sort=path", "scan"], None);
    assert!(relative.status.success() && relative.stderr.is_empty());
    assert_eq!(relative.stdout, b"scan/keep.tmp\nscan/keep.txt\n");

    let target = root.join("scan");
    let output = search(&root, &["-j4", "-Fl", "needle", target.to_str().unwrap()], None);
    assert!(output.status.success() && output.stderr.is_empty());
    let mut records: Vec<_> =
        output.stdout.strip_suffix(b"\n").unwrap().split(|byte| *byte == b'\n').collect();
    records.sort();
    let expected = [target.join("keep.tmp"), target.join("keep.txt")];
    assert_eq!(records, expected.each_ref().map(|path| path.as_os_str().as_encoded_bytes()));
}

#[cfg(target_os = "linux")]
#[test]
fn discarded_literal_output_preserves_status_and_other_input_errors() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("input"), "hit\n").unwrap();
    let discard = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(dir.path())
            .env_remove("RIPGREP_CONFIG_PATH")
            .args(["grep", "-F"])
            .args(args)
            .stdout(Stdio::null())
            .output()
            .unwrap()
    };
    assert_eq!(discard(&["hit", "input"]).status.code(), Some(0));
    assert_eq!(discard(&["miss", "input"]).status.code(), Some(1));
    let error = discard(&["hit", "input", "absent"]);
    assert_eq!(error.status.code(), Some(2));
    assert!(!error.stderr.is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn literal_regular_output_matches_streaming_output() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("out");
    for data in [
        b"hit hit\r\nmiss\nhit\n".as_slice(),
        b"miss\n",
        b"hit",
        b"\xef\xbb\xbfhit\n",
        b"hit\0miss\n",
    ] {
        std::fs::write(dir.path().join("input"), data).unwrap();
        let expected = search(dir.path(), &["-F", "hit", "input"], None);
        let result = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(dir.path())
            .env_remove("RIPGREP_CONFIG_PATH")
            .args(["grep", "-F", "hit", "input"])
            .stdout(std::fs::File::create(&path).unwrap())
            .output()
            .unwrap();
        assert_eq!(result.status, expected.status);
        assert_eq!(result.stderr, expected.stderr);
        assert_eq!(std::fs::read(&path).unwrap(), expected.stdout);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn cached_tree_queries_follow_updates_ignore_rules_and_exit_status() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path();
    let cache = path.join("cache");
    let tree = path.join("tree");
    std::fs::create_dir(&cache).unwrap();
    std::fs::set_permissions(&cache, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::create_dir(&tree).unwrap();
    let query = |pattern: &str, extra: &[&str]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.arg("grep").env("KUJO_GREP_CACHE", &cache).args(extra);
        run(command, path, &["-j2", "-n", pattern, "tree"], None)
    };
    let pattern = "[A-Z]+_end";
    std::fs::write(tree.join("one"), "123_end\n").unwrap();
    assert_eq!(query(pattern, &[]).status.code(), Some(1));
    std::fs::write(tree.join("one"), "ABC_end\n").unwrap();
    assert_eq!(query(pattern, &[]).stdout, b"tree/one:1:ABC_end\n");
    std::fs::write(tree.join(".ignore"), "one\n").unwrap();
    std::fs::write(tree.join("two"), "abc_end\n").unwrap();
    assert_eq!(query(pattern, &[]).status.code(), Some(1));
    assert_eq!(query(pattern, &["-i"]).stdout, b"tree/two:1:abc_end\n");
    assert_eq!(query(pattern, &["-v"]).stdout, b"tree/two:1:abc_end\n");
    assert_eq!(query("[", &[]).status.code(), Some(2));
}

#[cfg(target_os = "linux")]
#[test]
fn watched_query_expires_when_a_missed_file_becomes_a_match() {
    use std::io::{BufRead, BufReader};
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, Instant};

    let temp = tempfile::tempdir_in("/tmp").unwrap();
    let tree = temp.path().join("tree");
    let cache = temp.path().join("cache");
    std::fs::create_dir(&tree).unwrap();
    std::fs::create_dir(&cache).unwrap();
    std::fs::set_permissions(&cache, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::write(tree.join("one"), "old\n").unwrap();
    std::fs::write(tree.join("two"), "new\n").unwrap();
    let cmd = |mode, pattern| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_kujo"));
        c.current_dir(temp.path())
            .env_remove("RIPGREP_CONFIG_PATH")
            .env_remove("RIPGREP_THREADS")
            .env("KUJO_GREP_WATCH", mode)
            .env("KUJO_GREP_CACHE", &cache)
            .args(["grep", "-j2", "-n", pattern, "tree"])
            .stdin(Stdio::null());
        c
    };
    let mut child =
        cmd("serve", "old").stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
    let mut line = String::new();
    BufReader::new(child.stderr.take().unwrap()).read_line(&mut line).unwrap();
    assert!(line.contains("watching until"), "{line}");
    let before = cmd("use", "old").output().unwrap();
    let other = cmd("use", "new").output().unwrap();
    std::fs::write(tree.join("two"), "old\n").unwrap();
    let after = cmd("use", "old").output().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while child.try_wait().unwrap().is_none() && Instant::now() < deadline {
        std::thread::yield_now();
    }
    if child.try_wait().unwrap().is_none() {
        child.kill().unwrap();
    }
    assert!(child.wait().unwrap().success());
    assert_eq!(before.stdout, b"tree/one:1:old\n");
    assert_eq!(other.stdout, b"tree/two:1:new\n");
    let mut rows = after.stdout.split_inclusive(|&b| b == b'\n').collect::<Vec<_>>();
    rows.sort();
    assert_eq!(rows, [b"tree/one:1:old\n", b"tree/two:1:old\n"]);
    for output in [before, other, after] {
        assert!(output.status.success() && output.stderr.is_empty());
    }
}
