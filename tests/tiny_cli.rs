use std::{
    io::Write,
    process::{Command, Output, Stdio},
};
const EXE: &str = env!("CARGO_BIN_EXE_kujo");
fn invoke(dir: &std::path::Path, a: &[&str], input: &[u8]) -> Output {
    let mut c = Command::new(EXE)
        .args(a)
        .current_dir(dir)
        .env("PATH", "")
        .env_remove("KUJO_PACK_PATH")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = c.stdin.take().unwrap();
    std::thread::scope(|s| {
        s.spawn(move || {
            let _ = stdin.write_all(input);
        });
        c.wait_with_output().unwrap()
    })
}
fn check(a: &[&str], input: &[u8], expected: &[u8]) {
    let dir = tempfile::tempdir().unwrap();
    let o = invoke(dir.path(), a, input);
    assert!(o.status.success(), "{a:?} {o:?}");
    assert_eq!(o.stdout, expected, "{a:?}");
    assert!(o.stderr.is_empty(), "{o:?}");
}
#[test]
fn inspect() {
    check(&["cat", "--", "-"], b"a\xff\0\n", b"a\xff\0\n");
    check(&["cat", "-bsA"], b"\t\n\n\n\0", b"     1\t^I$\n$\n     2\t^@");
    check(&["wc", "-l"], b"a\nb", b"1\n");
    check(&["wc", "-wmcL"], "é fg".as_bytes(), b"      2       4       5       4\n");
    check(&["head", "-n1"], b"hello\nthere", b"hello\n");
    check(&["tail", "-n+2"], b"hello\nthere", b"there");
    check(&["tail", "-zc3"], b"abc\0d", b"c\0d");
    check(&["head", "-c", "-2"], b"hello", b"hel");
    check(&["base64", "-w2"], b"abc", b"YW\nJj\n");
    check(&["base64", "-di"], b"YW!Jj", b"abc");
    check(&["hexdump", "-s1", "-n2"], b"ABC", b"0000001 4342\n0000003\n");
    check(&["hexdump","-C"],b"0123456789abcdef",b"00000000  30 31 32 33 34 35 36 37  38 39 61 62 63 64 65 66  |0123456789abcdef|\n00000010\n");
}
#[test]
fn fields_and_argv() {
    check(&["cut", "-d:", "-f2,4", "--output-delimiter=|"], b"a:b:c:d", b"b|d\n");
    check(&["cut", "-b2-3", "-z", "--complement"], b"abcd\0", b"ad\0");
    check(&["tr", "-s", "[:lower:]", "[:upper:]"], b"book", b"BOK");
    check(&["tr", "-d", "0-9"], b"4a2b", b"ab");
    check(&["echo", "-ne", "a\\tb"], b"", b"a\tb");
    check(&["xargs", "-0", "-n2"], b"a b\0c\0d\0", b"a b c\nd\n");
    check(
        &["xargs", "--allow-process-exec", "-I{}", EXE, "echo", "[{}]"],
        b"x y\nz",
        b"[x y]\n[z]\n",
    );
    check(&["xargs", "-n1", EXE, "echo", "--"], b"'a b' c", b"a b\nc\n");
    let tmp = tempfile::tempdir().unwrap();
    assert!(!invoke(tmp.path(), &["xargs", "--untrusted", EXE, "echo"], b"x").status.success());
}
#[test]
fn ordering() {
    check(&["sort", "-t:", "-k2,2nr"], b"a:1\nb:12\nc:4", b"b:12\nc:4\na:1\n");
    check(&["sort", "-uf"], b"x\nA\na\n", b"A\nx\n");
    check(&["uniq", "-c"], b"x\nx\ny\n", b"      2 x\n      1 y\n");
    check(&["uniq", "-iDz"], b"A\0a\0B\0", b"A\0a\0");
    let tmp = tempfile::tempdir().unwrap();
    let input = (0..5000).rev().map(|i| format!("{i}\n")).collect::<String>();
    let output = invoke(tmp.path(), &["sort", "-nS4K", "-T", "."], input.as_bytes());
    assert!(output.status.success(), "{:?}", output.stderr);
    let expected = (0..5000).map(|i| format!("{i}\n")).collect::<String>();
    assert_eq!(output.stdout, expected.as_bytes());
    assert_eq!(tmp.path().read_dir().unwrap().count(), 0);
    assert!(!invoke(tmp.path(), &["sort", "-S4K", "-T", ".", "-", "missing"], input.as_bytes())
        .status
        .success());
    assert_eq!(tmp.path().read_dir().unwrap().count(), 0);
}
#[test]
fn diff_hunks() {
    let d = tempfile::tempdir().unwrap();
    for (p, b) in [("a", "one\ntwo\n"), ("b", "one\nthree\n")] {
        std::fs::write(d.path().join(p), b).unwrap()
    }
    for (flag,expected) in [("--","2c2\n< two\n---\n> three\n"),("-u","--- a\n+++ b\n@@ -1,2 +1,2 @@\n one\n-two\n+three\n"),("-q","Files a and b differ\n"),("-c","*** a\n--- b\n***************\n*** 1,2 ****\n  one\n! two\n--- 1,2 ----\n  one\n! three\n")]{let o=invoke(d.path(),&["diff",flag,"a","b"],b"");assert_eq!(o.status.code(),Some(1));assert_eq!(o.stdout,expected.as_bytes())}
    assert_eq!(invoke(d.path(), &["diff", "a", "missing"], b"").status.code(), Some(2));
    assert!(invoke(d.path(), &["diff", "-i", "a", "-"], b"ONE\nTWO\n").status.success());
}
#[test]
fn pipeline_without_external_executables() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    std::fs::create_dir(dir.join("input")).unwrap();
    std::fs::write(dir.join("input/a.txt"), b"ok:y\nok:x\nignore:a\n").unwrap();
    std::fs::write(dir.join("input/b space.txt"), b"ok:x\nok:z\n").unwrap();
    let du = invoke(dir, &["du", "-b", "input/a.txt"], b"");
    assert!(du.status.success(), "{du:?}");
    assert!(du.stdout.starts_with(b"19\t"), "{du:?}");
    std::fs::write(dir.join("bytes"), [0, 10, 255, 128, 13, 0]).unwrap();
    std::fs::write(dir.join("pipe.kujo"),r#"
let exe := args()[0]
func pipeline(stages) {
 let p := pipe_bytes(stages,{"timeout_ms":15000})
 assert_true(p["success"])
 for stage in p["stages"] { assert_equal(stage["exitcode"],0) }
 io_emit(p["stdout"])
}
pipeline([[exe,"find","-0","-e","txt",".","input"],[exe,"xargs","-0","--allow-process-exec",exe,"grep","-I","^ok:"],[exe,"cut","-d:","-f2"],[exe,"sort"],[exe,"uniq","-c"],[exe,"head","-n2"]])
pipeline([[exe,"cat","bytes"],[exe,"base64"],[exe,"base64","-d"]])
pipeline([[exe,"yes","ok"],[exe,"head","-n2"]])
"#).unwrap();
    for mode in ["--vm", "--interpreter"] {
        let o = invoke(dir, &["run", mode, "--allow-process-exec", "pipe.kujo", "--", EXE], b"");
        assert!(o.status.success(), "{o:?}");
        assert_eq!(o.stdout, b"      2 x\n      1 y\n\0\n\xff\x80\r\0ok\nok\n")
    }
}
#[cfg(unix)]
#[test]
fn inode_and_threshold() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("data")).unwrap();
    std::fs::write(d.path().join("data/a"), b"a").unwrap();
    let out = invoke(d.path(), &["du", "--inodes", "--threshold=2", "data"], b"");
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"2\tdata\n");
}
#[test]
fn alias_conflict() {
    let d = tempfile::tempdir().unwrap();
    let pack = d.path().join(".kujo/packs/local");
    std::fs::create_dir_all(&pack).unwrap();
    std::fs::write(pack.join("kujo-pack.yaml"),"id: local-tools\nnamespace: cat\nname: Local\nversion: 1.0.0\ndescription: Local commands\ncommands: []\n").unwrap();
    let o = invoke(d.path(), &["cat"], b"test");
    assert!(String::from_utf8_lossy(&o.stderr).contains("namespace conflicts"), "{o:?}");
}
#[test]
fn nul_file_lists_and_totals() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a b"), b"z\n").unwrap();
    std::fs::write(d.path().join("c"), b"a\n").unwrap();
    for (args, expected) in [
        (vec!["wc", "--files0-from=-", "--total=only", "-l"], "2\n"),
        (vec!["sort", "--files0-from=-"], "a\nz\n"),
    ] {
        let o = invoke(d.path(), &args, b"a b\0c\0");
        assert!(o.status.success(), "{o:?}");
        assert_eq!(o.stdout, expected.as_bytes())
    }
}
#[test]
fn discovery_predicates() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("data")).unwrap();
    std::fs::write(dir.path().join("data/a.txt"), b"yes").unwrap();
    std::fs::write(dir.path().join("data/b.log"), b"no").unwrap();
    let out = invoke(
        dir.path(),
        &["find", "--tiny", "data", "-maxdepth", "1", "-type", "f", "-name", "*.txt", "-print0"],
        b"",
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8(out.stdout).unwrap().replace('\\', "/"), "data/a.txt\0");
    let denied =
        invoke(dir.path(), &["find", "--tiny", "data", "-exec", EXE, "echo", "{}", ";"], b"");
    assert!(!denied.status.success())
}

