use std::{
    fs,
    path::Path,
    process::{Command, Output},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use kujo::find::{Discovery, ErrorCode, Options};

fn fixture(root: &Path) {
    fs::create_dir_all(root.join("src/nested")).unwrap();
    fs::create_dir_all(root.join("vendor")).unwrap();
    fs::write(root.join(".fdignore"), "vendor/\n").unwrap();
    fs::write(root.join("src/hello.rs"), "data").unwrap();
    fs::write(root.join("src/nested/été.rs"), "data").unwrap();
    fs::write(root.join("src/a note.txt"), "notes").unwrap();
    fs::write(root.join("vendor/excluded.rs"), "never").unwrap();
    fs::write(root.join(".hidden.rs"), "never").unwrap();
}

fn invoke(binary: &str, root: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(binary);
    if binary == env!("CARGO_BIN_EXE_kujo") {
        command.arg("find");
    }
    command.current_dir(root).args(args).output().unwrap()
}

#[test]
fn cli_resolves_filters_and_structured_diagnostics() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    let args = ["-0", "--sort", "-e", "rs", "-S", "+4b"];
    let output = invoke(env!("CARGO_BIN_EXE_kujo"), root, &args);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let unicode_name = fs::read_dir(root.join("src/nested"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .file_name()
        .into_string()
        .unwrap();
    let expected = format!("./src/hello.rs\0./src/nested/{unicode_name}\0");
    let actual = String::from_utf8(output.stdout).unwrap();
    assert_eq!(actual.replace('\\', "/"), expected);
    #[cfg(feature = "find-fd")]
    {
        let output = invoke(env!("CARGO_BIN_EXE_fd"), root, &args);
        assert!(output.status.success());
        assert_eq!(actual.into_bytes(), output.stdout);
    }

    let invalid = invoke(env!("CARGO_BIN_EXE_kujo"), root, &["--json", "("]);
    assert_eq!(invalid.status.code(), Some(2));
    let problem: serde_json::Value = serde_json::from_slice(&invalid.stderr).unwrap();
    assert_eq!(problem["code"], "invalid_options");

    let denied = invoke(env!("CARGO_BIN_EXE_kujo"), root, &["--json", "-x", "unused-command"]);
    assert_eq!(denied.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&denied.stderr).contains("permission_denied"));
}

#[test]
fn language_cursor_visitor_and_collection_are_capability_gated() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    let script = root.join("contract.kujo");
    fs::write(
        &script,
        r#"
        from std.find import open, next, close, collect, visit
        let options := {"patterns": ["hello"], "metadata": true}
        let cursor := open(["src"], options)
        let first := next(cursor)
        assert_equal(first["kind"], "entry")
        assert_equal(first["metadata"]["size"], 4)
        assert_equal(type(first), "dict")
        mut changed := first
        changed["metadata"]["size"] = 8
        changed["extra"] = true
        assert_equal(changed["metadata"]["size"], 8)
        assert_equal(changed["extra"], true)
        assert_equal(first["metadata"]["size"], 4)
        assert_equal(has_key(first, "extra"), 0)
        assert_equal(next(cursor), null)
        close(cursor)
        let result := collect(["src"], {"extensions": ["rs"], "sorted": true}, 1)
        assert_equal(len(result["events"]), 1)
        assert_equal(result["truncated"], true)
        mut seen := 0
        func stop(event) {
            seen += 1
            return false
        }
        let report := visit(["src"], options, stop)
        assert_equal(report["stopped"], true)
        assert_equal(seen, 1)
        assert_equal(open(["src"], {"max_depth": "bad"})["code"], "invalid_options")
    "#,
    )
    .unwrap();
    for interpreter in [false, true] {
        for allow in [false, true] {
            let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
            command.current_dir(root).arg("run").arg(&script).arg("--untrusted");
            if allow {
                command.arg("--allow-fs-read");
            }
            if interpreter {
                command.arg("--interpreter");
            }
            let output = command.output().unwrap();
            let err = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.success(), allow, "{err}");
            if !allow {
                assert!(err.contains("filesystem-read"), "{err}");
            }
        }
    }
}

#[test]
fn cancellation_and_budgets_stop_each_traversal_mode() {
    let temp = tempfile::tempdir().unwrap();
    fixture(temp.path());
    for (threads, sorted, confined) in
        [(1, false, false), (4, false, false), (4, true, false), (4, false, true)]
    {
        let cancellation = Arc::new(AtomicBool::new(false));
        let mut stream = Discovery::open(Options {
            roots: vec![temp.path().into()],
            cancellation: Some(cancellation.clone()),
            threads,
            sorted,
            confined_to: confined.then(|| temp.path().into()),
            ..Options::default()
        })
        .unwrap();
        assert!(stream.next().unwrap().is_ok());
        cancellation.store(true, Ordering::Relaxed);
        assert_eq!(stream.next().unwrap().unwrap_err().code, ErrorCode::Cancelled);
        assert!(stream.next().is_none());
        let mut limited = Discovery::open(Options {
            roots: vec![temp.path().into()],
            max_visits: Some(0),
            threads,
            sorted,
            confined_to: confined.then(|| temp.path().into()),
            ..Options::default()
        })
        .unwrap();
        assert_eq!(limited.next().unwrap().unwrap_err().code, ErrorCode::VisitLimit);
        assert!(limited.next().is_none());
    }
}

#[test]
fn generated_tree_has_the_same_matches_in_serial_and_parallel() {
    let temp = tempfile::tempdir().unwrap();
    // Tiny deterministic property corpus includes deep and wide paths.
    let mut state = 12345u64;
    let mut expected = Vec::new();
    for i in 0..400 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let path = temp.path().join(format!(
            "dir-{}/n-{i}.{}",
            state % 67,
            if state & 1 == 1 { "rs" } else { "txt" }
        ));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, []).unwrap();
        if state & 1 == 1 {
            expected.push(path);
        }
    }
    expected.sort();
    for threads in [1, 4] {
        let mut actual: Vec<_> = Discovery::open(Options {
            roots: vec![temp.path().into()],
            extensions: vec!["rs".into()],
            threads,
            ..Options::default()
        })
        .unwrap()
        .map(|event| event.unwrap().path)
        .collect();
        actual.sort();
        assert_eq!(actual, expected);
    }
}

#[test]
fn extension_byte_matching_preserves_unicode_folds_and_the_stem() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for name in [".rs", "physical.RS", "folded.rſ", "other.rz"] {
        fs::write(root.join(name), []).unwrap();
    }
    let mut expected = ["physical.RS", "folded.rſ"]
        .map(|name| Path::new(".").join(name))
        .map(|path| path.as_os_str().as_encoded_bytes().to_vec());
    expected.sort_unstable();
    for threads in ["1", "4"] {
        let output =
            invoke(env!("CARGO_BIN_EXE_kujo"), root, &["-j", threads, "-0", "-H", "-e", ".rs"]);
        assert!(output.status.success(), "{:?}", output.stderr);
        let mut actual: Vec<_> = output.stdout.split(|byte| *byte == 0).collect();
        assert_eq!(actual.pop(), Some(&[][..]));
        actual.sort_unstable();
        assert_eq!(actual, expected.iter().map(Vec::as_slice).collect::<Vec<_>>());
    }
}

