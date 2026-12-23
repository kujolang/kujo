use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn check(args: &[&str], input: &[u8], expected: &[u8]) {
    let output = run(args, input);
    assert!(output.status.success(), "{args:?}: {output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(output.stdout, expected, "{args:?}");
}

#[test]
fn first_run() {
    check(
        &["awk", "-F,", r#"{ sum[$1] += $2 } END { print sum["a"] }"#],
        b"a,2\nb,5\na,3\n",
        b"5\n",
    );
    check(
        &["jq", "-r", ".items[] | select(.ready) | .name"],
        br#"{"items":[{"name":"ok","ready":true}]}"#,
        b"ok\n",
    );
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("small file");
    std::fs::write(&file, b"abc").unwrap();
    let name = file.to_str().unwrap();
    check(&["du", "-b", name], b"", format!("3\t{name}\n").as_bytes());
}