#[test]
fn binary_boundaries_and_multiple_files() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    std::fs::write(d.join("a"), b"a\n\n").unwrap();
    std::fs::write(d.join("b"), b"\nb\n").unwrap();
    for (a, expected) in [
        (vec!["cat", "-ns", "a", "b"], "     1\ta\n     2\t\n     3\tb\n"),
        (vec!["head", "-n1", "a", "b"], "==> a <==\na\n\n==> b <==\n\n"),
        (vec!["tail", "-q", "-n1", "a", "b"], "\nb\n"),
        (vec!["wc", "-c", "a", "b"], "3 a\n3 b\n6 total\n"),
        (vec!["wc", "--total=never", "-l", "a", "b"], "2 a\n2 b\n"),
        (vec!["sort", "-u", "a", "b"], "\na\nb\n"),
    ] {
        let out = invoke(d, &a, b"");
        assert!(out.status.success(), "{a:?} {out:?}");
        assert_eq!(out.stdout, expected.as_bytes(), "{a:?}");
    }
    let source = (0..131073).map(|v| v as u8).collect::<Vec<_>>();
    let encoded = invoke(d, &["base64", "-w0"], &source);
    assert!(encoded.status.success());
    assert!(!encoded.stdout.contains(&10));
    let decoded = invoke(d, &["base64", "--decode"], &encoded.stdout);
    assert!(decoded.status.success());
    assert!(decoded.stdout == source);
    check(&["head", "-zn-1"], b"abc\0d\0last", b"abc\0d\0");
    check(&["tail", "-c+3"], b"abcdef", b"cdef");
    check(&["cut", "-s", "-d:", "-f2-"], b"one\na:b:c\n", b"b:c\n");
    check(&["tr", "-cd", "[:digit:]"], b"a1b2\n", b"12");
    check(&["tr", "-t", "abc", "xy"], b"cab", b"cxy");
    check(&["echo", "-e", "a\\x21\\0101\\c", "more"], b"", b"a!A");
}
#[test]
fn order_and_comparison_modes() {
    check(&["sort", "-V"], b"v10\nv2\n", b"v2\nv10\n");
    check(&["sort", "-h"], b"1M\n2K\n", b"2K\n1M\n");
    check(&["sort", "-M"], b"dec\nJan\n", b"Jan\ndec\n");
    check(&["sort", "-sn"], b"2 b\n2 a\n1 c", b"1 c\n2 b\n2 a\n");
    check(&["sort", "-zru"], b"ab\0aa\0aa\0", b"ab\0aa\0");
    check(&["uniq", "-df1"], b"a x\nb x\nc y", b"a x\n");
    check(&["uniq", "-us1", "-w1"], b"ax\nbx\ncy", b"cy\n");
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    std::fs::write(d.join("a"), b"b\na\n").unwrap();
    assert_eq!(invoke(d, &["sort", "-C", "a"], b"").status.code(), Some(1));
    assert!(invoke(d, &["sort", "-o", "a", "a"], b"").status.success());
    assert_eq!(std::fs::read(d.join("a")).unwrap(), b"a\nb\n");
    let out = invoke(d, &["diff", "-D", "NEW", "a", "-"], b"a\nc\n");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout, b"a\n#ifndef NEW\nb\n#else /* NEW */\nc\n#endif /* NEW */\n");
    let out = invoke(d, &["diff", "a", "-"], b"a\0b");
    assert_eq!(out.stdout, b"Binary files a and - differ\n");
    assert!(invoke(d, &["diff", "-w", "a", "-"], b" a \nb\n").status.success());
}
#[test]
fn usage_errors_and_capability_boundaries() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    std::fs::write(d.join("input"), b"abc").unwrap();
    for a in [
        vec!["cat", "--untrusted", "input"],
        vec!["sort", "--allow-fs-read", "-o", "out", "input"],
        vec!["cut", "-b0"],
        vec!["head", "--lines=bad"],
        vec!["tr", "z-a", "x"],
        vec!["xargs", "-P129"],
        vec!["xargs", "-n0"],
        vec!["xargs", "-s2"],
    ] {
        let out = invoke(d, &a, b"abc");
        assert_eq!(out.status.code(), Some(2), "{a:?} {out:?}");
        assert!(out.stdout.is_empty());
        assert!(!out.stderr.is_empty());
    }
    assert!(!d.join("out").exists());
    assert_eq!(invoke(d, &["base64", "-d"], b"Zg").status.code(), Some(1));
    assert_eq!(invoke(d, &["xargs", "nonexistent-kujo-fixture"], b"abc").status.code(), Some(127));
    check(&["xargs", "-r"], b"", b"");
    check(&["xargs", "-d:", "-n1"], b"one:two", b"one\ntwo\n");
    check(&["xargs", "-P2", "-n1", EXE, "echo"], b"same same", b"same\nsame\n");
}