#[test]
fn directory_only_ignore_rules_keep_same_named_files() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(root.join(".fdignore"), "ignored/\n").unwrap();
    fs::create_dir(root.join("ignored")).unwrap();
    fs::write(root.join("ignored/hidden.rs"), []).unwrap();
    fs::create_dir(root.join("included")).unwrap();
    fs::write(root.join("included/ignored"), []).unwrap();
    for threads in ["1", "4"] {
        let output = invoke(env!("CARGO_BIN_EXE_kujo"), root, &["-j", threads, "-0", "-t", "f"]);
        assert!(output.status.success(), "{:?}", output.stderr);
        let path = Path::new(".").join("included").join("ignored");
        assert_eq!(output.stdout, [path.as_os_str().as_encoded_bytes(), b"\0"].concat());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn linux_streaming_type_filter_keeps_followed_links_and_descent() {
    use std::os::unix::fs::symlink;

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir(root.join("sub")).unwrap();
    fs::write(root.join("sub/real.rs"), []).unwrap();
    symlink("sub/real.rs", root.join("link.rs")).unwrap();
    symlink("missing.rs", root.join("broken.rs")).unwrap();

    let binaries = [
        env!("CARGO_BIN_EXE_kujo"),
        #[cfg(feature = "find-fd")]
        env!("CARGO_BIN_EXE_fd"),
    ];
    for binary in binaries {
        for threads in ["1", "4"] {
            for (flags, expected) in [
                (&["-t", "f"][..], &["./sub/real.rs"][..]),
                (&["-t", "l"][..], &["./broken.rs", "./link.rs"][..]),
                (&["-L", "-t", "f"][..], &["./link.rs", "./sub/real.rs"][..]),
            ] {
                let args =
                    ["-j", threads, "-0", "-e", "rs"].into_iter().chain(flags.iter().copied());
                let output = invoke(binary, root, &args.collect::<Vec<_>>());
                assert!(output.status.success(), "{:?}", output.stderr);
                let listing = String::from_utf8(output.stdout).unwrap();
                assert!(listing.is_empty() || listing.ends_with('\0'));
                let mut actual: Vec<_> = listing.split_terminator('\0').collect();
                actual.sort_unstable();
                assert_eq!(actual, expected);
            }
        }
    }
}

#[test]
fn default_root_keeps_anchored_ignore_rules_from_its_parent() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let scope = root.join("scope");
    fs::create_dir(&scope).unwrap();
    fs::create_dir(root.join(".git")).unwrap();
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(root.join(".gitignore"), "/scope/hidden.rs\n!/other/hidden.rs\n").unwrap();
    fs::write(scope.join("hidden.rs"), []).unwrap();
    fs::write(scope.join("visible.rs"), []).unwrap();

    for threads in ["1", "4"] {
        let output = invoke(env!("CARGO_BIN_EXE_kujo"), &scope, &["-j", threads, "-0", "-e", "rs"]);
        assert!(output.status.success(), "{:?}", output.stderr);
        let path = Path::new(".").join("visible.rs");
        assert_eq!(output.stdout, [path.as_os_str().as_encoded_bytes(), b"\0"].concat());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn serial_siblings_preserve_every_subtree_beyond_queue_capacity() {
    let temp = tempfile::tempdir().unwrap();
    let mut expected = Vec::new();
    for index in 0..90 {
        let dir = format!("d{index}/inner");
        fs::create_dir_all(temp.path().join(&dir)).unwrap();
        fs::write(temp.path().join(&dir).join("item.rs"), []).unwrap();
        expected.push(format!("./{dir}/item.rs"));
    }
    let out = invoke(env!("CARGO_BIN_EXE_kujo"), temp.path(), &["-j", "1", "-u", "-t", "f", "-0"]);
    assert!(out.status.success(), "{:?}", out.stderr);
    let records = String::from_utf8(out.stdout).unwrap();
    let mut paths = records.split_terminator('\0').collect::<Vec<_>>();
    paths.sort_unstable();
    expected.sort_unstable();
    assert_eq!(paths, expected);
}

#[cfg(target_os = "linux")]
#[test]
fn inline_siblings_keep_independent_ignore_scopes_and_parent_records() {
    let temp = tempfile::tempdir().unwrap();
    let mut expected = Vec::new();
    for index in 0..120 {
        let dir = format!("branch-{index}/a/b/c/d/e");
        let path = temp.path().join(&dir);
        fs::create_dir_all(&path).unwrap();
        let skip = index % 2;
        fs::write(path.join(".ignore"), format!("{skip}.rs\n")).unwrap();
        for file in ["0.rs", "1.rs"] {
            fs::write(path.join(file), []).unwrap();
        }
        expected.push(format!("./{dir}/{}.rs", 1 - skip));
    }
    let out = invoke(env!("CARGO_BIN_EXE_kujo"), temp.path(), &["-j", "1", "-e", "rs", "-0"]);
    assert!(out.status.success(), "{:?}", out.stderr);
    let records = String::from_utf8(out.stdout).unwrap();
    let mut paths = records.split_terminator('\0').collect::<Vec<_>>();
    paths.sort_unstable();
    expected.sort_unstable();
    assert_eq!(paths, expected);
}

#[cfg(target_os = "linux")]
#[test]
fn queued_siblings_respect_roots_ignore_files_and_descriptor_limits() {
    let temp = tempfile::tempdir().unwrap();
    let mut expected = Vec::new();
    for root in ["left", "right"] {
        for child in ["a", "b", "c/nested", "d"] {
            let dir = format!("{root}/{child}");
            let path = temp.path().join(&dir);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join(".ignore"), "skip.rs\n").unwrap();
            fs::write(path.join("skip.rs"), []).unwrap();
            fs::write(path.join(format!("{root}.rs")), []).unwrap();
            expected.push(format!("{dir}/{root}.rs"));
        }
    }
    expected.sort_unstable();
    let kujo = env!("CARGO_BIN_EXE_kujo");
    let args = ["-j", "1", "-t", "f", "-0", "", "left", "right"];
    let ordinary = invoke(kujo, temp.path(), &args);
    // With only two spare descriptors, a directory and its ignore file
    // must fit without retaining handles for earlier siblings.
    let limited = Command::new("/bin/sh")
        .current_dir(temp.path())
        .args(["-c", r#"ulimit -n 5 && exec "$@""#, "limit", kujo, "find"])
        .args(args)
        .output()
        .unwrap();
    for out in [ordinary, limited] {
        assert!(out.status.success(), "{:?}", out.stderr);
        let records = String::from_utf8(out.stdout).unwrap();
        let mut paths = records.split_terminator('\0').collect::<Vec<_>>();
        paths.sort_unstable();
        assert_eq!(paths, expected);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn inline_listing_releases_last_descriptor_for_ignore_rules() {
    let temp = tempfile::tempdir().unwrap();
    let mut expected = Vec::new();
    // More siblings than the streaming queue forces inline reads with
    // both the parent and child open. Only descriptors 3 and 4 are free.
    for index in 0..96 {
        let name = format!("dir-{index}");
        let dir = temp.path().join(&name);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join(".fdignore"), "secret.rs\n").unwrap();
        fs::write(dir.join(".ignore"), "generated.rs\n").unwrap();
        for file in ["secret.rs", "generated.rs", "keep.rs"] {
            fs::write(dir.join(file), []).unwrap();
        }
        expected.push(format!("./{name}/keep.rs"));
    }
    expected.sort_unstable();
    let commands: &[(&str, &[&str])] = &[
        (env!("CARGO_BIN_EXE_kujo"), &["find"]),
        #[cfg(feature = "find-fd")]
        (env!("CARGO_BIN_EXE_fd"), &[]),
    ];
    for &(exe, prefix) in commands {
        let out = Command::new("/bin/sh")
            .current_dir(temp.path())
            .args(["-c", r#"ulimit -n 5 && exec "$@""#, "limit", exe])
            .args(prefix)
            .args(["-j", "1", "-e", "rs", "-0"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}", out.stderr);
        let records = String::from_utf8(out.stdout).unwrap();
        let mut paths = records.split_terminator('\0').collect::<Vec<_>>();
        paths.sort_unstable();
        assert_eq!(paths, expected);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn parallel_chains_publish_every_branch_and_finish() {
    let temp = tempfile::tempdir().unwrap();
    let mut expected = Vec::new();
    for index in 0..24 {
        let mut dir = format!("branch-{index}");
        for _ in 0..12 {
            dir.push_str("/next");
            fs::create_dir_all(temp.path().join(&dir)).unwrap();
            fs::write(temp.path().join(&dir).join("item.rs"), []).unwrap();
            expected.push(format!("./{dir}/item.rs"));
        }
    }
    expected.sort_unstable();
    for workers in ["1", "2", "8"] {
        let out =
            invoke(env!("CARGO_BIN_EXE_kujo"), temp.path(), &["-j", workers, "-t", "f", "-0"]);
        assert!(out.status.success(), "{:?}", out.stderr);
        let records = String::from_utf8(out.stdout).unwrap();
        let mut paths = records.split_terminator('\0').collect::<Vec<_>>();
        paths.sort_unstable();
        assert_eq!(paths, expected);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn parent_wildcards_keep_matching_prefixes_and_negation_order() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let scope = root.join("scope");
    fs::create_dir_all(scope.join("nested")).unwrap();
    fs::create_dir(root.join(".git")).unwrap();
    fs::write(
        root.join(".gitignore"),
        "/other-*/foo*\n*.rs\n!/sc*/keep*.rs\n/scope*/keep-bad*\n!/scope/nested/keep*\n/other/*/*.rs\n",
    )
    .unwrap();
    for file in ["skip.rs", "keep.rs", "keep-bad.rs", "nested/keep.rs", "nested/skip.rs"] {
        fs::write(scope.join(file), []).unwrap();
    }
    for threads in ["1", "4"] {
        let out = invoke(env!("CARGO_BIN_EXE_kujo"), &scope, &["-0", "-j", threads, "-t", "f"]);
        assert!(out.status.success(), "{:?}", out.stderr);
        let mut paths =
            out.stdout.strip_suffix(&[0]).unwrap().split(|&b| b == 0).collect::<Vec<_>>();
        paths.sort_unstable();
        assert_eq!(paths, [b"./keep.rs".as_slice(), b"./nested/keep.rs"]);
    }
}

#[test]
fn parent_git_rules_stop_at_the_nearest_repository() {
    let temp = tempfile::tempdir().unwrap();
    let outer = temp.path();
    let inner = outer.join("nested");
    let cwd = inner.join("src");
    fs::create_dir_all(&cwd).unwrap();
    fs::create_dir(outer.join(".git")).unwrap();
    fs::create_dir(inner.join(".git")).unwrap();
    fs::write(outer.join(".gitignore"), "outer.rs\n").unwrap();
    fs::write(outer.join(".ignore"), "ordinary.rs\n").unwrap();
    fs::write(inner.join(".gitignore"), "inner.rs\n").unwrap();
    for name in ["outer.rs", "ordinary.rs", "inner.rs", "visible.rs"] {
        fs::write(cwd.join(name), []).unwrap();
    }

    for threads in ["1", "4"] {
        let bin = env!("CARGO_BIN_EXE_kujo");
        let fast = invoke(bin, &cwd, &["-0", "-j", threads, "-e", "rs"]);
        let full = invoke(bin, &cwd, &["-0", "-j", threads, "-e", "rs", "--show-errors"]);
        let records = |bytes: &[u8]| {
            let mut names = bytes.split(|&byte| byte == 0).map(Vec::from).collect::<Vec<_>>();
            names.sort_unstable();
            names
        };
        assert!(fast.status.success() && full.status.success());
        let mut expected = [
            vec![],
            Path::new(".").join("outer.rs").as_os_str().as_encoded_bytes().to_vec(),
            Path::new(".").join("visible.rs").as_os_str().as_encoded_bytes().to_vec(),
        ];
        expected.sort_unstable();
        assert_eq!(records(&fast.stdout), expected);
        assert_eq!(records(&fast.stdout), records(&full.stdout));
    }
}

#[test]
fn nested_repositories_activate_only_their_own_git_rules() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let nested = root.join("nested");
    fs::create_dir_all(nested.join(".git")).unwrap();
    fs::write(root.join(".gitignore"), "outside.rs\n").unwrap();
    fs::write(nested.join(".gitignore"), "inside.rs\n").unwrap();
    fs::write(root.join(".ignore"), "ordinary.rs\n").unwrap();
    for dir in [root, &nested] {
        for name in ["outside.rs", "inside.rs", "ordinary.rs"] {
            fs::write(dir.join(name), []).unwrap();
        }
    }

    for threads in ["1", "4"] {
        let bin = env!("CARGO_BIN_EXE_kujo");
        let fast = invoke(bin, root, &["-0", "-j", threads, "-e", "rs"]);
        let full = invoke(bin, root, &["-0", "-j", threads, "-e", "rs", "--show-errors"]);
        assert!(fast.status.success() && full.status.success());
        let records = |output: Vec<u8>| {
            let mut paths: Vec<_> = output.split(|byte| *byte == 0).map(Vec::from).collect();
            assert_eq!(paths.pop(), Some(vec![]));
            paths.sort_unstable();
            paths
        };
        let mut expected = ["outside.rs", "inside.rs", "nested/outside.rs"].map(|path| {
            let native = Path::new(".").join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
            native.into_os_string().into_encoded_bytes()
        });
        expected.sort_unstable();
        let fast = records(fast.stdout);
        assert_eq!(fast, expected);
        assert_eq!(fast, records(full.stdout));
    }
}

#[test]
fn nul_listing_preserves_hidden_whitelists_and_native_names_with_active_rules() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir(root.join(".git")).unwrap();
    fs::create_dir(root.join("sub")).unwrap();
    fs::write(root.join(".gitignore"), "*.rs\n!.keep.rs\n!keep.rs\n").unwrap();
    fs::write(root.join(".ignore"), "sub/keep.rs\n").unwrap();
    for name in [".keep.rs", "sub/keep.rs", "hidden.rs", "é.txt"] {
        fs::write(root.join(name), []).unwrap();
    }
    #[cfg(unix)]
    fs::write(root.join("line\nbreak.txt"), []).unwrap();

    for threads in ["1", "4"] {
        let binary = env!("CARGO_BIN_EXE_kujo");
        let fast = invoke(binary, root, &["-0", "-j", threads, "-t", "f"]);
        let full = invoke(binary, root, &["-0", "-j", threads, "-t", "f", "--show-errors"]);
        assert!(fast.status.success() && full.status.success());
        let records = |output: &[u8]| {
            let mut paths = output.split(|byte| *byte == 0).map(Vec::from).collect::<Vec<_>>();
            assert_eq!(paths.pop(), Some(vec![]));
            paths.sort_unstable();
            paths
        };
        let names: Vec<_> = fs::read_dir(root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .filter(|name| name == ".keep.rs" || name.as_encoded_bytes().ends_with(b".txt"))
            .collect();
        let mut expected: Vec<_> = names
            .into_iter()
            .map(|name| Path::new(".").join(name).into_os_string().into_encoded_bytes())
            .collect();
        expected.sort_unstable();
        assert_eq!(records(&fast.stdout), expected);
        assert_eq!(records(&fast.stdout), records(&full.stdout));
    }
}

#[test]
fn global_git_ignore_activates_when_discovery_enters_a_repository() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("outside");
    let repo = root.join("repo");
    let config = temp.path().join("gitconfig");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::write(&config, "[core]\nexcludesfile = ../rules\n").unwrap();
    fs::write(temp.path().join("rules"), "global.rs\n").unwrap();
    for dir in [&root, &repo] {
        fs::write(dir.join("global.rs"), []).unwrap();
        fs::write(dir.join("keep.rs"), []).unwrap();
    }

    let commands: &[(&str, &[&str])] = &[
        (env!("CARGO_BIN_EXE_kujo"), &["find"]),
        #[cfg(feature = "find-fd")]
        (env!("CARGO_BIN_EXE_fd"), &[]),
    ];
    for &(binary, prefix) in commands {
        for threads in ["1", "4"] {
            let output = Command::new(binary)
                .current_dir(&root)
                .env("GIT_CONFIG_GLOBAL", &config)
                .args(prefix)
                .args(["-0", "-j", threads, "-e", "rs"])
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            let actual = String::from_utf8(output.stdout).unwrap().replace('\\', "/");
            let mut paths: Vec<_> = actual.split_terminator('\0').collect();
            paths.sort_unstable();
            assert_eq!(paths, ["./global.rs", "./keep.rs", "./repo/keep.rs"]);
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn streaming_walker_starts_workers_only_after_the_frontier_branches() {
    use ignore::{WalkBuilder, WalkState};
    use std::sync::{atomic::AtomicUsize, Mutex};

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(root.join("flat.rs"), []).unwrap();
    let visit = || {
        let mut builder = WalkBuilder::new(root);
        builder.standard_filters(false).threads(4).parallel_streaming(true);
        let mut walker = builder.build_parallel();
        walker.linux_leaf_parts();
        let visitors = AtomicUsize::new(0);
        let descendants_before_peers = AtomicUsize::new(0);
        let paths = Mutex::new(Vec::new());
        walker.run(|| {
            visitors.fetch_add(1, Ordering::Relaxed);
            Box::new(|result| {
                let entry = result.unwrap();
                if entry.depth() > 1 && visitors.load(Ordering::Relaxed) == 2 {
                    descendants_before_peers.fetch_add(1, Ordering::Relaxed);
                }
                paths.lock().unwrap().push(entry.into_path());
                WalkState::Continue
            })
        });
        let mut paths = paths.into_inner().unwrap();
        paths.sort_unstable();
        (visitors.into_inner(), descendants_before_peers.into_inner(), paths)
    };

    let (visitors, _, paths) = visit();
    assert_eq!(visitors, 2); // Root validation plus the worker on the caller.
    assert_eq!(paths, [root.to_path_buf(), root.join("flat.rs")]);

    for name in ["a", "b"] {
        fs::create_dir(root.join(name)).unwrap();
        fs::write(root.join(name).join("branch.rs"), []).unwrap();
    }
    let (visitors, _, paths) = visit();
    assert_eq!(visitors, 5);
    assert_eq!(
        paths,
        [
            root.to_path_buf(),
            root.join("a"),
            root.join("a/branch.rs"),
            root.join("b"),
            root.join("b/branch.rs"),
            root.join("flat.rs"),
        ]
    );

    // A frontier beyond the inline queue limit must be released while
    // the caller still has directories to read, without descending inline.
    for index in 0..96 {
        let branch = root.join(format!("wide-{index:02}"));
        fs::create_dir(&branch).unwrap();
        fs::write(branch.join("branch.rs"), []).unwrap();
    }
    let (visitors, early_descendants, paths) = visit();
    assert_eq!(visitors, 5);
    assert_eq!(early_descendants, 0);
    assert_eq!(paths.len(), 198);
}

#[cfg(target_os = "linux")]
#[test]
fn inherited_leaf_rules_respect_source_precedence_and_repository_boundaries() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let scope = root.join("scope");
    fs::create_dir_all(scope.join("nested/.git")).unwrap();
    fs::create_dir(root.join(".git")).unwrap();
    fs::write(root.join(".gitignore"), "*.gitfile\n").unwrap();
    fs::write(root.join(".ignore"), "*.tmp\n").unwrap();
    fs::write(root.join(".fdignore"), "!keep*.tmp\n").unwrap();
    fs::write(scope.join(".ignore"), "keep.tmp\n").unwrap();
    for dir in [&scope, &scope.join("nested")] {
        for name in ["keep.tmp", "keep2.tmp", "skip.tmp", "other.gitfile", "plain.rs"] {
            fs::write(dir.join(name), []).unwrap();
        }
    }
    for threads in ["1", "4"] {
        for binary in [
            env!("CARGO_BIN_EXE_kujo"),
            #[cfg(feature = "find-fd")]
            env!("CARGO_BIN_EXE_fd"),
        ] {
            let output = invoke(binary, &scope, &["-j", threads, "-0", "-t", "f", "", "."]);
            assert!(output.status.success(), "{:?}", output.stderr);
            let listing = String::from_utf8(output.stdout).unwrap();
            let mut paths = listing.split_terminator('\0').collect::<Vec<_>>();
            paths.sort_unstable();
            assert_eq!(
                paths,
                [
                    "./keep.tmp",
                    "./keep2.tmp",
                    "./nested/keep.tmp",
                    "./nested/keep2.tmp",
                    "./nested/other.gitfile",
                    "./nested/plain.rs",
                    "./plain.rs",
                ]
            );
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn basename_ignore_rules_preserve_precedence_and_anchored_fallback() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir(root.join("sub")).unwrap();
    fs::write(root.join(".ignore"), "*.tmp\n!keep?.tmp\n").unwrap();
    fs::write(root.join(".fdignore"), "keep0.tmp\n!.keep1.tmp\n").unwrap();
    for dir in [root, &root.join("sub")] {
        for name in ["keep0.tmp", "keep1.tmp", ".keep1.tmp", "other.tmp", "plain.rs"] {
            fs::write(dir.join(name), []).unwrap();
        }
    }

    for anchored in [false, true] {
        if anchored {
            fs::write(root.join(".fdignore"), "keep0.tmp\n!.keep1.tmp\n/sub/keep1.tmp\n").unwrap();
        }
        let mut expected =
            vec!["./.keep1.tmp", "./keep1.tmp", "./plain.rs", "./sub/.keep1.tmp", "./sub/plain.rs"];
        if !anchored {
            expected.push("./sub/keep1.tmp");
        }
        expected.sort_unstable();
        for threads in ["1", "4"] {
            for diagnostics in [false, true] {
                let mut args = vec!["-j", threads, "-0", "-t", "f"];
                if diagnostics {
                    args.push("--show-errors");
                }
                let output = invoke(env!("CARGO_BIN_EXE_kujo"), root, &args);
                assert!(output.status.success(), "{:?}", output.stderr);
                let listing = String::from_utf8(output.stdout).unwrap();
                let mut paths = listing.split_terminator('\0').collect::<Vec<_>>();
                paths.sort_unstable();
                assert_eq!(paths, expected);
            }
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn streamed_ignore_loading_preserves_late_rules_in_wide_directories() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir(root.join("wide")).unwrap();
    fs::create_dir(root.join("small")).unwrap();
    // Force the wide directory past the bounded directory-record buffer.
    for index in 0..200 {
        fs::write(root.join(format!("wide/{index}.skip")), []).unwrap();
    }
    for directory in ["wide", "small"] {
        fs::write(root.join(directory).join("extra.skip"), []).unwrap();
        fs::write(root.join(directory).join("keep.rs"), []).unwrap();
        fs::write(root.join(directory).join(".fdignore"), "*.skip\n").unwrap();
    }
    for threads in ["1", "4"] {
        let output = invoke(env!("CARGO_BIN_EXE_kujo"), root, &["-j", threads, "-0", "-t", "f"]);
        assert!(output.status.success(), "{:?}", output.stderr);
        let mut paths: Vec<_> = output.stdout.split(|byte| *byte == 0).collect();
        assert_eq!(paths.pop(), Some(&[][..]));
        paths.sort_unstable();
        assert_eq!(paths, [b"./small/keep.rs".as_slice(), b"./wide/keep.rs".as_slice()]);
    }
}

#[test]
fn parallel_cli_chunks_preserve_complete_nul_delimited_records() {
    let temp = tempfile::tempdir().unwrap();
    let mut expected = Vec::new();
    for branch in 0..12 {
        let directory = temp.path().join(format!("branch {branch:02}"));
        fs::create_dir(&directory).unwrap();
        for index in 0..660 {
            let name = format!("λ {index:03} {}.rs", "long name ".repeat(9));
            fs::write(directory.join(&name), []).unwrap();
            expected.push(
                Path::new(".")
                    .join(format!("branch {branch:02}"))
                    .join(name)
                    .as_os_str()
                    .as_encoded_bytes()
                    .to_vec(),
            );
        }
    }
    expected.sort_unstable();
    let output =
        invoke(env!("CARGO_BIN_EXE_kujo"), temp.path(), &["-j", "4", "-u", "-0", "-t", "f"]);
    assert!(output.status.success(), "{:?}", output.stderr);
    let mut actual: Vec<_> = output.stdout.split(|byte| *byte == 0).collect();
    assert_eq!(actual.pop(), Some(&[][..]));
    actual.sort_unstable();
    assert_eq!(actual, expected.iter().map(Vec::as_slice).collect::<Vec<_>>());

    #[cfg(target_os = "linux")]
    {
        use std::{
            io::Read,
            process::Stdio,
            thread,
            time::{Duration, Instant},
        };

        let mut child = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["find", "-j", "4", "-u", "-0", "-t", "f"])
            .current_dir(temp.path())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut pipe = child.stdout.take().unwrap();
        pipe.read_exact(&mut [0; 128 * 1024]).unwrap();
        drop(pipe);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert!(status.success(), "{status}");
                break;
            }
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("parallel discovery hung after its output pipe closed");
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn serial_cli_preserves_depth_and_ignores_past_the_streaming_frontier() {
    let temp = tempfile::tempdir().unwrap();
    let mut directory = temp.path().to_path_buf();
    let mut visible = None;
    for depth in 1..=271 {
        directory.push("d");
        fs::create_dir(&directory).unwrap();
        if depth == 255 {
            fs::write(directory.join(".fdignore"), "ignored.rs\n").unwrap();
        }
        if depth == 269 {
            fs::write(directory.join("visible.rs"), []).unwrap();
            fs::write(directory.join("ignored.rs"), []).unwrap();
            visible = Some(directory.join("visible.rs"));
        }
    }
    fs::write(directory.join("deep.rs"), []).unwrap();

    let listing = |args: &[&str]| {
        let output = invoke(env!("CARGO_BIN_EXE_kujo"), temp.path(), args);
        assert!(output.status.success(), "{:?}", output.stderr);
        let mut paths: Vec<Vec<u8>> =
            output.stdout.split(|byte| *byte == 0).map(<[u8]>::to_vec).collect();
        assert_eq!(paths.pop(), Some(Vec::new()));
        paths.sort_unstable();
        paths
    };
    let visible = visible.unwrap();
    let mut expected = [visible, directory.join("deep.rs")].map(|path| {
        Path::new(".")
            .join(path.strip_prefix(temp.path()).unwrap())
            .as_os_str()
            .as_encoded_bytes()
            .to_vec()
    });
    assert_eq!(
        listing(&["-j1", "-0", "-t", "f", "-e", "rs", "--min-depth", "270", "--max-depth", "270"]),
        expected[..1],
    );
    expected.sort_unstable();
    assert_eq!(listing(&["-j1", "-0", "-t", "f", "-e", "rs", "--min-depth", "270"]), expected,);
}

#[cfg(unix)]
#[test]
fn raw_paths_cycles_confinement_and_permission_failures() {
    use std::{
        ffi::OsStr,
        os::unix::{
            ffi::OsStrExt,
            fs::{symlink, PermissionsExt},
        },
    };
    let temp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let root = temp.path();
    let raw = OsStr::from_bytes(b"raw-\xff\nname");
    if fs::write(root.join(raw), []).is_err() {
        fs::write(root.join("raw-λ\nname"), []).unwrap();
    }
    // Some macOS filesystems normalize or escape bytes when creating a name.
    // The CLI must preserve the actual bytes returned by directory enumeration.
    let raw = fs::read_dir(root).unwrap().next().unwrap().unwrap().file_name();
    let expected_exec = [b"./", raw.as_bytes()].concat();
    fs::create_dir(root.join("nest")).unwrap();
    symlink(root, root.join("nest/cycle")).unwrap();
    symlink(outside.path(), root.join("nest/out")).unwrap();
    let locked = root.join("locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    let denied = fs::read_dir(&locked).is_err();

    for threads in [1, 4] {
        let events: Vec<_> = Discovery::open(Options {
            roots: vec![root.into()],
            follow: true,
            threads,
            ..Options::default()
        })
        .unwrap()
        .collect();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Err(error) if error.code == ErrorCode::SymlinkLoop)),
            "{events:?}"
        );
        if denied {
            assert!(events.iter().any(
                |event| matches!(event, Err(error) if error.code == ErrorCode::PermissionDenied)
            ));
        }
    }
    fs::set_permissions(locked, fs::Permissions::from_mode(0o700)).unwrap();

    let result = Discovery::open(Options {
        roots: vec!["nest/out".into()],
        confined_to: Some(root.into()),
        ..Options::default()
    });
    assert!(matches!(result, Err(err) if err.code == ErrorCode::OutsideRoot));
    let output = invoke(env!("CARGO_BIN_EXE_kujo"), root, &["-0", "raw-"]);
    assert_eq!(output.stdout, [expected_exec.as_slice(), b"\0"].concat());

    let executable = invoke(
        env!("CARGO_BIN_EXE_kujo"),
        root,
        &["--allow-process-exec", "raw-", "-x", "/usr/bin/printf", "%s", "{}"],
    );
    assert!(executable.status.success(), "{:?}", executable);
    assert_eq!(executable.stdout, expected_exec);

    fs::write(root.join("batch-a b"), []).unwrap();
    fs::write(root.join("batch-$HOME"), []).unwrap();
    let batch = invoke(
        env!("CARGO_BIN_EXE_kujo"),
        root,
        &["--allow-process-exec", "--sort", "batch-", "-X", "/usr/bin/printf", "%s\\n", "{}"],
    );
    assert!(batch.status.success(), "{batch:?}");
    assert_eq!(batch.stdout, b"./batch-$HOME\n./batch-a b\n");
}

#[cfg(unix)]
#[test]
fn ignore_fifo_never_blocks_discovery() {
    let temp = tempfile::tempdir().unwrap();
    let fifo = temp.path().join(".fdignore");
    let setup = Command::new("mkfifo").arg(fifo).status().unwrap();
    assert!(setup.success());
    fs::write(temp.path().join("keep"), []).unwrap();
    for threads in [1, 4] {
        let entries: Vec<_> = Discovery::open(Options {
            roots: vec![temp.path().into()],
            threads,
            ..Options::default()
        })
        .unwrap()
        .filter_map(Result::ok)
        .collect();
        assert!(entries.iter().any(|entry| entry.path.ends_with("keep")));
    }
}

#[test]
fn oversized_ignore_file_is_reported_without_unbounded_reading() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join(".fdignore"), vec![b'x'; (8 << 20) + 1]).unwrap();
    for threads in [1, 4] {
        let errors: Vec<_> = Discovery::open(Options {
            roots: vec![temp.path().into()],
            threads,
            ..Options::default()
        })
        .unwrap()
        .filter_map(Result::err)
        .collect();
        assert!(
            errors
                .iter()
                .any(|err| err.code == ErrorCode::IgnoreRule && err.message.contains("limit")),
            "{errors:?}"
        );
    }
}

#[test]
fn deterministic_sort_honors_a_hard_collection_budget() {
    let temp = tempfile::tempdir().unwrap();
    fixture(temp.path());
    let mut entries = Discovery::open(Options {
        roots: vec![temp.path().into()],
        sorted: true,
        max_sort_bytes: 1,
        ..Options::default()
    })
    .unwrap();
    assert_eq!(entries.next().unwrap().unwrap_err().code, ErrorCode::SortLimit);
    assert!(entries.next().is_none());
}

#[cfg(any(unix, windows))]
fn directory_link(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let output = Command::new("cmd.exe")
            .args(["/D", "/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}

#[cfg(any(unix, windows))]
#[test]
fn confined_walk_checks_directory_replacement_at_descent() {
    use kujo::find::Kind;
    let fixture = tempfile::tempdir().unwrap();
    let anchor = fixture.path().join("anchor");
    let sibling = fixture.path().join("sibling");
    let child = anchor.join("child");
    fs::create_dir_all(&child).unwrap();
    fs::create_dir(&sibling).unwrap();
    fs::write(sibling.join("sibling-marker"), b"separate fixture").unwrap();

    let mut entries =
        Discovery::open(Options { confined_to: Some(anchor), ..Options::default() }).unwrap();
    // The iterator has reported the child but has yet to open it for descent.
    assert_eq!(entries.next().unwrap().unwrap().kind, Kind::Directory);
    fs::remove_dir(&child).unwrap();
    directory_link(&sibling, &child);
    let remaining = entries.collect::<Vec<_>>();
    assert!(!remaining
        .iter()
        .any(|event| { event.as_ref().is_ok_and(|entry| entry.path.ends_with("sibling-marker")) }));
    #[cfg(windows)]
    fs::remove_dir(&child).unwrap();
}

#[cfg(unix)]
#[test]
fn confined_walk_keeps_its_open_anchor_after_rename() {
    let fixture = tempfile::tempdir().unwrap();
    let anchor = fixture.path().join("anchor");
    let moved = fixture.path().join("moved");
    fs::create_dir(&anchor).unwrap();
    fs::write(anchor.join("held-marker"), b"held").unwrap();
    let opts = Options {
        confined_to: Some(anchor.clone()),
        sorted: true,
        metadata: true,
        ..Options::default()
    };
    let entries = Discovery::open(opts).unwrap();
    fs::rename(&anchor, &moved).unwrap();
    fs::create_dir(&anchor).unwrap();
    fs::write(anchor.join("replacement-marker"), b"replacement").unwrap();

    let found = entries.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].path.ends_with("held-marker"));
    assert_eq!(found[0].metadata.as_ref().unwrap().len(), 4);
}

#[test]
fn confined_walk_applies_file_filters_and_exclusions() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    fs::create_dir_all(root.join("skip")).unwrap();
    fs::write(root.join("skip/other.rs"), b"skip").unwrap();
    fs::write(root.join("match.rs"), b"keep").unwrap();
    fs::write(root.join("nomatch.txt"), b"keep").unwrap();
    let found = Discovery::open(Options {
        confined_to: Some(root.to_owned()),
        exclusions: vec!["/skip/".into()],
        extensions: vec!["rs".into()],
        sizes: vec![kujo::find::Size::Exact(4)],
        metadata: true,
        ..Options::default()
    })
    .unwrap()
    .collect::<Result<Vec<_>, _>>()
    .unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].path.ends_with("match.rs"));
    assert_eq!(found[0].metadata.as_ref().unwrap().len(), 4);
}

#[cfg(target_os = "linux")]
#[test]
fn streaming_workers_wait_for_parallel_work_and_keep_all_entries() {
    use std::sync::atomic::AtomicUsize;

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let check = |expected, visitors| {
        let count = AtomicUsize::new(0);
        let mut builds = 0;
        let mut walk = ignore::WalkBuilder::new(root)
            .standard_filters(false)
            .threads(4)
            .parallel_streaming(true)
            .build_parallel();
        walk.linux_leaf_parts();
        walk.linux_batch_workers();
        walk.run(|| {
            builds += 1;
            Box::new(|entry| {
                entry.unwrap();
                count.fetch_add(1, Ordering::Relaxed);
                ignore::WalkState::Continue
            })
        });
        assert_eq!(count.load(Ordering::Relaxed), expected);
        // The first visitor handles root errors, then one per active worker.
        assert_eq!(builds, visitors);
    };
    let mut leaf = root.to_path_buf();
    for _ in 0..48 {
        leaf.push("d");
        fs::create_dir(&leaf).unwrap();
    }
    check(49, 2);
    for n in 0..8 {
        fs::create_dir(leaf.join(n.to_string())).unwrap();
    }
    check(57, 5);
}

#[cfg(target_os = "linux")]
#[test]
fn slow_streaming_prefix_releases_a_short_queue() {
    let temp = tempfile::tempdir().unwrap();
    for name in ["left", "right"] {
        fs::create_dir(temp.path().join(name)).unwrap();
    }
    let mut walk = ignore::WalkBuilder::new(temp.path())
        .standard_filters(false)
        .threads(4)
        .parallel_streaming(true)
        .build_parallel();
    walk.linux_leaf_parts();
    walk.linux_batch_workers();
    let mut builds = 0;
    walk.run(|| {
        builds += 1;
        Box::new(|entry| {
            if entry.unwrap().depth() == 0 {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            ignore::WalkState::Continue
        })
    });
    assert_eq!(builds, 5);
}

#[cfg(target_os = "linux")]
#[test]
fn leaf_heavy_root_uses_queue_and_record_budgets_despite_startup_wait() {
    let temp = tempfile::tempdir().unwrap();
    for name in ["left", "right"] {
        fs::create_dir(temp.path().join(name)).unwrap();
    }
    let check = |expected_builds, expected_count| {
        let mut walk = ignore::WalkBuilder::new(temp.path())
            .standard_filters(false)
            .threads(4)
            .parallel_streaming(true)
            .build_parallel();
        walk.linux_leaf_parts();
        walk.linux_batch_workers();
        let mut builds = 0;
        let count = std::sync::atomic::AtomicUsize::new(0);
        walk.run(|| {
            builds += 1;
            Box::new(|entry| {
                if entry.unwrap().depth() == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                count.fetch_add(1, Ordering::Relaxed);
                ignore::WalkState::Continue
            })
        });
        assert_eq!(builds, expected_builds);
        assert_eq!(count.load(Ordering::Relaxed), expected_count);
    };
    for i in 0..20 {
        fs::write(temp.path().join(i.to_string()), []).unwrap();
    }
    check(2, 23);
    for i in 20..530 {
        fs::write(temp.path().join(i.to_string()), []).unwrap();
    }
    check(5, 533);
}

#[cfg(target_os = "linux")]
#[test]
fn slow_children_after_a_leaf_heavy_root_can_release_siblings() {
    let temp = tempfile::tempdir().unwrap();
    for name in ["left", "middle", "right"] {
        fs::create_dir(temp.path().join(name)).unwrap();
    }
    for i in 0..12 {
        fs::write(temp.path().join(i.to_string()), []).unwrap();
    }
    let mut walk = ignore::WalkBuilder::new(temp.path())
        .standard_filters(false)
        .threads(4)
        .parallel_streaming(true)
        .build_parallel();
    walk.linux_leaf_parts();
    walk.linux_batch_workers();
    let mut builds = 0;
    let count = std::sync::atomic::AtomicUsize::new(0);
    walk.run(|| {
        builds += 1;
        Box::new(|entry| {
            let entry = entry.unwrap();
            if entry.depth() == 1 && entry.file_type().is_some_and(|kind| kind.is_dir()) {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            count.fetch_add(1, Ordering::Relaxed);
            ignore::WalkState::Continue
        })
    });
    assert_eq!(builds, 5);
    assert_eq!(count.load(Ordering::Relaxed), 16);
}

#[test]
fn short_class_sequences_preserve_ignore_order_and_component_boundaries() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir(root.join("nested")).unwrap();
    fs::write(root.join(".fdignore"), "[_x]*.s[a-w][a-z]\n!_keep.swp\n[_x]s[a-w][a-z]\n").unwrap();
    for name in ["_keep.swp", "nested/xdiscard.saa", "nested/_saz", "_leave.sza", "other.saa"] {
        fs::write(root.join(name), []).unwrap();
    }
    for threads in ["1", "4"] {
        let output = invoke(env!("CARGO_BIN_EXE_kujo"), root, &["-t", "f", "-0", "-j", threads]);
        assert!(output.status.success());
        let actual = String::from_utf8(output.stdout).unwrap().replace('\\', "/");
        let mut names = actual.split_terminator('\0').collect::<Vec<_>>();
        names.sort_unstable();
        assert_eq!(names, ["./_keep.swp", "./_leave.sza", "./other.saa"]);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn streamed_markers_preserve_ambiguous_names_and_nested_negation() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(root.join(".ignore"), "*.skip\n").unwrap();
    for name in ["plain", "mixed", "unicode"] {
        let dir = root.join(name);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join(".fdignore"), "!keep.skip\n").unwrap();
        fs::write(dir.join("keep.skip"), []).unwrap();
        fs::write(dir.join("drop.skip"), []).unwrap();
    }
    fs::write(root.join("mixed/.MixedCase"), []).unwrap();
    fs::write(root.join("unicode/é.skip"), []).unwrap();
    for threads in ["1", "8"] {
        let out = invoke(env!("CARGO_BIN_EXE_kujo"), root, &["-j", threads, "-t", "f", "-0"]);
        assert!(out.status.success(), "{:?}", out.stderr);
        let paths = String::from_utf8(out.stdout).unwrap();
        let mut names = paths.split_terminator('\0').collect::<Vec<_>>();
        names.sort_unstable();
        assert_eq!(names, ["./mixed/keep.skip", "./plain/keep.skip", "./unicode/keep.skip"]);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn streamed_leaf_offsets_agree_with_full_paths_in_nested_scopes() {
    use std::os::unix::ffi::OsStrExt;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir_all(root.join("project/lib/nested")).unwrap();
    fs::create_dir_all(root.join("project/library")).unwrap();
    fs::write(root.join("project/.ignore"), "/lib/*.tmp\n/library/drop.rs\n").unwrap();
    fs::write(root.join("project/lib/.fdignore"), "!/keep.tmp\n/nested/drop.rs\n").unwrap();
    for dir in ["lib", "lib/nested", "library"] {
        for file in ["drop.rs", "keep.tmp", "other.tmp", "é.rs"] {
            fs::write(root.join("project").join(dir).join(file), []).unwrap();
        }
        let raw = std::ffi::OsStr::from_bytes(b"\xff.tmp");
        fs::write(root.join("project").join(dir).join(raw), []).unwrap();
    }
    let absolute = root.join("project");
    for base in ["project", "./project", absolute.to_str().unwrap()] {
        let list = |threads, full| {
            let mut args = vec!["-j", threads, "-0", "-t", "f"];
            if full {
                args.push("--show-errors");
            }
            args.extend(["", base]);
            let out = invoke(env!("CARGO_BIN_EXE_kujo"), root, &args);
            assert!(out.status.success(), "{:?}", out.stderr);
            let mut records = out.stdout.split(|&b| b == 0).map(<[u8]>::to_vec).collect::<Vec<_>>();
            assert_eq!(records.pop(), Some(vec![]));
            records.sort_unstable();
            records
        };
        let expected = list("1", true);
        assert_eq!(expected.len(), 11);
        for threads in ["1", "8"] {
            assert_eq!(list(threads, false), expected);
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn streaming_worker_launch_keeps_every_peer_and_joins_after_quit() {
    let temp = tempfile::tempdir().unwrap();
    for n in 0..97 {
        let dir = temp.path().join(n.to_string());
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("entry"), []).unwrap();
    }
    for threads in [5, 6, 8, 9, 16] {
        for cancel in [false, true] {
            let mut walk = ignore::WalkBuilder::new(temp.path())
                .standard_filters(false)
                .threads(threads)
                .parallel_streaming(true)
                .build_parallel();
            walk.linux_leaf_parts();
            walk.linux_batch_workers();
            let paths = std::sync::Mutex::new(Vec::new());
            let mut builds = 0;
            walk.run(|| {
                builds += 1;
                Box::new(|entry| {
                    let entry = entry.unwrap();
                    paths.lock().unwrap().push(entry.path().to_owned());
                    if cancel && entry.depth() == 2 {
                        ignore::WalkState::Quit
                    } else {
                        ignore::WalkState::Continue
                    }
                })
            });
            let mut paths = paths.into_inner().unwrap();
            assert_eq!(builds, threads + 1);
            let count = paths.len();
            paths.sort_unstable();
            paths.dedup();
            assert_eq!(count, paths.len());
            if cancel {
                assert!((3..195).contains(&count));
            } else {
                assert_eq!(count, 195);
            }
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn streaming_workers_finish_a_long_tail_and_its_new_branches() {
    let temp = tempfile::tempdir().unwrap();
    for i in 0..32 {
        fs::create_dir(temp.path().join(format!("empty{i}"))).unwrap();
    }
    let mut dir = temp.path().to_owned();
    for _ in 0..80 {
        dir.push("next");
        fs::create_dir(&dir).unwrap();
    }
    for i in 0..12 {
        let child = dir.join(format!("branch{i}"));
        fs::create_dir(&child).unwrap();
        fs::write(child.join("entry"), []).unwrap();
    }
    for flags in [vec!["-t", "f", "-0"], vec!["-u", "-t", "f", "-0"]] {
        let serial =
            invoke(env!("CARGO_BIN_EXE_kujo"), temp.path(), &[&["-j", "1"][..], &flags].concat());
        let parallel =
            invoke(env!("CARGO_BIN_EXE_kujo"), temp.path(), &[&["-j", "8"][..], &flags].concat());
        let sorted = |out: Output| {
            assert!(out.status.success(), "{:?}", out.stderr);
            let mut paths = String::from_utf8(out.stdout)
                .unwrap()
                .split_terminator('\0')
                .map(str::to_owned)
                .collect::<Vec<_>>();
            paths.sort_unstable();
            assert_eq!(paths.len(), 12);
            paths.dedup();
            assert_eq!(paths.len(), 12);
            paths
        };
        assert_eq!(sorted(serial), sorted(parallel));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn staged_ignore_rules_cross_record_and_name_limits() {
    for (count, width) in [(127, 4), (128, 4), (254, 4), (255, 4), (256, 4), (46, 233)] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let mut expected = Vec::new();
        for i in 0..count {
            let ext = if i % 3 == 0 { "drop" } else { "keep" };
            let name = format!("{i:0width$}.{ext}");
            fs::write(root.join(&name), []).unwrap();
            if ext == "keep" {
                expected.push(name);
            }
        }
        fs::write(root.join(".fdignore"), "*.drop\n").unwrap();
        for jobs in ["1", "8"] {
            let out = invoke(env!("CARGO_BIN_EXE_kujo"), root, &["-j", jobs, "-0", "-t", "f"]);
            assert!(out.status.success(), "{:?}", out.stderr);
            let output = String::from_utf8(out.stdout).unwrap();
            let mut names = output
                .split_terminator('\0')
                .map(|path| Path::new(path).file_name().unwrap().to_str().unwrap())
                .collect::<Vec<_>>();
            names.sort_unstable();
            assert_eq!(names, expected);
        }
    }
}

#[test]
fn wildcard_dispatch_preserves_mixed_path_and_basename_matches() {
    use globset::{Candidate, GlobBuilder, GlobSetBuilder};

    let mut builder = GlobSetBuilder::new();
    let mut reference = Vec::new();
    for pattern in [
        "**/a*1",
        "**/A*1",
        "**/b*1",
        "**/alpha*",
        "**/z?z",
        "**/c*2",
        "**/[ab]*1",
        "**/[._]*[a-z][0-9]",
        "**/[A-Z]*[0-9]",
        "**/*[0-9]",
        "src/a*1",
        "src/*1",
        "else/b*1",
        "**/a*1",
        "**/é*1",
    ] {
        let glob = GlobBuilder::new(pattern).literal_separator(true).build().unwrap();
        reference.push(glob.compile_matcher());
        builder.add(glob);
    }
    let set = builder.build().unwrap();
    let check = |set: &globset::GlobSet, path: &str| {
        let expected = reference
            .iter()
            .enumerate()
            .filter_map(|(i, glob)| glob.is_match(path).then_some(i))
            .collect::<Vec<_>>();
        assert_eq!(set.matches(path), expected, "{path}");
        assert_eq!(
            set.last_matching_index(&Candidate::new(path), |i| i % 2 == 0),
            expected.into_iter().rev().find(|i| i % 2 == 0),
            "{path}"
        );
    };
    for path in [
        "",
        "..",
        "a1",
        "A1",
        "src/alpha1",
        "else/b1",
        "nested/é1",
        "src/zaz",
        "src/.x7",
        "src/_bit9",
        "src/Q7",
    ] {
        check(&set, path);
    }
    #[cfg(target_os = "linux")]
    {
        let mut set = set;
        set.restrict_to_component("src");
        for path in ["src/a1", "src/b1", "src/alpha1", "src/c2", "src/é1"] {
            check(&set, path);
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn prepared_directory_rules_preserve_precedence_and_directory_only_scopes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir(root.join(".git")).unwrap();
    fs::write(root.join(".gitignore"), "/tree/drop/\ncache*/\n!cache-safe/\n*.tmp\n").unwrap();
    fs::write(root.join(".fdignore"), "!cache-allowed/\n*.bak\n").unwrap();
    for dir in ["tree/drop", "tree/pass", "cache-allowed", "cache-safe", "cache-x", "sub/drop"] {
        fs::create_dir_all(root.join(dir)).unwrap();
        for name in ["visible", "bad.tmp", "bad.bak"] {
            fs::write(root.join(dir).join(name), []).unwrap();
        }
    }
    fs::write(root.join("sub/.ignore"), "drop/\n").unwrap();
    fs::write(root.join("tree/cache-file"), []).unwrap();
    for jobs in ["1", "8"] {
        let out = invoke(env!("CARGO_BIN_EXE_kujo"), root, &["-j", jobs, "-0", "-t", "f"]);
        assert!(out.status.success(), "{:?}", out.stderr);
        let text = String::from_utf8(out.stdout).unwrap();
        let mut names = text.split_terminator('\0').collect::<Vec<_>>();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "./cache-allowed/visible",
                "./cache-safe/visible",
                "./tree/cache-file",
                "./tree/pass/visible"
            ]
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn borrowed_directory_prefix_preserves_native_bytes_and_root_spelling() {
    use std::os::unix::ffi::OsStrExt;
    let temp = tempfile::tempdir().unwrap();
    let mut expected = Vec::new();
    for i in 0..97 {
        let component = format!("node-{i:03}-{}", "x".repeat(i % 29));
        let dir = temp.path().join(&component);
        fs::create_dir(&dir).unwrap();
        let nested = dir.join(std::ffi::OsStr::from_bytes(b"child-\xff\n"));
        fs::create_dir(&nested).unwrap();
        fs::write(nested.join("leaf"), []).unwrap();
        for suffix in [b"".as_slice(), b"child-\xff\n/", b"child-\xff\n/leaf"] {
            expected.push([b"./", component.as_bytes(), b"/", suffix].concat());
        }
    }
    expected.sort_unstable();
    for threads in ["1", "8"] {
        let out =
            invoke(env!("CARGO_BIN_EXE_kujo"), temp.path(), &["-0", "-j", threads, ".", "./"]);
        assert!(out.status.success(), "{:?}", out.stderr);
        let mut paths =
            out.stdout.strip_suffix(&[0]).unwrap().split(|&b| b == 0).collect::<Vec<_>>();
        paths.sort_unstable();
        assert_eq!(paths, expected);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn streaming_batch_steals_preserve_each_path_on_skewed_trees() {
    let temp = tempfile::tempdir().unwrap();
    let mut expected = Vec::new();
    for branch in 0..40 {
        let width = if branch % 11 == 0 { 91 } else { branch % 3 };
        for i in 0..=width {
            let name = format!("b{branch}/child{i}");
            let dir = temp.path().join(&name);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("keep"), []).unwrap();
            fs::write(dir.join("drop"), []).unwrap();
            expected.push(format!("./{name}/keep"));
        }
    }
    fs::write(temp.path().join(".fdignore"), "drop\n").unwrap();
    expected.sort_unstable();
    for threads in ["2", "8", "16", "8"] {
        let out =
            invoke(env!("CARGO_BIN_EXE_kujo"), temp.path(), &["-0", "-j", threads, "-t", "f"]);
        assert!(out.status.success(), "{:?}", out.stderr);
        let text = String::from_utf8(out.stdout).unwrap();
        let mut paths = text.split_terminator('\0').collect::<Vec<_>>();
        paths.sort_unstable();
        assert_eq!(paths, expected);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn file_only_output_still_descends_and_reports_selected_directories() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir_all(root.join("outer/inner")).unwrap();
    fs::write(root.join("outer/.ignore"), "omit\n").unwrap();
    for file in ["keep", "omit"] {
        fs::write(root.join("outer/inner").join(file), []).unwrap();
    }
    for jobs in ["1", "8"] {
        for (flags, expected) in [
            (vec!["-t", "f"], vec!["./outer/inner/keep"]),
            (vec!["-t", "d"], vec!["./outer/", "./outer/inner/"]),
            (vec!["-t", "d", "-t", "f"], vec!["./outer/", "./outer/inner/", "./outer/inner/keep"]),
            (vec!["-t", "f", "-d", "1"], vec![]),
        ] {
            let out = invoke(
                env!("CARGO_BIN_EXE_kujo"),
                root,
                &[&["-j", jobs, "-0"][..], &flags].concat(),
            );
            assert!(out.status.success(), "{:?}", out.stderr);
            let text = String::from_utf8(out.stdout).unwrap();
            let mut paths = text.split_terminator('\0').collect::<Vec<_>>();
            paths.sort_unstable();
            assert_eq!(paths, expected);
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn compiled_leaf_filters_keep_full_paths_folds_and_intersections() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("in")).unwrap();
    for name in ["Exact", "exact", "a.RS", "b.rſ", "c.K", "d.rs", "bad.rs.tmp"] {
        fs::write(tmp.path().join("in").join(name), []).unwrap();
    }
    for jobs in ["1", "8"] {
        for (options, expected) in [
            (vec!["^Exact$"], vec!["Exact"]),
            (vec!["-e", "k"], vec!["c.K"]),
            (vec!["-e", "rs"], vec!["a.RS", "b.rſ", "d.rs"]),
            (vec!["-e", "rs", "^a"], vec!["a.RS"]),
            (vec!["-e", "rs", "-p", "/in/b"], vec!["b.rſ"]),
            (vec!["-e", "rs", "-e", "k", "^[bc]"], vec!["b.rſ", "c.K"]),
            (vec![r"[ad]\.rs$"], vec!["a.RS", "d.rs"]),
        ] {
            let out = invoke(
                env!("CARGO_BIN_EXE_kujo"),
                tmp.path(),
                &[&["-j", jobs, "-0", "-t", "f"][..], &options].concat(),
            );
            assert!(out.status.success(), "{options:?}: {:?}", out.stderr);
            let text = String::from_utf8(out.stdout).unwrap();
            let mut actual = text
                .split_terminator('\0')
                .map(|p| Path::new(p).file_name().unwrap().to_str().unwrap())
                .collect::<Vec<_>>();
            actual.sort_unstable();
            assert_eq!(actual, expected, "{options:?}");
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn parallel_quit_stops_visitors_during_wide_directory_transfers() {
    use std::sync::atomic::AtomicUsize;
    let temp = tempfile::tempdir().unwrap();
    for i in 0..80 {
        let dir = temp.path().join(i.to_string());
        fs::create_dir(&dir).unwrap();
        for n in 0..12 {
            fs::write(dir.join(n.to_string()), []).unwrap();
        }
    }
    for jobs in [2, 4, 8, 16] {
        let mut walk = ignore::WalkBuilder::new(temp.path())
            .standard_filters(false)
            .threads(jobs)
            .parallel_streaming(true)
            .build_parallel();
        walk.linux_leaf_parts();
        walk.linux_batch_workers();
        let files = AtomicUsize::new(0);
        walk.run(|| {
            Box::new(|entry| {
                if entry.unwrap().depth() == 2 && files.fetch_add(1, Ordering::Relaxed) >= 20 {
                    return ignore::WalkState::Quit;
                }
                ignore::WalkState::Continue
            })
        });
        assert!((21..=20 + jobs).contains(&files.load(Ordering::Relaxed)));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn serial_sibling_groups_keep_inherited_rules_across_queue_boundaries() {
    let tmp = tempfile::tempdir().unwrap();
    let mut expected = Vec::new();
    for (branch, count) in [1, 7, 8, 9, 64, 72].into_iter().enumerate() {
        let dir = tmp.path().join(format!("root-{branch}"));
        fs::create_dir(&dir).unwrap();
        let ignored = branch % 2;
        fs::write(dir.join(".ignore"), format!("value-{ignored}\n")).unwrap();
        for child in 0..count {
            let prefix = format!("root-{branch}/{child}/leaf");
            let leaf = tmp.path().join(&prefix);
            fs::create_dir_all(&leaf).unwrap();
            for n in [0, 1] {
                fs::write(leaf.join(format!("value-{n}")), []).unwrap();
            }
            expected.push(format!("./{prefix}/value-{}", 1 - ignored));
        }
    }
    expected.sort_unstable();
    for jobs in ["1", "8"] {
        let out = invoke(env!("CARGO_BIN_EXE_kujo"), tmp.path(), &["-j", jobs, "-0", "-t", "f"]);
        assert!(out.status.success(), "{:?}", out.stderr);
        let text = String::from_utf8(out.stdout).unwrap();
        let mut files = text.split_terminator('\0').collect::<Vec<_>>();
        files.sort_unstable();
        assert_eq!(files, expected);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn smart_case_anchors_distinguish_literals_from_syntax() {
    let tmp = tempfile::tempdir().unwrap();
    for name in ["Makefile", "makefile", "Été", "été"] {
        fs::write(tmp.path().join(name), []).unwrap();
    }
    for jobs in ["1", "8"] {
        for (expr, expected) in [
            ("^Makefile$", vec!["./Makefile"]),
            ("^makefile$", vec!["./Makefile", "./makefile"]),
            ("^Été$", vec!["./Été"]),
            ("^été$", vec!["./Été", "./été"]),
            ("^(?P<File>makefile)$", vec!["./Makefile", "./makefile"]),
            (r"^\x4dakefile$", vec!["./Makefile"]),
        ] {
            let out = invoke(env!("CARGO_BIN_EXE_kujo"), tmp.path(), &["-0", "-j", jobs, expr]);
            assert!(out.status.success(), "{expr:?} {:?}", out.stderr);
            let text = String::from_utf8(out.stdout).unwrap();
            let mut paths = text.split_terminator('\0').collect::<Vec<_>>();
            paths.sort_unstable();
            assert_eq!(paths, expected, "{expr:?}");
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn linux_directory_refills_preserve_long_records_and_subtrees() {
    let temp = tempfile::tempdir().unwrap();
    let mut expected = Vec::new();
    for i in 0..400 {
        let name = format!("{i}-{}", "x".repeat(192));
        let path = temp.path().join(&name);
        if i % 4 == 0 {
            fs::create_dir(&path).unwrap();
            fs::write(path.join("nested"), []).unwrap();
            expected.push(format!("./{name}/nested"));
        } else {
            fs::write(path, []).unwrap();
            expected.push(format!("./{name}"));
        }
    }
    expected.sort_unstable();
    for extra in
        [&["-j", "1"][..], &["-j", "8"], &["-j", "8", "-L"], &["-j", "8", "--one-file-system"]]
    {
        let mut args = vec!["-u", "-0", "-t", "f"];
        args.extend_from_slice(extra);
        let out = invoke(env!("CARGO_BIN_EXE_kujo"), temp.path(), &args);
        assert!(out.status.success(), "{:?}", out.stderr);
        let text = String::from_utf8(out.stdout).unwrap();
        let mut actual = text.split_terminator('\0').collect::<Vec<_>>();
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }
}

#[test]
fn discovery_builtins_expose_exact_arity_alongside_search() {
    for (name, count) in [
        ("find_open", 2),
        ("find_next", 1),
        ("find_close", 1),
        ("find_visit", 3),
        ("find_collect", 3),
    ] {
        let arity = kujo::interpreter::Interpreter::native_function_arity(name).unwrap();
        assert_eq!((arity.min_args, arity.max_args), (count, Some(count)), "{name}");
    }
    assert!(kujo::interpreter::Interpreter::native_function_arity("search_walk").is_some());
}
