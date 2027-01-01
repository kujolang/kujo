use std::{
    io::Write,
    process::{Command, Stdio},
};
fn script(code: &str, input: &[u8], flags: &[&str], success: bool) -> Vec<u8> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("main.kujo"), code).unwrap();
    let mut result = vec![];
    for mode in ["--vm", "--interpreter"] {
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