#[test]
fn long_options_belong_to_the_command() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("keep");
    std::fs::write(&dest, b"original").unwrap();
    for args in [["sort", "--output-delimiter=keep"], ["wc", "--count"], ["cat", "--lines"]] {
        let o = invoke(dir.path(), &args, b"b\na\n");
        assert_eq!(o.status.code(), Some(2), "{args:?}");
        assert!(String::from_utf8_lossy(&o.stderr).contains("unknown option"));
    }
    assert_eq!(std::fs::read(dest).unwrap(), b"original");
    check(&["head", "--lines=1"], b"a\nb\n", b"a\n");
    check(&["wc", "--lines"], b"a\nb\n", b"2\n");
}

#[test]
fn exact_numeric_and_folded_order() {
    check(&["sort","-nu"],b"9007199254740993\n9007199254740992\n-.05\n-2\n-0\n0.00\n.001\n0.00100\n.00100000000000001\n",
        b"-2\n-.05\n-0\n.001\n.00100000000000001\n9007199254740992\n9007199254740993\n");
    check(&["sort", "-dfiu"], b"Z\na!\nA\nB\xff\n", b"a!\nB\xff\nZ\n");
}

#[test]
fn spill_separator_does_not_consume_record_budget() {
    let mut input = vec![b'a'; 8 << 20];
    let dir = tempfile::tempdir().unwrap();
    let result = invoke(dir.path(), &["sort", "-S1K"], &input);
    assert!(result.status.success());
    input.push(b'\n');
    assert!(result.stdout == input);
    *input.last_mut().unwrap() = b'a';
    assert_eq!(invoke(dir.path(), &["sort"], &input).status.code(), Some(2));
}

