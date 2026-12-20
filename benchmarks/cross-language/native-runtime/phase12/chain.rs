//! Validate generated entry and reuse separately from paired process measurements.
use std::process::Command;
const SOURCE: &str = "benchmarks/cross-language/native-runtime/phase12/chain.kujo";

fn expected(n: i64) -> i64 {
    (0..10)
        .map(|k| {
            let mut y = k - 5;
            for _ in 0..n + k {
                y += 3;
            }
            for i in 0..n + k {
                y = (y * 19 + i) % 9973;
            }
            for _ in 0..n + k {
                y -= 7;
            }
            y
        })
        .sum()
}
fn main() {
    let [bin, timer]: [String; 2] =
        std::env::args().skip(1).collect::<Vec<_>>().try_into().unwrap();
    let mut rows = Vec::new();
    for n in [40507, 52361] {
        let arg = n.to_string();
        let checksum = expected(n);
        let out = Command::new(&bin)
            .args(["run", SOURCE, &arg])
            .env_remove("DISABLE_JIT")
            .env("DEBUG_JIT", "1")
            .env("KUJO_JIT_DIAGNOSTICS", "record")
            .output()
            .unwrap();
        let trace = String::from_utf8(out.stderr).unwrap();
        assert!(out.status.success(), "{trace}");
        assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), checksum.to_string());
        let mut events = vec![];
        let mut sizes = vec![];
        for line in trace.lines() {
            if let Some(mark) = line.strip_prefix("KUJO_JIT_PHASE ") {
                let (phase, ns) = mark.split_once(' ').unwrap();
                events.push((phase, ns.parse::<u64>().unwrap()));
            }
            if let Some(code) = line.strip_prefix("JIT: emitted ") {
                sizes.push(code.split_whitespace().next().unwrap().parse::<usize>().unwrap());
            }
        }
        assert_eq!(sizes.len(), 2, "{trace}");
        assert!(sizes.iter().all(|b| *b > 0));
        let phases: Vec<_> = events.iter().map(|e| e.0).collect();
        let mut sequence = vec!["backend_start", "isa_ready", "symbols_ready", "module_ready"];
        for i in 0..20 {
            if i < 2 {
                sequence.extend([
                    "worker_start",
                    "context_ready",
                    "ir_ready",
                    "code_ready",
                    "finalized",
                ]);
            }
            sequence.extend(["guard_passed", "native_return"]);
        }
        sequence.extend(["retired", "module_freed"]);
        assert_eq!(phases, sequence, "{trace}");
        let affine = trace.matches("JIT: executed precompiled affine").count();
        assert_eq!(affine, 10);
        let mut pairs = vec![];
        for r in 0..12 {
            let mut row = [[0u64; 2]; 2];
            for j in [r % 2, 1 - r % 2] {
                let mut cmd = Command::new(&timer);
                cmd.args(["--time", &bin, "run"])
                    .env_remove("DEBUG_JIT")
                    .env_remove("KUJO_JIT_DIAGNOSTICS")
                    .env_remove("DISABLE_JIT");
                if j == 0 {
                    cmd.arg("--vm");
                }
                let out = cmd.args([SOURCE, &arg]).output().unwrap();
                assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
                let stdout = String::from_utf8(out.stdout).unwrap();
                let fields: Vec<_> = stdout.split_whitespace().collect();
                assert_eq!(fields.len(), 3);
                assert_eq!(fields[2].parse::<i64>().unwrap(), checksum);
                row[j] = [fields[0].parse().unwrap(), fields[1].parse().unwrap()];
                assert!(row[j].iter().all(|v| *v > 0));
            }
            pairs.push(row);
        }
        let marks = events
            .iter()
            .map(|(name, ns)| format!(r#"["{name}",{ns}]"#))
            .collect::<Vec<_>>()
            .join(",");
        rows.push(format!(r#"{{"n":{n},"checksum":{checksum},"affine":{affine},"code_bytes":{sizes:?},"events":[{marks}],"pairs":{pairs:?}}}"#));
    }
    println!("[{}]", rows.join(","));
}
