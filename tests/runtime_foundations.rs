use std::{
    io::Write,
    process::{Command, Stdio},
};
fn script(code: &str, input: &[u8], flags: &[&str], success: bool) -> Vec<u8> {
    script_with_error(code, input, flags, success, None)
}

fn script_with_error(
    code: &str,
    input: &[u8],
    flags: &[&str],
    success: bool,
    expected: Option<&str>,
) -> Vec<u8> {
    let mut result = vec![];
    for mode in ["--vm", "--interpreter"] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("main.kujo"), code).unwrap();

        let mut child = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(dir.path())
            .args(["run", mode])
            .args(flags)
            .arg("main.kujo")
            .env("PATH", "")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.success(), success, "{mode}: {:?}", out);
        if let Some(message) = expected {
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(stderr.contains(message), "{mode}: {stderr}");
        }
        if mode == "--vm" {
            result = out.stdout
        } else {
            assert_eq!(result, out.stdout)
        }
    }
    result
}
#[test]
fn stream_roundtrip() {
    assert_eq!(
        script(
            r#"
let s := stream_standard("stdin")
let w := stream_output("x",false)
stream_write(w,stream_read(s,32,10))
stream_write(w,stream_read(s,32,10))
stream_flush(w)
stream_close(w)
let r := stream_input("x")
stream_seek(r,1)
io_emit(stream_read(r,32,null))
assert_true(is_null(stream_read(r,32,null)))
stream_close(r)
stream_close(s)
"#,
            b"\n\xff\0\r\n",
            &[],
            true
        ),
        b"\xff\0\r\n"
    );
    for code in [
        "stream_input(\"main.kujo\")",
        "stream_output(\"x\",true)",
        "stream_read(stream_standard(\"stdin\"),0,null)",
        "stream_close(99)",
        "stream_read(stream_standard(\"stdin\"),1,10)",
    ] {
        script(code, b"xx", &["--untrusted"], false);
    }
}
#[test]
fn tree_snapshot() {
    assert_eq!(
        script(
            r#"
assert_equal(path_normalize("a/../b"),"b")
assert_equal(path_relative("a/b","a"),"b")
assert_true(glob_match("*.txt","test.txt"))
create_dir("src")
let w := watch_start("src")
write_file("src/x","ok")
assert_equal(watch_poll(w),["x"])
assert_equal(watch_poll(w),[])
watch_cancel(w)
assert_equal(tree_list("src"),["x"])
assert_equal(tree_copy("src","dest"),1)
io_emit(read_file("dest/x"))
"#,
            b"",
            &[],
            true
        ),
        b"ok"
    );
    script("tree_copy(\".\",\"b\")", b"", &["--allow-fs-read"], false);
    script("watch_start(\".\")", b"", &["--untrusted"], false);
    script("watch_cancel(999)", b"", &[], false);
}
#[test]
fn children() {
    let exe = serde_json::to_string(env!("CARGO_BIN_EXE_kujo")).unwrap();
    let code = r#"
write_file("worker.kujo","io_emit(read_stdin(1024))")
let h := child_start([EXE,"run","worker.kujo"])
assert_true(is_null(child_wait(h,2)))
assert_true(child_write(h,"abc"))
child_eof(h)
assert_equal(child_wait(h,10000),0)
io_emit(child_read(h,"stdout"))
assert_true(is_null(child_read(h,"stderr")))
child_cancel(h)
let blocked := child_start([EXE,"run","worker.kujo"])
child_cancel(blocked)
"#
    .replace("EXE", &exe);
    assert_eq!(script(&code, b"", &[], true), b"abc");
    script("child_start([])", b"", &[], false);
    script("child_start([\"kujo\"])", b"", &["--untrusted"], false);
}
#[test]
fn redirected_terminal() {
    script(
        "assert_true(is_null(terminal_size()))\nassert_false(terminal_is_tty(\"stdin\"))",
        b"",
        &[],
        true,
    );
    for (s, flags) in [
        ("terminal_key(5)", vec![]),
        ("terminal_key(60001)", vec![]),
        ("terminal_size()", vec!["--untrusted"]),
        ("terminal_key(1)", vec!["--allow-env-read"]),
    ] {
        script(s, b"", &flags, false);
    }
}
#[cfg(unix)]
#[test]
fn terminal_restores_echo() {
    use nix::{
        pty::openpty,
        sys::termios::{tcgetattr, LocalFlags},
    };
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("key.kujo");
    std::fs::write(&file,"assert_true(terminal_is_tty(\"stdin\"))\nassert_true(is_null(terminal_key(20)))\nlet key := terminal_key(4000)\nio_emit(key[0])").unwrap();
    let p = openpty(None, None).unwrap();
    let before = tcgetattr(&p.slave).unwrap();
    let mut master = std::fs::File::from(p.master);
    let c = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .arg("run")
        .arg(file)
        .stdin(Stdio::from(p.slave.try_clone().unwrap()))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    for _ in 0..300 {
        if !tcgetattr(&p.slave).unwrap().local_flags.contains(LocalFlags::ECHO) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    std::thread::sleep(std::time::Duration::from_millis(100));
    master.write_all(b"x").unwrap();
    let o = c.wait_with_output().unwrap();
    assert_eq!(before, tcgetattr(&p.slave).unwrap());
    assert_eq!(o.stdout, b"x");
}
#[test]
fn modules_preserve_authority() {
    script(
        r#"from std.stream import input
input("main.kujo")"#,
        b"",
        &["--untrusted"],
        false,
    );
    assert_eq!(
        script(
            r#"from std.stream import standard, write, close
from std.fs import path_normalize
from std.process import start
from std.terminal import is_tty
let out := standard("stdout")
write(out,path_normalize("a/../b"))
close(out)"#,
            b"",
            &[],
            true
        ),
        b"b"
    );
}
#[test]
fn resource_limits_and_stale_handles() {
    for code in [
        "let s := stream_standard(\"stdin\")\nstream_close(s)\nstream_read(s,1,null)",
        "for n in range(0,65) { stream_standard(\"stdin\") }",
        "let w := watch_start(\".\")\nwatch_cancel(w)\nwatch_poll(w)",
        "tree_copy(\".\",\".\")",
        "child_start([repeat(\"x\",8388608)])",
        "stream_read(stream_standard(\"stdin\"),8388609,null)",
    ] {
        script(code, b"", &[], false);
    }
}

#[test]
fn polling_delta_and_copy_failures() {
    let code = r#"
create_dir("source")
write_file("source/item","a")
let changes := watch_start("source")
write_file("source/item","longer",true)
assert_equal(watch_poll(changes),["item"])
assert_true(os_chdir("source"))
delete_file("item")
assert_equal(watch_poll(changes),["item"])
watch_cancel(changes)
"#;
    script(code, b"", &[], true);
    script("tree_copy(\".\",\"out\")", b"", &["--allow-fs-write"], false);
    script("tree_list(\"main.kujo\")", b"", &[], false);
    script("glob_match(repeat(\"a\",4097),\"x\")", b"", &[], false);
}
#[test]
fn incremental_child_and_dual_drain() {
    let code = r#"
write_file("worker.kujo","io_emit(read_stdin(1048576))\neprint(repeat(\"z\",131072))")
let p := child_start([EXE,"run","worker.kujo"])
assert_true(child_write(p,repeat("a",65536)))
assert_true(child_write(p,repeat("b",65536)))
child_eof(p)
assert_equal(child_wait(p,20000),0)
assert_equal(byte_length(child_read(p,"stdout")),131072)
assert_true(byte_length(child_read(p,"stderr")) >= 131072)
child_cancel(p)
"#
    .replace("EXE", &serde_json::to_string(env!("CARGO_BIN_EXE_kujo")).unwrap());
    script(&code, b"", &[], true);
}
#[test]
fn buffered_stream_records() {
    let code = r#"
let s := stream_input("main.kujo")
stream_seek(s,1)
let out := stream_standard("stdout")
stream_write(out,stream_read(s,3,null))
stream_close(s)
stream_close(out)
let r := stream_standard("stdin")
io_emit(stream_read(r,8,0))
io_emit(stream_read(r,8,0))
io_emit(stream_read(r,8,0))
assert_true(is_null(stream_read(r,8,0)))
stream_close(r)
"#;
    assert_eq!(script(code, b"\0a\0last", &[], true), b"let\0a\0last");
}

#[test]
fn child_wait_reports_undelivered_input() {
    let code = r#"
let p := child_start([EXE,"--version"])
assert_true(child_write(p,repeat("x",4194304)))
child_eof(p)
child_wait(p,20000)
"#
    .replace("EXE", &serde_json::to_string(env!("CARGO_BIN_EXE_kujo")).unwrap());
    script_with_error(&code, b"", &[], false, Some("child stdin write failed"));
}

#[test]
fn glob_reuse_respects_pattern_and_path_changes() {
    script(
        r#"
assert_true(glob_match("src/**/test_*.kujo","src/lib/test_one.kujo"))
assert_false(glob_match("src/**/test_*.kujo","src/lib/skip.kujo"))
assert_true(glob_match("*.txt","note.txt"))
assert_false(glob_match("*.txt","dir/note.txt"))
assert_true(glob_match("src/**/test_*.kujo","src/test_two.kujo"))
"#,
        b"",
        &["--untrusted"],
        true,
    );
    script("glob_match(\"*\",\"ok\")\nglob_match(\"[\",\"x\")", b"", &["--untrusted"], false);
}

#[test]
fn tree_walk_and_watch_use_native_component_order() {
    script(
        r#"
create_dir("source")
write_file("source/a.txt","file")
create_dir("source/a")
write_file("source/a/z","last")
write_file("source/a/b","first")
write_file("source/m","old")
write_file("source/x","old")
let expected := ["a",path_normalize("a/b"),path_normalize("a/z"),"a.txt","m","x"]
assert_equal(tree_list("source"),expected)
assert_equal(tree_copy("source","dest"),6)
assert_equal(tree_list("dest"),expected)
assert_equal(read_file("dest/a/z"),"last")
let w := watch_start("source")
assert_equal(watch_poll(w),[])
delete_file("source/a.txt")
write_file("source/b","new")
write_file("source/m","longer",true)
delete_file("source/x")
create_dir("source/x")
write_file("source/z","new")
assert_equal(watch_poll(w),["a.txt","b","m","x","z"])
assert_equal(watch_poll(w),[])
delete_file("source/z")
assert_equal(watch_poll(w),["z"])
watch_cancel(w)
"#,
        b"",
        &[],
        true,
    );
}