#[test]
fn base64_padding_ends_the_stream() {
    let dir = tempfile::tempdir().unwrap();
    let mut data = b"YQ==".to_vec();
    data.resize(49152, b'\n');
    check(&["base64", "-d"], &data, b"a");
    data.extend_from_slice(b"Yg==");
    let result = invoke(dir.path(), &["base64", "-di"], &data);
    assert_eq!(result.status.code(), Some(1));
}

#[test]
fn xargs_counts_final_item_and_expanded_argv() {
    let dir = tempfile::tempdir().unwrap();
    let mut data = vec![0; 262145];
    *data.last_mut().unwrap() = b'x';
    let result = invoke(dir.path(), &["xargs", "-0"], &data);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert_eq!(invoke(dir.path(), &["xargs", "-r", "-n0"], b"").status.code(), Some(2));

    let limit = (EXE.len() + 1 + 5 + 3).to_string();
    let args = ["xargs", "-s", &limit, "-I{}", EXE, "echo", "{}{}"];
    check(&args, b"x\n", b"xx\n");
    assert_eq!(invoke(dir.path(), &args, b"xx\n").status.code(), Some(2));
}

#[test]
fn count_bytes_and_words_across_chunk_boundaries() {
    let mut input = vec![b'x'; 65535];
    input.extend_from_slice("é\u{2003}a\u{b}b\n".as_bytes());
    input.extend_from_slice(b"\xffc");
    check(&["wc", "-lc"], &input, b"      1   65546\n");
    check(&["wc", "-lwmc"], &input, b"      1       4   65542   65546\n");
    check(&["wc", "-w"], b"a\x0bb\tc\rd\x0ce", b"5\n");
}

