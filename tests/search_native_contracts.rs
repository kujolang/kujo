#[path = "support/native_api.rs"]
mod support;

use std::process::Command;

#[test]
fn embedded_search_streams_bytes_and_context_in_both_runtime_modes() {
    support::success(
        r#"
        from std.search import compile, collect_matches, visit
        let pattern := compile(["TODO", "FIXME"], {"fixed": true})
        let result := collect_matches("before\né TODO\nafter\n", pattern, {"before": 1, "after": 1}, 4)
        assert_equal(result["truncated"], false)
        assert_equal(result["statistics"]["matched_lines"], 1)
        let events := result["records"]
        assert_equal(len(events), 3)
        assert_equal(events[0]["kind"], "context")
        assert_equal(events[1]["kind"], "match")
        assert_equal(events[1]["line"], 2)
        assert_equal(events[1]["column"], 4)
        assert_equal(events[1]["offset"], 7)
        assert_equal(events[1]["submatches"], [{"start": 3, "end": 7}])
        assert_equal(events[2]["bytes"], bytes([97, 102, 116, 101, 114, 10]))

        mut seen := 0
        func stop(event) {
            seen += 1
            assert_equal(event["bytes"], bytes([255, 84, 79, 68, 79, 10]))
            return false
        }
        let stats := visit(bytes([255, 84, 79, 68, 79, 10, 84, 79, 68, 79]), pattern, {}, stop)
        assert_equal(stats["stopped"], true)
        assert_equal(seen, 1)

        let encoded := bytes([255, 254, 84, 0, 79, 0, 68, 0, 79, 0, 10, 0])
        let decoded := collect_matches(encoded, pattern, {"encoding": "auto"}, 4)
        assert_equal(decoded["records"][0]["bytes"], bytes([84, 79, 68, 79, 10]))

        let null_pattern := compile("^TODO$", {"null_data": true})
        let null_input := bytes([84, 79, 68, 79, 0, 97, 0])
        let null_result := collect_matches(null_input, null_pattern, {}, 4)
        assert_equal(null_result["records"][0]["bytes"], bytes([84, 79, 68, 79, 0]))

        let captures := compile("(foo)(?<digits>[0-9]+)?", {})
        let capture_result := collect_matches("xfoo12 foo", captures, {"captures": true}, 2)
        let spans := capture_result["records"][0]["submatches"]
        assert_equal(spans[0]["groups"][0], {"index": 0, "name": null, "start": 1, "end": 6})
        assert_equal(spans[0]["groups"][2], {"index": 2, "name": "digits", "start": 4, "end": 6})
        assert_equal(spans[1]["groups"][2], {"index": 2, "name": "digits", "start": null, "end": null})
        "#,
    );
}

#[test]
fn native_search_enforces_capabilities_and_does_not_treat_byte_limit_as_eof() {
    support::failure(
        r#"
        from std.search import compile, visit_file
        func accept(event) { return true }
        visit_file("missing", compile(".", {}), {}, accept)
        "#,
        "filesystem-read",
    );
    support::failure(
        r#"
        from std.search import visit_paths
        func accept(event) { return true }
        visit_paths(["."], {}, accept)
        "#,
        "filesystem-read",
    );
    support::failure(
        r#"
        from std.search import compile, visit_files
        func accept(event) { return true }
        visit_files(["."], compile("hit", {}), {}, {}, accept)
        "#,
        "filesystem-read",
    );
    support::failure(
        r#"
        from std.search import compile, visit
        let pattern := compile("prefix$", {})
        func accept(event) { throw "unexpected artificial end of input" }
        visit("prefix-no", pattern, {"max_bytes": 6}, accept)
        "#,
        "search byte limit exceeded",
    );
    support::failure(
        r#"
        from std.search import compile, visit
        func accept(event) { throw "unexpected match over budget" }
        visit(repeat("a", 100001), compile("a", {}), {}, accept)
        "#,
        "search submatch limit exceeded",
    );
    support::failure(
        r#"
        from std.search import compile, visit
        func accept(event) { return read_file("forbidden") }
        visit("hit\n", compile("hit", {}), {}, accept)
        "#,
        "filesystem-read",
    );
}

