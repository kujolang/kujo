use serde_json::{json, Value};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const BIN: &str = env!("CARGO_BIN_EXE_kujo");
const MODES: [&str; 2] = ["--vm", "--interpreter"];
fn run(mode: &str, script: &str, args: &[&str]) -> Output {
    Command::new(BIN).args(["run", mode, script, "--"]).args(args).output().unwrap()
}
fn pass(out: Output) -> String {
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}
fn fail(out: Output, needle: &str) {
    assert!(
        !out.status.success() && String::from_utf8_lossy(&out.stderr).contains(needle),
        "{out:?}"
    );
}
fn file(path: &Path) -> &str {
    path.to_str().unwrap()
}

#[test]
fn typed_boundary() {
    let mut previous = None;
    for mode in MODES {
        let text = pass(run(mode, "tests/fixtures/phase_c/validate.kujo", &[]));
        assert!(!text.contains("sensitive"));
        if let Some(vm) = previous {
            assert_eq!(text, vm);
        }
        let rows: Vec<Value> = text.lines().map(|s| serde_json::from_str(s).unwrap()).collect();
        assert_eq!(rows.len(), 13);
        for item in &rows[..3] {
            assert_eq!(*item, json!(["USD", 125, true]));
        }
        assert_eq!(rows[3]["ok"], true);
        assert!(rows[4..].iter().all(|r| r["ok"] == false));
        assert_eq!(rows[4]["errors"].as_array().unwrap().len(), 2);
        assert_eq!(
            rows[4]["errors"][1],
            json!({"row":7,"expected":"integer","actual":"string","rule":"type","path":"/items/1"})
        );
        assert_eq!(rows[4]["truncated"], true);
        assert_eq!(rows[5]["errors"][0]["actual"], "null");
        assert_eq!(rows[6]["errors"][0]["path"], "/*");
        for (index, reason) in [(7, "recursive"), (8, "defaults"), (9, "depth")] {
            assert!(rows[index]["problem"].as_str().unwrap().contains(reason));
        }
        assert_eq!(rows[10]["errors"][0]["actual"], "float");
        assert_eq!(rows[11]["errors"][0]["actual"], "absent");
        assert_eq!(rows[12]["errors"].as_array().unwrap().len(), 3);
        previous = Some(text);
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("input");
        let dest = dir.path().join("output");
        let publish =
            || run(mode, "tests/fixtures/phase_c/publish.kujo", &[file(&src), file(&dest)]);
        fs::write(&src, r#"{"paid":"sensitive"}"#).unwrap();
        let output = publish();
        assert!(!String::from_utf8_lossy(&output.stderr).contains("sensitive"));
        fail(output, "absent");
        assert!(!dest.exists());
        fs::write(&src, r#"{"currency":"USD","minor":125,"paid":true}"#).unwrap();
        pass(publish());
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(dest).unwrap()).unwrap(),
            json!(["USD", 125, true])
        );
    }
}

