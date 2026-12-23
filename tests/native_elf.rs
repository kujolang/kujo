#![cfg(feature = "runtime-network")]

use std::{fs, path::Path, process::Command};

const PONG: &str = include_str!("../benchmarks/http-pong/pong.kujo");

fn compile(dir: &Path, source: &str, output: &str, code: i32) {
    fs::write(dir.join("input.kujo"), source).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(dir)
        .args(["native", "input.kujo", "-o", output])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(code), "{result:?}");
}

#[test]
fn rejects_unsupported_programs_before_assembly() {
    let dir = tempfile::tempdir().unwrap();
    for source in [
        PONG.replace("127.0.0.1", "0.0.0.0"),
        PONG.replace("8080", "65536"),
        PONG.replace("200", "404"),
        PONG.replace("GET", "POST"),
        PONG.replace("\"pong\"", "request"),
        PONG.replace("server.listen", "other.listen"),
        PONG.replace("pong)", "unknown)"),
        format!("print(\"side effect\")\n{PONG}"),
    ] {
        compile(dir.path(), &source, "out", 4);
        assert!(!dir.path().join("out").exists());
    }
    compile(dir.path(), "func (", "out", 3);
}

#[test]
#[ignore = "requires llvm-mc and llvm-objcopy on PATH"]
fn deterministic_freestanding_elf() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    compile(dir, PONG, "one", 0);
    compile(dir, PONG, "two", 0);
    compile(dir, "print(\"other\")", "one", 5);
    let bytes = fs::read(dir.join("one")).unwrap();
    assert_eq!(bytes, fs::read(dir.join("two")).unwrap());
    assert!(bytes.len() < 512);
    assert_eq!(&bytes[..7], b"\x7fELF\x02\x01\x01");
    assert_eq!(&bytes[16..20], &[2, 0, 62, 0]); // ET_EXEC, EM_X86_64
    assert_eq!(&bytes[56..58], &[1, 0]); // one program header
    assert_eq!(&bytes[64..72], &[1, 0, 0, 0, 5, 0, 0, 0]); // PT_LOAD, R-X
    assert_eq!(&bytes[96..104], &(bytes.len() as u64).to_le_bytes());
    assert!(bytes.ends_with(b"GET / HTTP/1.0 200 OK\r\nContent-Length: 4\r\n\r\npong"));

    let other =
        PONG.replace("8080", "12345").replace("\"/\"", "\"/ok\"").replace("\"pong\"", "\"café\"");
    compile(dir, &other, "other", 0);
    let variant = fs::read(dir.join("other")).unwrap();
    assert!(variant.windows(6).any(|w| w == [0x30, 0x39, 127, 0, 0, 1]));
    assert!(
        variant.ends_with("GET /ok HTTP/1.0 200 OK\r\nContent-Length: 5\r\n\r\ncafé".as_bytes())
    );
    compile(dir, "print(\"hello\")", "hello", 0);
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    assert_eq!(Command::new(dir.join("hello")).output().unwrap().stdout, b"hello\n");
}
