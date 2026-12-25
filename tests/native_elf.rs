#![cfg(feature = "runtime-network")]

use std::{fs, path::Path, process::Command};

const PONG: &str = include_str!("../benchmarks/http-pong/pong.kujo");

fn compile(dir: &Path, source: &str, output: &str, code: i32) {
    fs::write(dir.join("input.kujo"), source).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(dir)
        .env("PATH", dir)
        .args(["native", "input.kujo", "-o", output])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(code), "{result:?}");
}

#[test]
fn rejects_unsupported_programs_before_codegen() {
    let dir = tempfile::tempdir().unwrap();
    for source in [
        PONG.replace("127.0.0.1", "0.0.0.0"),
        PONG.replace("8080", "65536"),
        PONG.replace("200", "999"),
        PONG.replace("route(", "missing("),
        PONG.replace("\"pong\"", "request"),
        PONG.replace("server.listen", "other.listen"),
        PONG.replace("pong)", "unknown)"),
        "let x := 1\nx = 2".into(),
        "func recurse(n) { return recurse(n) }\nprint(recurse(1))".into(),
        "print(1 + true)".into(),
        "print(open_listener(1))".into(),
        "syscall(60, 0)".into(),
        "native_input(1, 1)".into(),
        "native_open(1)".into(),
        r#"native_filter("cat","","",native_bytes(16))"#.into(),
        r#"native_spawn("example")"#.into(),
        r#"native_wait(1)"#.into(),
        r#"native_lstat("file",native_bytes(144))"#.into(),
        r#"native_dir(".")"#.into(),
        r#"native_stat(".",native_bytes(144))"#.into(),
        r#"native_link(".")"#.into(),
        r#"native_follow_dir(".")"#.into(),
        r#"native_access(".",4)"#.into(),
        "native_alive(1)".into(),
        "native_notifications()".into(),
        "native_redirect(\"out\")".into(),
        "native_open_path(\"input\")".into(),
        "native_kind(\"input\")".into(),
        "native_set(1, 0, 0)".into(),
        "print(initial_stack())".into(),
        "print(load64(1))".into(),
        "print(mask16(1, 2))".into(),
        "print(tally128(0, 128, 0))".into(),
        "print(mask64(1, 2))".into(),
        "clear_bytes(1, 2)".into(),
        "copy_bytes(1, 2, 3)".into(),
        "print(skip32(1, 2, 3))".into(),
        "native_read(0)".into(),
        "native_write(1, 1)".into(),
        "print(load8(1))".into(),
        "func foo(x) { return pointer(x) }\nprint(foo(\"abc\"))".into(),
    ] {
        compile(dir.path(), &source, "out", 4);
        assert!(!dir.path().join("out").exists());
    }
    compile(dir.path(), "func (", "out", 3);
}

#[test]
fn deterministic_freestanding_elf() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    compile(dir, PONG, "one", 0);
    compile(dir, PONG, "two", 0);
    compile(dir, "print(\"other\")", "one", 5);
    let bytes = fs::read(dir.join("one")).unwrap();
    assert_eq!(bytes, fs::read(dir.join("two")).unwrap());
    assert!(bytes.len() < 1024);
    assert_eq!(&bytes[..7], b"\x7fELF\x02\x01\x01");
    assert_eq!(&bytes[16..20], &[2, 0, 62, 0]); // ET_EXEC, EM_X86_64
    assert_eq!(&bytes[56..58], &[1, 0]); // one program header
    assert_eq!(&bytes[64..72], &[1, 0, 0, 0, 5, 0, 0, 0]); // PT_LOAD, R-X
    assert_eq!(&bytes[96..104], &(bytes.len() as u64).to_le_bytes());
    compile(dir, include_str!("fixtures/native/routes.kujo"), "routes", 0);
    compile(dir, include_str!("fixtures/native/input.kujo"), "input", 0);
    compile(dir, include_str!("fixtures/native/pressure.kujo"), "pressure", 0);
    compile(dir, "print(9223372036854775807 + 1)", "overflow", 0);
    let input = fs::read(dir.join("input")).unwrap();
    assert!(!input.windows(5).any(|w| w == b"HTTP/"));
    compile(dir, "print(\"hello\")", "hello", 0);
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        use std::{io::Write, process::Stdio};
        assert_eq!(Command::new(dir.join("overflow")).status().unwrap().code(), Some(4));
        let pressure = Command::new(dir.join("pressure")).stdin(Stdio::null()).output().unwrap();
        assert!(pressure.status.success());
        assert_eq!(
            pressure.stdout,
            b"91\n171\n12\ntrue\ntrue\ntrue\n-9223372036854775808\n9223372036854775807\nx\n"
        );
        assert_eq!(Command::new(dir.join("hello")).output().unwrap().stdout, b"hello\n");
        for (data, expected) in [("café", "26\n"), ("skip", "skipped\n"), ("abc", "10\n")] {
            let mut child = Command::new(dir.join("input"))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            child.stdin.take().unwrap().write_all(data.as_bytes()).unwrap();
            let output = child.wait_with_output().unwrap();
            assert!(output.status.success());
            assert_eq!(output.stdout, expected.as_bytes());
        }
    }
}