#[test]
fn complete_records() {
    for mode in MODES {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("input");
        let script = dir.path().join("read.kujo");
        let read = |data: &str, format: &str, offset: usize, rows: usize, bytes: usize| {
            fs::write(&input, data).unwrap();
            fs::write(
                &script,
                format!(
                    r#"print(to_json(read_records(args()[0],"{format}",{offset},{rows},{bytes})))"#
                ),
            )
            .unwrap();
            run(mode, file(&script), &[file(&input)])
        };
        let parse = |out| serde_json::from_str::<Value>(&pass(out)).unwrap();
        let split = format!("{}\r\nnext\n", "x".repeat(4095));
        fail(read(&split, "csv", 0, 1, 4096), "byte 0");
        assert_eq!(parse(read(&split, "csv", 0, 1, 4097))["offset"], 4097);
        assert_eq!(parse(read(&split, "csv", 4097, 1, 128))["rows"], json!([["next"]]));
        let field = format!("{}é\nend", "x".repeat(4094));
        let quoted = format!("\"{field}\"\n");
        assert_eq!(parse(read(&quoted, "csv", 0, 1, 8192))["rows"], json!([[field]]));
        let resumed = "a,b\n\u{feff}c,d\n";
        let whole = parse(read(resumed, "csv", 0, 2, 100));
        let last = parse(read(resumed, "csv", 4, 1, 100));
        assert_eq!(last["rows"][0], whole["rows"][1]);
        assert_eq!(last["rows"][0][0], "\u{feff}c");
        let header = "\u{feff}a,b\r\n";
        let data = format!("{header}\"x\"\"y\r\nz\",é\r\n");
        for b in header.len()..data.len() {
            let chunk = parse(read(&data, "csv", 0, 8, b));
            assert_eq!(chunk, json!({"rows":[["a","b"]],"offset":header.len(),"eof":false}));
        }
        assert_eq!(
            parse(read(&data, "csv", header.len(), 1, 512))["rows"],
            json!([["x\"y\r\nz", "é"]])
        );
        fail(read("a,\"x", "csv", 0, 8, 128), "byte 0");
        fail(read("a,b\nx", "csv", 0, 8, 128), "record error");
        fail(read("abcd", "csv", 0, 1, 3), "byte 0");
        for format in ["csv", "jsonl"] {
            assert_eq!(parse(read("", format, 0, 1, 1)), json!({"rows":[],"offset":0,"eof":true}));
        }
        let lines = "\u{feff}\"é\"\r\n{bad}";
        assert_eq!(parse(read(lines, "jsonl", 0, 1, 100))["rows"], json!(["é"]));
        fail(read(lines, "jsonl", 9, 1, 100), "byte 9");
        assert_eq!(parse(read("1\n\"é\"", "jsonl", 0, 2, 4))["offset"], 2);
        assert_eq!(parse(read("a,b\n\"unfinished", "csv", 0, 1, 100))["offset"], 4);
        assert_eq!(parse(read("{\"v\":1,\"v\":2}", "jsonl", 0, 1, 100))["rows"], json!([{"v":2}]));
        fail(run("--untrusted", file(&script), &[file(&input)]), "allow-fs-read");
    }
}

