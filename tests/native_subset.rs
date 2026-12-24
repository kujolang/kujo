//! Linux qualification of the opt-in standalone subset. Use the same CLI
//! build for the VM and compiler. Never invoke the interpreter as a fallback.
#![cfg(all(
    feature = "experimental-aot",
    feature = "runtime-network",
    target_os = "linux",
    target_arch = "x86_64"
))]

use std::{
    fs,
    io::Seek,
    path::Path,
    process::{Command, Output},
};

const CLI: &str = env!("CARGO_BIN_EXE_kujo");

// Each execution has its own working directory and input descriptor. The
// parent retains a duplicate to observe reads, including on early traps.
fn execute(dir: &Path, args: &[&str], input: &[u8]) -> (Output, u64) {
    fs::create_dir(dir).unwrap();
    let path = dir.join("stdin");
    fs::write(&path, input).unwrap();
    let mut file = fs::File::open(&path).unwrap();
    let out = Command::new("timeout")
        .args(["-k", "1", "8"])
        .args(args)
        .current_dir(dir)
        .stdin(file.try_clone().unwrap())
        .env("NO_COLOR", "1")
        .env("LC_ALL", "C")
        .output()
        .unwrap();
    assert_eq!(fs::read_dir(dir).unwrap().count(), 1, "{args:?}");
    assert_eq!(fs::read(path).unwrap(), input);
    (out, file.stream_position().unwrap())
}

fn check(source: &str, input: &[u8], expected: &[u8], error: Option<&str>) {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    fs::write(dir.join("program.kujo"), source).unwrap();
    let build = Command::new(CLI)
        .current_dir(dir)
        .args(["native", "program.kujo", "-o", "program"])
        .output()
        .unwrap();
    assert!(
        build.status.success() && build.stdout.is_empty() && build.stderr.is_empty(),
        "{source}\n{build:?}"
    );
    let (vm, read) = execute(&dir.join("vm"), &[CLI, "run", "--vm", "../program.kujo"], input);
    let (elf, native_read) = execute(&dir.join("elf"), &["../program"], input);
    assert_eq!(vm.status.code(), Some(if error.is_some() { 4 } else { 0 }), "{source}\n{vm:?}");
    assert_eq!(vm.stdout, expected, "{source}\ninput={input:?}");
    assert_eq!(elf.status, vm.status, "{source}\n{elf:?}");
    assert_eq!(elf.stdout, vm.stdout, "{source}\ninput={input:?}");
    assert_eq!(native_read, read, "{source}\ninput={input:?}");
    assert!(elf.stderr.is_empty(), "{source}\n{elf:?}");
    if let Some(reason) = error {
        // ELF signals the runtime category via status 4 without VM diagnostics.
        let diagnostic = String::from_utf8(vm.stderr).unwrap();
        assert!(diagnostic.contains("KUJOVM001") && diagnostic.contains(reason), "{diagnostic}");
    } else {
        assert_eq!(vm.stderr, elf.stderr, "{source}");
    }
    println!(
        "VM/ELF match: stdin={} bytes, stdout={} bytes, status={}",
        input.len(),
        elf.stdout.len(),
        elf.status
    );
}

#[test]
fn text_and_input_boundaries() {
    let source = r#"let text := read_stdin(8)
print(len(text))
print(text == "")
print(text != "é")
print(text)"#;
    for text in ["", "é", "e\u{301}", "ab\0cd", "a\r\nb", "🦀🦀", "abcdefgh"] {
        let expected =
            format!("{}\n{}\n{}\n{text}\n", text.chars().count(), text.is_empty(), text != "é");
        check(source, text.as_bytes(), expected.as_bytes(), None);
    }
    check(
        r#"let a := read_stdin(8)
print(a == "a")
print(a != "abc")"#,
        b"a\0c",
        b"false\ntrue\n",
        None,
    );
    let bad = "print(7)\nprint(read_stdin(4))\nprint(8)";
    for input in [
        &b"\x80"[..],
        b"\xc0\x80",
        b"\xe0\x80\x80",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xf0\x90",
        b"\xe2A",
    ] {
        check(bad, input, b"7\n", Some("not valid UTF-8"));
    }
    check(bad, b"12345", b"7\n", Some("exceeds byte limit"));
    check("print(read_stdin(1))\nprint(read_stdin(1))", b"x", b"x\n\n", None);
    check("print(len(read_stdin(65536)))", &[b'x'; 65536], b"65536\n", None);
    check("print(len(read_stdin(65536)))", &[b'x'; 65537], b"", Some("exceeds byte limit"));
}