#[test]
fn stream_programs_use_the_same_freestanding_backend() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    for tool in ["cat", "grep", "wc"] {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("benchmarks/tiny-builds/{tool}.kujo"));
        let out = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(dir)
            .env("PATH", dir)
            .args(["native", "--allow-fs-read"])
            .arg(source)
            .args(["-o", tool])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let bytes = fs::read(dir.join(tool)).unwrap();
        assert_eq!(&bytes[56..58], &[1, 0]);
        assert_eq!(&bytes[64..72], &[1, 0, 0, 0, 5, 0, 0, 0]);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        let mut data = vec![b' '; 131071];
        data.extend_from_slice(b"hit\0\nlast");
        fs::write(dir.join("sample"), &data).unwrap();
        let run = |tool: &str, args: &[&str]| {
            let result = Command::new(dir.join(tool))
                .current_dir(dir)
                .args(args)
                .arg("sample")
                .output()
                .unwrap();
            assert!(result.status.success());
            result.stdout
        };
        assert_eq!(run("cat", &[]), data);
        assert_eq!(run("grep", &["hit"]), data[..131076]);
        if std::is_x86_feature_detected!("popcnt") {
            assert_eq!(run("wc", &[]), b"     1      2 131080 sample\n");
        }
    }
}

#[test]
fn native_compat_candidates_compile_without_host_tools() {
    let dir = tempfile::tempdir().unwrap();
    for tool in ["cat", "wc", "grep"] {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("benchmarks/tiny-builds/compat/{tool}.kujo"));
        let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(dir.path())
            .env("PATH", dir.path())
            .args(["native", "--allow-fs-read"])
            .arg(source)
            .args(["-o", tool])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}

#[test]
fn native_vector_boundaries() {
    let temp = tempfile::tempdir().unwrap();
    let source = r#"
        let s := "...............................................................xy......"
        print(native_search(s, 0, "xy"))
        print(native_search(s, 1, "y"))
        print(native_search(s, 64, "xy"))
        print(native_search(s, 0, "z"))
        print(native_tally(s, 46))
        print(native_tally(".................................................................................................................................................................................................................................................................", 46))
        print(native_mask32(s, 0, 46))
        print(native_gt32(s, 0, 45))
        print(native_search_until(s, 0, "xyz", 121))
        print(native_search_until(s, 0, "xy", 0))
        let bytes := native_alloc(384)
        native_set(bytes, 254, 120)
        native_set(bytes, 255, 121)
        let long := native_view(bytes, 384)
        print(native_search_until(long, 0, "xy", 33))
        print(native_search_until(long, 1, "no", 121))
        print(native_search_until(long, 0, "no", 33))
        print(native_find_byte(s, 0, 120))
        print(native_find_byte(s, 2, 121))
        print(native_find_byte(s, 64, 120))
        print(native_find_byte(long, 256, 120))
        print(native_find_byte(long, 0, 256))
    "#;
    compile(temp.path(), source, "scan", 0);
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("popcnt") {
        let output = Command::new(temp.path().join("scan")).output().unwrap();
        assert!(output.status.success());
        assert_eq!(
            output.stdout,
            b"63\n64\n-1\n-1\n69\n257\n4294967295\n4294967295\n64\n63\n254\n255\n-1\n63\n64\n-1\n-1\n-1\n"
        );
    }
}

