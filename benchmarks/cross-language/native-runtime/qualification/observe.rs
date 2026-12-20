// Dedicated subprocess probes. Only stdout's first readable byte is timed
// as first output. Waiting, validation and diagnostics are separate.
use std::{
    env,
    io::Read,
    process::{Command, Stdio},
    time::Instant,
};
const READY: &str = "benchmarks/cross-language/native-runtime/startup.kujo";
const PROBES: &str = "benchmarks/cross-language/native-runtime/qualification";
fn first(bin: &str) -> [u128; 2] {
    let mut c = Command::new(bin);
    c.args(["run", READY]).stdout(Stdio::piped());
    let t = Instant::now();
    let mut child = c.spawn().unwrap();
    let mut pipe = child.stdout.take().unwrap();
    let mut byte = [0];
    pipe.read_exact(&mut byte).unwrap();
    let first = t.elapsed().as_nanos();
    let mut text = byte.to_vec();
    pipe.read_to_end(&mut text).unwrap();
    assert!(child.wait().unwrap().success());
    let elapsed = t.elapsed().as_nanos();
    assert_eq!(String::from_utf8(text).unwrap().trim(), "ready");
    [first, elapsed]
}
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let [base, candidate, timer]: [String; 3] = args.try_into().unwrap();
    let bins = [base, candidate];
    let mut launches = Vec::new();
    for i in 0..100 {
        let mut pair = [[0; 2]; 2];
        for j in [i % 2, 1 - i % 2] {
            pair[j] = first(&bins[j]);
        }
        launches.push(pair);
    }
    let weighted = (2..80003).fold(17i64, |a, i| (a * 29 + i * 7) % 32749);
    let mut probes = vec![];
    for (name, expected) in [("generated", 42), ("weighted", weighted)] {
        let file = format!("{PROBES}/{name}.kujo");
        let out = Command::new(&bins[1])
            .args(["run", &file])
            .env("DEBUG_JIT", "1")
            .env("KUJO_JIT_DIAGNOSTICS", "record")
            .output()
            .unwrap();
        let trace = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{trace}");
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), expected.to_string());
        let entries = trace.matches("JIT: executed precompiled affine").count();
        let activations = trace.matches("JIT: automatic attempts=").count();
        let emitted = trace.matches("JIT: emitted ").count();
        let marks = |phase: &str| {
            trace
                .lines()
                .filter(|l| {
                    l.strip_prefix("KUJO_JIT_PHASE ").and_then(|v| v.split_whitespace().next())
                        == Some(phase)
                })
                .count()
        };
        let returned = marks("native_return");
        let finalized = marks("finalized");
        let declined = marks("native_decline");
        assert_eq!(declined, 0, "{trace}");
        if name == "weighted" {
            assert_eq!((returned, finalized, emitted), (0, 0, 0), "{trace}");

            assert_eq!((entries, activations), (1, 0), "{trace}");
        } else {
            assert_eq!(
                (activations, emitted, finalized, marks("guard_passed"), returned),
                (1, 1, 1, 1, 1),
                "{trace}"
            );
        }
        let mut samples = Vec::new();
        for i in 0..12 {
            let mut row = [[0u64; 2]; 4];
            for j in 0..4 {
                let k = (i + j) % 4;
                let mut cmd = Command::new(&timer);
                cmd.args(["--time", &bins[k / 2], "run"]);
                if k % 2 == 0 {
                    cmd.arg("--vm");
                }
                let out = cmd.arg(&file).output().unwrap();
                assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
                let values = String::from_utf8(out.stdout)
                    .unwrap()
                    .split_whitespace()
                    .map(|n| n.parse::<u64>().unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(values.len(), 3);
                assert!(values[0] > 0 && values[1] > 0);
                assert_eq!(values[2], expected as u64);
                row[k] = [values[0], values[1]];
            }
            samples.push(row);
        }
        probes.push(format!(r#""{name}":{{"checksum":{expected},"workers":{entries},"compiler":{activations},"emissions":{emitted},"finalized":{finalized},"returns":{returned},"declined":{declined},"samples":{samples:?}}}"#));
    }
    println!(r#"{{"schema":2,"launch_ns":{launches:?},"probes":{{{}}}}}"#, probes.join(","));
}
