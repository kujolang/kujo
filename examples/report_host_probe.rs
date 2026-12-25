//! Private measurement executable. No exported host ABI or persistent sessions.
use kujo::{
    interpreter::{Interpreter, RuntimeCapabilityPolicy, Value},
    lexer::tokenize,
    parser::Parser,
};
use serde_json::{json, Value as Json};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Instant,
};

const CASES: &str = include_str!("../tests/fixtures/report_host/cases.json");
const ADAPTER: &str =
    "from paid_orders import paid_totals\nlet reply := to_json(paid_totals(wire))";

fn eval(host: &mut Interpreter, source: &str) -> Result<(), String> {
    let parsed = Parser::new(tokenize(source).map_err(|_| "lexer")?).parse_with_diagnostics();
    if !parsed.diagnostics.is_empty() {
        return Err("parser".into());
    }
    for stmt in parsed.stmts {
        host.eval_stmt_repl(&stmt).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// No untrusted text enters the parser. Each call owns a fresh interpreter,
// module cache and print sink. Cancellation is cooperative between stages.
fn fresh(
    input: &str,
    mut cancelled: impl FnMut() -> bool,
    deliver: impl FnOnce(&str) -> Result<(), String>,
) -> Result<(), String> {
    if cancelled() {
        return Err("cancelled".into());
    }
    let output = Arc::new(Mutex::new(Vec::new()));
    let mut host = Interpreter::with_capability_policy(RuntimeCapabilityPolicy::default());
    host.module_loader.add_search_path("modules");
    host.set_output(output.clone());
    host.env.define("wire".into(), Value::str(input.to_owned()));
    eval(&mut host, ADAPTER)?;
    let Some(Value::Str(reply)) = host.env.get("reply") else {
        return Err("missing result".into());
    };
    drop(host);
    if !output.lock().unwrap().is_empty() {
        return Err("application printed".into());
    }
    if cancelled() {
        return Err("cancelled".into());
    }
    deliver(&reply)
}

fn library(input: &str) -> Json {
    let mut answer = Json::Null;
    fresh(
        input,
        || false,
        |text| {
            answer = serde_json::from_str(text).map_err(|_| "invalid reply")?;
            Ok(())
        },
    )
    .unwrap();
    answer
}

// Only run known fixtures against the trusted benchmark binary. Production
// process bounds are tested independently by the four consumer programs.
fn process(binary: &Path, input: Option<&str>) -> Json {
    let mut command = Command::new(binary);
    command
        .env_clear()
        .env("KUJO_MODULE_PATH", std::fs::canonicalize("modules").unwrap())
        .args(["run", "--vm", "--isolated-imports"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if input.is_some() {
        command.args(["--untrusted", "examples/report-host/invoke.kujo"]).stdin(Stdio::piped());
    } else {
        command.args([
            "--allow-fs-read",
            "examples/orders-report/report.kujo",
            "--",
            "examples/orders-report/orders.csv",
            "--json",
        ]);
    }
    let mut child = command.spawn().unwrap();
    if let Some(raw) = input {
        child.stdin.take().unwrap().write_all(raw.as_bytes()).unwrap();
    }
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success(), "{result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

fn measure(name: &str, count: usize, expected: &Json, mut operation: impl FnMut() -> Json) {
    let mut samples = Vec::new();
    for _ in 0..21 {
        let start = Instant::now();
        let value = operation();
        let us = start.elapsed().as_micros();
        assert_eq!(&value, expected);
        samples.push(us);
    }
    let mut ranked = samples.clone();
    ranked.sort_unstable();
    println!(
        "{}",
        json!({"mode":name,"raw_us":samples,"first_us":samples[0],"median_us":ranked[10],
        "p95_us":ranked[19],"reports_per_second":count as f64 * 21000000.0/samples.iter().sum::<u128>() as f64})
    );
}

#[cfg(unix)]
fn peak() -> i64 {
    use nix::sys::resource::{getrusage, UsageWho};
    let usage = getrusage(UsageWho::RUSAGE_SELF).unwrap();
    usage.as_ref().ru_maxrss as i64 * if cfg!(target_os = "macos") { 1 } else { 1024 }
}
#[cfg(not(unix))]
fn peak() -> i64 {
    -1
}

fn lifecycle(cases: &[Json]) {
    let input = cases[0]["input"].as_str().unwrap();
    for case in cases {
        assert_eq!(library(case["input"].as_str().unwrap()), case["output"], "{}", case["name"]);
    }
    let cancel = AtomicBool::new(true);
    assert_eq!(
        fresh(input, || cancel.load(Ordering::Acquire), |_| panic!("delivered after cancellation"))
            .unwrap_err(),
        "cancelled"
    );
    cancel.store(false, Ordering::Release);
    // Simulate cancellation between evaluation and delivery without sleeps.
    let late = fresh(
        input,
        || cancel.swap(true, Ordering::AcqRel),
        |_| panic!("delivered a cancelled result"),
    );
    assert_eq!(late.unwrap_err(), "cancelled");
    cancel.store(false, Ordering::Release);
    assert_eq!(
        fresh(input, || cancel.load(Ordering::Acquire), |_| Err("sink failed".into())).unwrap_err(),
        "sink failed"
    );
    let mut denied = Interpreter::with_capability_policy(RuntimeCapabilityPolicy::default());
    let mut allowed = Interpreter::with_capability_policy(RuntimeCapabilityPolicy {
        filesystem_read: true,
        ..Default::default()
    });
    let a = Arc::new(Mutex::new(Vec::new()));
    let b = Arc::new(Mutex::new(Vec::new()));
    denied.set_output(a.clone());
    allowed.set_output(b.clone());
    eval(&mut denied, "print(1)").unwrap();
    eval(&mut allowed, "print(2)").unwrap();
    assert_eq!(std::str::from_utf8(&a.lock().unwrap()).unwrap().trim(), "1");
    assert_eq!(std::str::from_utf8(&b.lock().unwrap()).unwrap().trim(), "2");
    let read = r#"let data := read_file("examples/orders-report/expected.json")"#;
    eval(&mut allowed, read).unwrap();
    assert!(matches!(allowed.env.get("data"), Some(Value::Str(_))));
    assert!(eval(&mut denied, read).is_err());
    assert!(eval(&mut denied, "from absent_phase_e_module import missing").is_err());
    drop((denied, allowed));
    let threads = || std::fs::read_dir("/proc/self/task").ok().map(|entries| entries.count());
    let before = (peak(), threads());
    for _ in 0..200 {
        assert_eq!(library(input), cases[0]["output"]);
    }
    let after = (peak(), threads());
    println!(
        "{}",
        json!({"cycles":200,"before_peak_bytes":before.0,"after_peak_bytes":after.0,"threads":[before.1,after.1]})
    );
}

fn main() {
    let binary = std::env::args_os().nth(1).expect("path to kujo");
    let cases: Vec<Json> = serde_json::from_str(CASES).unwrap();
    let single = cases[0]["input"].as_str().unwrap();
    let expected = &cases[0]["output"];
    let mut request: Json = serde_json::from_str(single).unwrap();
    request["calls"] = json!(vec![request["calls"][0].clone(); 16]);
    let batch = request.to_string();
    let panel = json!({"v":1,"ok":true,"results":vec![expected["results"][0].clone();16]});
    let oracle: Json = serde_json::from_str(include_str!("orders-report/expected.json")).unwrap();
    assert_eq!(expected["results"][0]["totals"], oracle);
    println!("{}", json!({"single_bytes":single.len(),"batch_bytes":batch.len()}));
    let bin = Path::new(&binary);
    measure("spawn", 1, expected, || process(bin, Some(single)));
    measure("batch", 16, &panel, || process(bin, Some(&batch)));
    measure("s3_source", 1, &oracle, || process(bin, None));
    measure("fresh_library", 1, expected, || library(single));
    measure("fresh_library_batch", 16, &panel, || library(&batch));
    lifecycle(&cases);
}

#[test]
fn report_lifecycle_never_admits_or_detaches_language_tasks() {
    use kujo::benchmarks::profiler::runtime;
    runtime::start().unwrap();
    lifecycle(&serde_json::from_str::<Vec<Json>>(CASES).unwrap());
    let snapshot = runtime::snapshot("ok");
    for counter in ["tasks_admitted", "tasks_started", "detached_tasks_observed"] {
        assert_eq!(snapshot["counters"][counter], 0, "{counter}");
    }
}