#[test]
fn native_record_buffer_boundaries() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let program = r#"
        let input := native_open(1)
        let reader := native_reader(input)
        while true {
            let rows := native_next(reader, "\n")
            if native_size(rows) == 0 { break }
            native_write(rows, 2)
        }
    "#;
    fs::write(dir.join("records.kujo"), program).unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(dir)
        .env("PATH", dir)
        .args(["native", "--allow-fs-read", "records.kujo", "-o", "records"])
        .status()
        .unwrap();
    assert!(status.success());
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        let input =
            format!("{}\n{}\n{}\nlast", "x".repeat(131070), "y".repeat(131072), "z".repeat(262145));
        fs::write(dir.join("data"), &input).unwrap();
        let output =
            Command::new(dir.join("records")).current_dir(dir).arg("data").output().unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout, input.as_bytes());
    }
}

#[test]
fn packed_constants_are_checked_and_stored_as_bytes() {
    let dir = tempfile::tempdir().unwrap();
    for bad in ["native_hex(\"a\")", "native_hex(\"zz\")", "native_hex(1)", "native_shr(1, 64)"] {
        compile(dir.path(), bad, "bad", 4);
    }
    let source = r#"
let bytes := native_hex("00ff", "0180")
print(native_u32le(bytes, 0))
print(native_shr(native_u32le(bytes, 0), 24))
"#;
    compile(dir.path(), source, "packed", 0);
    let binary = fs::read(dir.path().join("packed")).unwrap();
    assert!(binary.windows(4).any(|w| w == [0, 255, 1, 128]));
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let output = Command::new(dir.path().join("packed")).output().unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout, format!("{}\n128\n", 0x8001ff00u32).as_bytes());
    }
}

#[test]
fn outlined_helpers_keep_parameters_and_caller_values_across_nested_calls() {
    let dir = tempfile::tempdir().unwrap();
    // Expand beyond the inline threshold, including a nested call with
    // eight registers, a string, a live caller and a stack-backed buffer.
    let mut src = String::from(
        r#"
func mix(a,b,c,d,e,f,g,h,s) {
    return a+b+c+d+e+f+g+h+native_byte(s, 1)
}
func sum(n, buf) {
    let v := mix(n,n,n,n,n,n,n,n,"Ax")
    native_set(buf, 0, n)
    return v + native_byte(native_view(buf, 1), 0)
}
let bytes := native_bytes(8)
mut result := 0
"#,
    );
    for i in 1..=200 {
        src.push_str(&format!("result = result + sum({i}, bytes)\n"));
    }
    src.push_str("print(result)\n");
    compile(dir.path(), &src, "nested", 0);
    assert!(fs::metadata(dir.path().join("nested")).unwrap().len() < 16000);
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let run = Command::new(dir.path().join("nested")).output().unwrap();
        assert!(run.status.success());
        assert_eq!(run.stdout, b"204900\n");
    }
}

#[test]
fn batch2_posix_switches_are_boolean_only() {
    let dir = tempfile::tempdir().unwrap();
    compile(dir.path(), "print(native_posix_mode())\nprint(native_old_options())", "modes", 0);
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let output = Command::new(dir.path().join("modes"))
            .env_clear()
            .env("POSIXLY_CORRECT", "1")
            .env("_POSIX2_VERSION", "199209")
            .output()
            .unwrap();
        assert_eq!(output.stdout, b"true\ntrue\n");
    }
}

#[test]
fn unaligned_word_and_byte_order() {
    let dir = tempfile::tempdir().unwrap();
    compile(
        dir.path(),
        r#"
let buf := native_bytes(5)
native_set32(buf,1,native_swap32(2164260863))
print(native_u32le(native_view(buf,5),1))
"#,
        "words",
        0,
    );
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let output = Command::new(dir.path().join("words")).output().unwrap();
        assert_eq!(output.stdout, b"4294967168\n");
    }
}

#[test]
fn vector_slots_check_indices_and_memory_before_access() {
    let dir = tempfile::tempdir().unwrap();
    compile(dir.path(), "native_vec_copy(8,0)", "invalid", 4);
    compile(
        dir.path(),
        r#"
let buf := native_bytes(18)
native_vec_load(7,"!abcdefghijklmnop",1)
native_vec_copy(0,7)
native_vec_store(0,buf,2)
print(native_span(native_view(buf,18),2,18))
"#,
        "move16",
        0,
    );
    compile(
        dir.path(),
        r#"
let buf := native_bytes(16)
native_vec_store(0,buf,1)
"#,
        "overflow16",
        0,
    );
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let output = Command::new(dir.path().join("move16")).output().unwrap();
        assert_eq!(output.stdout, b"abcdefghijklmnop\n");
        assert_eq!(Command::new(dir.path().join("overflow16")).status().unwrap().code(), Some(4));
    }
}
