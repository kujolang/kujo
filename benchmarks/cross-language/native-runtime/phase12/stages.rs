//! Compile with rustc --edition=2021 -O. Only run on the trusted,
//! no-input qualification fixture. Snapshot data never enters timing runs.
#[allow(dead_code)]
#[path = "../phase7/residency.rs"]
mod residency;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
const PHASES: &[&str] = &[
    "backend_start",
    "isa_ready",
    "symbols_ready",
    "module_ready",
    "worker_start",
    "context_ready",
    "ir_ready",
    "code_ready",
    "finalized",
    "guard_passed",
    "native_return",
    "retired",
    "module_freed",
];

fn run(bin: &str, snapshot: bool) -> String {
    let mut child = Command::new(bin)
        .args(["run", "benchmarks/cross-language/native-runtime/qualification/generated.kujo"])
        .env("KUJO_JIT_DIAGNOSTICS", if snapshot { "snapshot" } else { "record" })
        .env_remove("DEBUG_JIT")
        .env_remove("DEBUG_JIT_IR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut samples = Vec::new();
    for line in BufReader::new(child.stderr.take().unwrap()).lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        if it.next() != Some("KUJO_JIT_PHASE") {
            continue;
        }
        let name = it.next().unwrap();
        let ns: u64 = it.next().unwrap().parse().unwrap();
        assert_eq!(Some(&name), PHASES.get(samples.len()), "invalid native lifecycle");
        let mut fields = format!(r#""phase":"{name}","ns":{ns}"#);
        if snapshot {
            let stats = residency::counters(&child);
            assert!(stats.get("rss_bytes").is_some_and(|n| *n > 0));
            for (key, value) in stats {
                fields.push_str(&format!(r#","{key}":{value}"#));
            }
            input.write_all(b".").unwrap();
        }
        samples.push(format!("{{{fields}}}"));
    }
    drop(input);
    let mut text = String::new();
    child.stdout.take().unwrap().read_to_string(&mut text).unwrap();
    assert!(child.wait().unwrap().success());
    assert_eq!(text.trim(), "42");
    assert_eq!(samples.len(), PHASES.len(), "{samples:?}");
    format!("[{}]", samples.join(","))
}
fn main() {
    let bin = std::env::args().nth(1).unwrap();
    if let Some(other) = std::env::args().nth(2) {
        // Pair fresh processes, reversing order after every round. All
        // diagnostic phases are validated by run before writing any receipt.
        let mut pairs = Vec::new();
        for i in 0..100 {
            let mut row = [String::new(), String::new()];
            for slot in [i % 2, 1 - i % 2] {
                row[slot] = run([&bin, &other][slot], false);
            }
            pairs.push(format!("[{},{},{}]", i % 2, row[0], row[1]));
        }
        println!("[{}]", pairs.join(","));
        return;
    }
    let samples = (0..12).map(|_| run(&bin, false)).collect::<Vec<_>>();
    let snapshot = run(&bin, true);
    println!(
        r#"{{"schema":1,"checksum":42,"snapshot":{snapshot},"durations":[{}]}}"#,
        samples.join(",")
    );
}
