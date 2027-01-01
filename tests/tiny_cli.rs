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