#[test]
fn cat_tracks_partial_lines_across_files_and_buffers() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("first"), vec![b'a'; 65536]).unwrap();
    let mut expected = b"     1\t".to_vec();
    expected.extend(vec![b'a'; 65536]);
    expected.extend_from_slice(b"b^I^@M-^?$$\n$\n     2\tc");
    let o = invoke(d.path(), &["cat", "-bsA", "first", "-"], b"b\t\0\xff$\n\n\nc");
    assert!(o.status.success());
    assert!(o.stdout == expected);
    check(&["cat", "-v"], b"\t\r\n", b"\t^M\n");
    check(&["cat", "-T"], b"\t\0\xff", b"^I\0\xff");
}

#[test]
fn byte_ranges_and_reused_group_buffers() {
    check(
        &["cut", "-b2-3,4,6-,99", "--output-delimiter=:"],
        b"abcdefgh\nab\n\n",
        b"bc:d:fgh\nb\n\n",
    );
    check(
        &["cut", "-zb2,4-6,5-7,12", "--complement", "--output-delimiter=:"],
        b"abcdefghij\0abc",
        b"a:c:hij\0a:c\0",
    );
    check(
        &["uniq", "-i", "-f1", "-s1", "-w2", "-c"],
        b"a alpha\nlong AL\nx bb\nz BB\nq X",
        b"      2 a alpha\n      2 x bb\n      1 q X\n",
    );
    check(&["uniq", "-D"], b"\n\nx\ny\ny\n", b"\n\ny\ny\n");
}

#[test]
fn diff_preserves_tie_order_and_cell_limit() {
    let d = tempfile::tempdir().unwrap();
    let left = d.path().join("left");
    std::fs::write(&left, b"A\nB\nA\nC\n").unwrap();
    let o = invoke(d.path(), &["diff", "left", "-"], b"B\nA\nB\nC\n");
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(o.stdout, b"1d0\n< A\n3a3\n> B\n");

    std::fs::write(&left, b"one\nTWO\nthree\n").unwrap();
    let o = invoke(d.path(), &["diff", "-ib", "left", "-"], b"ONE\ntwo  \n");
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(o.stdout, b"3d2\n< three\n");

    std::fs::write(&left, b"x\n".repeat(4096)).unwrap();
    let o = invoke(d.path(), &["diff", "left", "-"], &b"y\n".repeat(4096));
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("comparison cells"));
    let o = invoke(d.path(), &["diff", "-q", "left", "-"], &b"y\n".repeat(4096));
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(o.stdout, b"Files left and - differ\n");
}

#[test]
fn spill_preserves_stable_keys_and_staged_outputs() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    let input = (0..300).map(|i| format!("{i}:{}:tail\0", i % 3)).collect::<String>();
    let expected = (0..3)
        .flat_map(|k| (k..300).step_by(3).map(move |i| format!("{i}:{k}:tail\0")))
        .collect::<String>();
    let output = invoke(dir, &["sort", "-zst:", "-k2,2", "-S1K"], input.as_bytes());
    assert!(output.status.success());
    assert_eq!(output.stdout, expected.as_bytes());
    std::fs::write(dir.join("out"), &input).unwrap();
    let output = invoke(dir, &["sort", "-zut:", "-k2,2r", "-S1K", "-o", "out", "out"], b"");
    assert!(output.status.success());
    assert_eq!(std::fs::read(dir.join("out")).unwrap(), b"2:2:tail\x001:1:tail\x000:0:tail\0");
    std::fs::write(dir.join("out"), b"a\na\nb\n").unwrap();
    assert!(invoke(dir, &["uniq", "out", "out"], b"").status.success());
    assert_eq!(std::fs::read(dir.join("out")).unwrap(), b"a\nb\n");
    assert!(!invoke(dir, &["sort", "-o", "out", "out", "missing"], b"").status.success());
    assert_eq!(std::fs::read(dir.join("out")).unwrap(), b"a\nb\n");
    check(
        &["sort", "-st:", "-k2,3", "-k1,1r"],
        b"a:b:z\nc:b:a\nb:b:a\nx\nz:",
        b"z:\nx\nc:b:a\nb:b:a\na:b:z\n",
    );
}

