use serde_json::{json, Value};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn verify(input: &[u8], expected: &Value, exit: i32) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cwd = tempfile::tempdir().unwrap();
    std::fs::write(cwd.path().join("paid_orders.kujo"), "print(123)").unwrap();
    for engine in ["--vm", "--interpreter"] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(cwd.path())
            .env_clear()
            .env("KUJO_MODULE_PATH", root.join("modules"))
            .args(["run", engine, "--untrusted", "--isolated-imports"])
            .arg(root.join("examples/report-host/invoke.kujo"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        let result = child.wait_with_output().unwrap();
        assert_eq!(result.status.code(), Some(exit), "{engine} {result:?}");
        assert!(result.stderr.is_empty(), "{engine} {result:?}");
        assert!(result.stdout.len() <= 8192 && result.stdout.ends_with(b"\n"));
        assert_eq!(result.stdout.iter().filter(|&&b| b == b'\n').count(), 1);
        assert_eq!(&serde_json::from_slice::<Value>(&result.stdout).unwrap(), expected, "{engine}");
    }
}

#[test]
fn shared_vectors_match_both_engines_and_original_report() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/report_host/cases.json")).unwrap();
    let rows: Vec<Value> = include_str!("fixtures/phase_c/orders.jsonl")
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    let request: Value = serde_json::from_str(cases[0]["input"].as_str().unwrap()).unwrap();
    assert_eq!(request["calls"][0]["orders"], json!(rows));
    let oracle: Value =
        serde_json::from_str(include_str!("../examples/orders-report/expected.json")).unwrap();
    assert_eq!(cases[0]["output"]["results"][0]["totals"], oracle);
    for case in cases {
        verify(
            case["input"].as_str().unwrap().as_bytes(),
            &case["output"],
            case["exit"].as_i64().unwrap() as i32,
        );
    }
}

fn request(calls: Vec<Value>) -> Vec<u8> {
    serde_json::to_vec(&json!({"v":1,"export":"paid_totals","calls":calls})).unwrap()
}

fn reject(input: &[u8], code: &str, call: Option<usize>) {
    verify(input, &json!({"v":1,"ok":false,"error":{"code":code,"call":call,"row":null}}), 4);
}

#[test]
fn wire_limits_are_inclusive_and_fail_atomically() {
    let label = "é".repeat(48);
    let order = json!({"currency":"USD","minor":1,"paid":true});
    let call = json!({"label":label,"orders":vec![order.clone();32]});
    let mut raw = request(vec![call.clone(); 16]);
    raw.resize(65536, b' ');
    verify(
        &raw,
        &json!({"v":1,"ok":true,"results":vec![json!({"label":label,"totals":{"USD":32}});16]}),
        0,
    );
    raw.push(b' ');
    reject(&raw, "input", None);
    reject(&[255], "input", None);
    reject(&request(vec![call; 17]), "shape", None);
    for bad in [
        json!({"label":null,"orders":vec![order;33]}),
        json!({"label":"é".repeat(49),"orders":[]}),
        json!({"label":null,"orders":[],"extra":1}),
    ] {
        reject(&request(vec![bad]), "shape", Some(1));
    }
    let orders: Vec<_> = ('A'..='X')
        .map(|c| json!({"currency":format!("AA{c}"),"minor":9007199254740991_i64,"paid":true}))
        .collect();
    reject(&request(vec![json!({"label":null,"orders":orders}); 16]), "output", None);
}

#[test]
fn private_symbols_and_host_reads_are_unavailable() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("entry.kujo");
    std::fs::write(dir.path().join("private.txt"), "private-sentinel").unwrap();
    for (source, diagnostic) in [
        ("from paid_orders import failure\nprint(failure(\"fake\",null,null))", "failure"),
        ("from missing_report_module import missing", "missing_report_module"),
        ("print(read_file(\"private.txt\"))", "read"),
    ] {
        std::fs::write(&entry, source).unwrap();
        for engine in ["--vm", "--interpreter"] {
            let result = Command::new(env!("CARGO_BIN_EXE_kujo"))
                .current_dir(dir.path())
                .env_clear()
                .env("KUJO_MODULE_PATH", root.join("modules"))
                .args(["run", engine, "--untrusted", "--isolated-imports"])
                .arg(&entry)
                .output()
                .unwrap();
            assert_eq!(result.status.code(), Some(4), "{engine} {result:?}");
            assert!(result.stdout.is_empty(), "{result:?}");
            let error = String::from_utf8(result.stderr).unwrap();
            assert!(
                error.contains(diagnostic) && !error.contains("private-sentinel"),
                "{engine} {error}"
            );
        }
    }
}