#[test]
fn checked_words_order_and_traps() {
    let bounds = "let n := len(read_stdin(4))\nprint(9223372036854775806 + n)\nprint(-9223372036854775807 - n)";
    check(bounds, b"x", b"9223372036854775807\n-9223372036854775808\n", None);
    for expr in [
        "9223372036854775807 + n",
        "(-9223372036854775807 - 1) - n",
        "4611686018427387904 * (n + 1)",
        "-(-9223372036854775807 - n)",
    ] {
        let source =
            format!("print(7)\nlet n := len(read_stdin(4))\nlet unused := {expr}\nprint(8)");
        check(&source, b"x", b"7\n", Some("Integer overflow"));
    }
    check(
        "print(1)\nprint(9223372036854775807 + 1)\nprint(read_stdin(4))",
        b"late",
        b"1\n",
        Some("Integer overflow"),
    );
    let order = r#"func echo(n) {print(n) return n}
func sub(a,b) {return a - b}
print(sub(echo(9), echo(2)) * echo(3))"#;
    check(order, b"", b"9\n2\n3\n21\n", None);
    check(
        "print(!(1 < 2))\nprint(false == false)\nprint(true != false)",
        b"",
        b"false\ntrue\ntrue\n",
        None,
    );
}

#[test]
fn scopes_joins_and_calls() {
    let early = r#"func find(n) {
    while n > 0 { if n > 1 { return true } break }
    return false
}
print(find(len(read_stdin(4))))"#;
    check(early, b"ab", b"true\n", None);
    check(early, b"a", b"false\n", None);
    check(
        "let b := read_stdin(4) == \"yes\"\nif !b {print(1)} else {print(0)}",
        b"yes",
        b"0\n",
        None,
    );
    check(
        r#"func id(x) { return x }
func pick(n) {
    if n == 0 {return "empty"}
    if n < 4 {return "short"} else {return "long"}
}
let x := len(read_stdin(8))
if x > 0 {let x := 42 print(x)}
print(x)
print(id(true))
print(id(x))
print(id(pick(x)))"#,
        b"ab",
        b"42\n2\ntrue\n2\nshort\n",
        None,
    );
    check(
        r#"let line := read_stdin(8)
mut x := line
let saved := x
if x == "a" {x = "b"} else {x = ""}
print(saved)
print(x)"#,
        b"a",
        b"a\nb\n",
        None,
    );
    check(
        r#"const limit := 3
mut i := 0
while i < limit {
    i += 1
    mut j := 0
    while true {
        j += 1
        if j == 2 {continue}
        if j > 3 {break}
        print(i * 10 + j)
    }
}"#,
        b"",
        b"11\n13\n21\n23\n31\n33\n",
        None,
    );
}

#[test]
fn existing_examples_and_corpus() {
    for (source, expected) in [
        (include_str!("../examples/00-hello.kujo"), "Kujo Kujo!\n"),
        (include_str!("../examples/hello.kujo"), "Kujo Kujo!\n"),
        (include_str!("../examples/vm_print_onearg.kujo"), "42\n"),
        (include_str!("../examples/debug_parse.kujo"), "hello\n"),
        (include_str!("../examples/vm_userprint_test.kujo"), ""),
    ] {
        check(source, b"", expected.as_bytes(), None);
    }
    let filter = include_str!("fixtures/native/input.kujo");
    check(filter, "café".as_bytes(), b"26\n", None);
    check(filter, b"skip", b"skipped\n", None);
    check(
        include_str!("fixtures/native/pressure.kujo"),
        b"",
        b"91\n171\n12\ntrue\ntrue\ntrue\n-9223372036854775808\n9223372036854775807\nx\n",
        None,
    );
    check(
        include_str!("fixtures/native/limits.kujo"),
        b"x",
        b"3\n-125\n130\n131\n2147483651\n-2147483646\n4294967299\nfalse\nx\n",
        None,
    );
}

#[test]
fn seeded_programs() {
    // Small, bounded programs. Failure messages include the complete source
    // and stdin so a minimized reproducer can be checked in with the fix.
    let mut seed = 0x4b554a4fu32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    for _ in 0..48 {
        let input = "a".repeat((next() % 9) as usize);
        let mut value = input.len() as i64;
        let mut source = String::from("mut n := len(read_stdin(8))\n");
        for _ in 0..6 {
            let k = i64::from(next() % 33) - 16;
            let (op, result) = match next() % 4 {
                0 => ("+", value + k),
                1 => ("-", value - k),
                2 => ("*", value * k),
                _ => {
                    source.push_str(&format!("if n <= ({k}) {{n += 1}} else {{n -= 1}}\n"));
                    value += if value <= k { 1 } else { -1 };
                    continue;
                }
            };
            source.push_str(&format!("n = n {op} ({k})\n"));
            value = result;
        }
        source.push_str("print(n)\nprint(n >= 0)");
        check(&source, input.as_bytes(), format!("{value}\n{}\n", value >= 0).as_bytes(), None);
    }
}
