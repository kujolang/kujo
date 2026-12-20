//! Private process. Check held state without reading unrelated mappings.
#[allow(dead_code)]
#[path = "../phase7/residency.rs"]
mod residency;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let seconds: u64 = args[2].parse().unwrap();
    assert!((1..=3600).contains(&seconds));
    let mut child = Command::new(&args[1])
        .args([
            "run",
            "--scheduler-no-timeout",
            "--auto-jit",
            "benchmarks/cross-language/native-runtime/phase12/soak.kujo",
            &args[2],
        ])
        .env_remove("DISABLE_JIT")
        .env_remove("KUJO_JIT_DIAGNOSTICS")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut last = (0, 0);
    let mut rows = vec![];
    let mut finished = false;
    let mut next = 1;
    for line in BufReader::new(child.stdout.take().unwrap()).lines() {
        assert!(!finished);
        let line = line.unwrap();
        let values = line.strip_prefix("done ");
        let fields = values
            .unwrap_or(&line)
            .split_whitespace()
            .map(|s| s.parse::<u64>().unwrap())
            .collect::<Vec<_>>();
        let [calls, ns, errors]: [u64; 3] = fields.try_into().unwrap();
        assert_eq!(errors, calls.div_ceil(100));
        if values.is_some() {
            assert!(ns >= seconds * 1_000_000_000 && calls >= last.0 && ns >= last.1);
            assert!(next > 100000 || calls < next);
            last = (calls, ns);
            finished = true;
            continue;
        }
        assert!(calls > last.0 && ns > last.1);
        if next <= 100000 && calls == next {
            next *= 10;
        }
        last = (calls, ns);
        let counters = residency::counters(&child);
        assert!(counters.get("rss_bytes").is_some_and(|n| *n > 0));
        rows.push(format!(
            r#"{{"iterations":{calls},"ns":{ns},"caught":{errors},"counters":{counters:?}}}"#
        ));
        writeln!(input, "continue").unwrap();
    }
    drop(input);
    assert!(child.wait().unwrap().success() && finished);
    println!(
        r#"{{"os":"{}","arch":"{}","iterations":{},"active_ns":{},"samples":[{}]}}"#,
        std::env::consts::OS,
        std::env::consts::ARCH,
        last.0,
        last.1,
        rows.join(",")
    );
}