#[test]
fn report_and_cleanup() {
    for mode in MODES {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("out");
        let src = dir.path().join("orders");
        let report = |format, path, limit| {
            run(mode, "examples/stream_orders.kujo", &[format, path, file(&dest), "1", limit])
        };
        for (fmt, path) in [
            ("csv", "examples/orders-report/orders.csv"),
            ("jsonl", "tests/fixtures/phase_c/orders.jsonl"),
        ] {
            assert_eq!(
                pass(report(fmt, path, "2")).trim(),
                include_str!("../examples/orders-report/expected.json").trim()
            );
            fail(report(fmt, path, "2"), "exist");
            assert_eq!(
                serde_json::from_slice::<Value>(&fs::read(&dest).unwrap()).unwrap(),
                json!({"EUR":200,"USD":500})
            );
            fs::remove_file(&dest).unwrap();
            fail(report(fmt, path, "1"), "budget");
            assert!(!dest.exists());
        }
        for (row, message) in [
            ("USD,1,false\nUSD,2,yes\n".to_owned(), "row 3"),
            ("USD,999999999999999999,true\n".repeat(10), "overflow"),
            ("USD,3\n".into(), "row 2"),
        ] {
            fs::write(&src, format!("currency,minor,paid\n{row}")).unwrap();
            fail(report("csv", file(&src), "2"), message);
            assert!(!dest.exists());
        }
        fs::write(&src, r#"json_file_write(args()[0],{"abc":1},1)"#).unwrap();
        assert!(!run(mode, file(&src), &[file(&dest)]).status.success());
        assert!(!dest.exists());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}

#[test]
fn pipeline_waves() {
    for mode in MODES {
        let dir = tempfile::tempdir().unwrap();
        let stop = dir.path().join("stop");
        let jobs = || pass(run(mode, "tests/fixtures/phase_c/jobs.kujo", &[BIN, file(&stop)]));
        assert_eq!(jobs().lines().collect::<Vec<_>>(), ["3", "true", "true", "true"]);
        let active = pass(run(mode, "tests/fixtures/phase_c/cancel.kujo", &[BIN, file(&stop)]));
        assert_eq!(active.lines().collect::<Vec<_>>(), ["true", "true"]);
        assert!(stop.exists());
        fs::write(&stop, "stop").unwrap();
        assert_eq!(jobs().trim(), "0");
    }
}

#[test]
fn stage_limits_and_permissions() {
    for mode in MODES {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("pipe.kujo");
        let call = |opts: &str, flags: &[&str]| {
            fs::write(
                &script,
                format!(
                    r#"let p := pipe_bytes([[args()[0],"--version"]],{opts})
print(p["success"])
print(p["stdout_truncated"])
print(byte_length(p["stdout"]))"#
                ),
            )
            .unwrap();
            Command::new(BIN)
                .args(["run", mode, "--untrusted"])
                .args(flags)
                .args([file(&script), "--", BIN])
                .output()
                .unwrap()
        };
        fail(call("{}", &[]), "allow-process-exec");
        let exec = ["--allow-process-exec"];
        fail(call(r#"{"cancel_file":"stop"}"#, &exec), "allow-fs-read");
        fail(call(r#"{"stream_stdout_path":"out"}"#, &exec), "allow-fs-write");
        assert_eq!(
            pass(call(r#"{"max_output_bytes":2,"inherit_env":false}"#, &exec))
                .lines()
                .collect::<Vec<_>>(),
            ["true", "true", "2"]
        );
    }
}

#[test]
fn record_grants_and_redacted_pipeline_outputs_in_restricted_mode() {
    for mode in MODES {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let main = root.join("main.kujo");
        let call = |source: &str, grants: &[&str]| {
            fs::write(&main, source).unwrap();
            Command::new(BIN)
                .current_dir(root)
                .args(["run", mode, "--untrusted", "--isolated-imports"])
                .args(grants)
                .args(["main.kujo", "--", BIN])
                .output()
                .unwrap()
        };
        fs::write(root.join("orders"), "USD,125,true\n").unwrap();
        let read = r#"print(to_json(read_records("orders","csv",0,1,13)))"#;
        fail(call(read, &[]), "allow-fs-read");
        let rows: Value = serde_json::from_str(&pass(call(read, &["--allow-fs-read"]))).unwrap();
        assert_eq!(rows, json!({"rows":[["USD","125","true"]],"offset":13,"eof":true}));
        fs::write(root.join("echo.kujo"), "print(\"out-sentinel\")\neprint(\"err-sentinel\")")
            .unwrap();
        let pipeline = r#"
let p := pipe_bytes([[args()[0],"run","--untrusted","echo.kujo"]],
    {"stream_stdout_path":"result","inherit_env":false,"redact_values":["sentinel"]})
print(utf8_decode(p["stdout"]))
print(utf8_decode(p["stages"][0]["stderr"]))
"#;
        fail(call(pipeline, &["--allow-process-exec"]), "allow-fs-write");
        assert!(!root.join("result").exists());
        let output = call(pipeline, &["--allow-process-exec", "--allow-fs-write"]);
        assert!(output.stderr.is_empty(), "{output:?}");
        let text = pass(output);
        assert_eq!(
            text.lines().filter(|s| !s.is_empty()).collect::<Vec<_>>(),
            ["out-[REDACTED]", "err-[REDACTED]"]
        );
        assert_eq!(fs::read_to_string(root.join("result")).unwrap().trim_end(), "out-[REDACTED]");
    }
}