#[test]
fn retained_windows_wrap_and_preserve_unterminated_records() {
    for (flag, sep) in [("-n", '\n'), ("-zn", '\0')] {
        let mut rows =
            (0..2000).map(|i| format!("{i}{}{sep}", "a".repeat(i % 41))).collect::<Vec<_>>();
        rows.push("final".to_owned());
        let input = rows.concat();
        let split = rows.len() - 37;
        check(&["tail", flag, "37"], input.as_bytes(), rows[split..].concat().as_bytes());
        check(&["head", flag, "-37"], input.as_bytes(), rows[..split].concat().as_bytes());
    }
    let d = tempfile::tempdir().unwrap();
    let long = vec![b'a'; (8 << 20) + 1];
    for args in [["tail", "-n1"], ["head", "-n-1"]] {
        let o = invoke(d.path(), &args, &long);
        assert_eq!(o.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&o.stderr).contains("record exceeds"));
    }
}
#[test]
fn binary_chunks_across_files_and_decode_blocks() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a"), b"aaaaa").unwrap();
    let o = invoke(d.path(), &["hexdump", "a", "-"], &[b'a'; 28]);
    assert!(o.status.success());
    assert_eq!(
        o.stdout,
        b"0000000 6161 6161 6161 6161 6161 6161 6161 6161\n*\n0000020 0061\n0000021\n"
    );
    check(
        &["hexdump", "-v", "-s1", "-n19"],
        &[b'a'; 33],
        b"0000001 6161 6161 6161 6161 6161 6161 6161 6161\n0000011 6161 0061\n0000014\n",
    );
    check(&["base64", "-d"], &b"YWJj\n".repeat(15000), &b"abc".repeat(15000));
    check(&["base64", "-di"], &b"YW!Jj".repeat(15000), &b"abc".repeat(15000));
}

#[test]
fn xargs_keeps_empty_arguments_and_validates_before_dispatch() {
    check(&["xargs", "-L1"], b"\"a b\" 'c d' x\\ y\n\"\" b\n", b"a b c d x y\n b\n");
    check(&["xargs", "-d:", "-n2"], b"a::b::", b"a \nb \n");
    check(&["xargs", "-0", "-n1"], b"\0a b\0\0z", b"\na b\n\nz\n");
    check(&["xargs", "-I{}", EXE, "echo", "fixed", "<{}>"], b"a b\nc", b"fixed <a b>\nfixed <c>\n");
    let d = tempfile::tempdir().unwrap();
    for input in [&b"ok\n'broken"[..], b"ok\ninvalid\xff", b"ok\ntrailing\\"] {
        let result = invoke(d.path(), &["xargs", "-n1", EXE, "echo"], input);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
    }
}

#[test]
fn field_selection_and_translation_modes() {
    check(&["cut", "-d,", "-f1,2"], b"a,,c,d\nplain\n", b"a,\nplain\n");
    check(&["cut", "-d,", "-f1,2", "--complement"], b"a,,c,d\nplain\n", b"c,d\nplain\n");
    check(&["tr", "a-z", "A-Z"], b"a\0z\xff", b"A\0Z\xff");
    check(&["tr", "-cd", "[a*4096]b"], b"a1b2a", b"aba");
    check(&["tr", "abc", "[]*3]"], b"aba", b"]]]");
    check(&["tr", "-ds", "0-9", "x"], &b"x1x2".repeat(20000), b"x");
    let dir = tempfile::tempdir().unwrap();
    let out = invoke(dir.path(), &["tr", "-d", "[a*8M][:digit:]"], b"");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("set too large"));
}

#[test]
fn hexdump_partial_binary_rows() {
    let input = b"\0\x7f\x80\xffa";
    check(
        &["hexdump", "-Cv"],
        input,
        b"00000000  00 7f 80 ff 61                                    |....a|\n00000005\n",
    );
    check(&["hexdump", "-v"], input, b"0000000 7f00 ff80 0061\n0000005\n");
}