#[test]
fn multi_root_search_respects_ignores_and_keeps_file_paths() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    std::fs::create_dir(root.join("sub")).unwrap();
    std::fs::write(root.join(".ignore"), "skip.txt\n").unwrap();
    std::fs::write(root.join("keep.txt"), "hit\n").unwrap();
    std::fs::write(root.join("sub/skip.txt"), "hit\n").unwrap();
    std::fs::write(root.join("sub/keep.txt"), "hit\n").unwrap();
    std::fs::write(
        root.join("test.kujo"),
        r#"
        from std.search import compile, start_file, visit_files
        mut paths := []
        func accept(event) {
            assert_equal(event["kind"], "match")
            paths = push(paths, event["path"])
            return true
        }
        let stats := visit_files(["."], compile("hit", {"fixed": true}), {"types": ["txt"]}, {}, accept)
        assert_equal(stats["files_searched"], 2)
        assert_equal(stats["matches"], 2)
        assert_equal(len(paths), 2)
        func stop_on_diagnostic(event) {
            assert_equal(event["kind"], "diagnostic")
            return false
        }
        let stopped := visit_files(["missing", "."], compile("hit", {}), {}, {}, stop_on_diagnostic)
        assert_equal(stopped["files_searched"], 0)
        assert_equal(stopped["traversal"]["stopped"], true)
        assert_equal(stopped["traversal"]["diagnostics"], 1)
        let pattern := compile("hit", {"fixed": true})
        func always(event) { return true }
        let first := start_file("keep.txt", pattern, {}, always)
        let second := start_file("sub/keep.txt", pattern, {}, always)
        assert_equal(promise_wait(await_task(first))["matches"], 1)
        assert_equal(promise_wait(await_task(second))["matches"], 1)
        "#,
    )
    .unwrap();
    for interpreter in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command
            .args(["run", "test.kujo", "--allow-fs-read"])
            .current_dir(root)
            .env("KUJO_ISOLATED_IMPORTS", "1")
            .env_remove("KUJO_MODULE_PATH");
        if interpreter {
            command.arg("--interpreter");
        }
        let out = command.output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
}

#[test]
fn stdin_search_streams_binary_safe_records_in_both_runtime_modes() {
    use std::io::Write;
    use std::process::Stdio;

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("stdin.kujo");
    std::fs::write(
        &path,
        r#"
        from std.search import compile, visit_stdin
        func accept(event) {
            assert_equal(event["bytes"], bytes([255, 111, 107, 10]))
            assert_equal(event["path"], null)
            return false
        }
        let stats := visit_stdin(compile("ok", {"fixed": true}), {"encoding": "none"}, accept)
        assert_equal(stats["stopped"], true)
        assert_equal(stats["bytes_scanned"], 4)
        "#,
    )
    .unwrap();
    for interpreter in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.arg("run").arg(&path).arg("--untrusted");
        if interpreter {
            command.arg("--interpreter");
        }
        let mut child = command.stdin(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(&[255, 111, 107, 10]).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
}

#[test]
fn native_before_context_drops_inverted_match_metadata_and_bounds_retained_bytes() {
    support::success(
        r#"
        from std.search import compile, collect_matches
        let text := repeat(repeat("a", 4096) + "\n", 24) + "keep\n"
        let result := collect_matches(text, compile("a", {"fixed": true}), {"invert": true, "before": 24}, 25)
        assert_equal(result["truncated"], false)
        assert_equal(result["statistics"]["matches"], 0)
        assert_equal(len(result["records"]), 25)
        assert_equal(result["records"][0]["kind"], "context")
        assert_equal(result["records"][0]["submatches"], [])
        assert_equal(result["records"][23]["submatches"], [])
        assert_equal(result["records"][24]["kind"], "match")
        "#,
    );
    support::failure(
        r#"
        from std.search import compile, visit
        let text := repeat(repeat("a", 809999) + "\n", 10) + "needle\n"
        func accept(event) { throw "unexpected match over before-context budget" }
        visit(text, compile("needle", {"fixed": true}), {"before": 10000}, accept)
        "#,
        "search before-context memory limit exceeded",
    );
}

#[test]
fn collect_matches_charges_capture_metadata_to_its_retention_budget() {
    support::success(
        r#"
        from std.search import compile, collect_matches
        let pattern := compile("(?<letter>a)", {})
        let text := repeat(repeat("a", 32) + "\n", 100)
        let result := collect_matches(text, pattern, {"captures": true}, 100)
        let retained := len(result["records"])
        assert(retained > 0 && retained < 100)
        assert_equal(result["truncated"], true)
        assert_equal(result["statistics"]["stopped"], true)
        assert_equal(result["statistics"]["matched_lines"], retained + 1)
        assert_equal(result["records"][0]["submatches"][0]["groups"][1]["name"], "letter")
        let oversized := collect_matches(repeat("a", 3000), pattern, {"captures": true}, 2)
        assert_equal(oversized["truncated"], true)
        assert_equal(len(oversized["records"]), 0)
        assert_equal(oversized["statistics"]["matches"], 3000)
        "#,
    );
}
