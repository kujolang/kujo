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
