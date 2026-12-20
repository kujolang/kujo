// Standalone, dependency-free paired process control. See launch.md.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
const READY: &str = "benchmarks/cross-language/native-runtime/startup.kujo";
const PROBE: &str = "benchmarks/cross-language/native-runtime/phase5/probe.kujo";
const SEED: u64 = 0x7739c4;
const CASES: &[(&str, &[&str], &str)] = &[
    ("startup", &["run", READY], "ready"),
    ("check", &["check", "--quiet", PROBE], ""),
    ("version", &["--version"], "kujo "),
    ("help", &["--help"], "Kujo:"),
    ("vm", &["run", "--vm", READY], "ready"),
    ("auto", &["run", "--auto-jit", READY], "ready"),
    ("jit", &["run", "--jit", READY], "ready"),
    ("interpreter", &["run", "--interpreter", READY], "ready"),
    ("arithmetic", &["run", PROBE, "arithmetic", "64", "17", "1", "none"], "0 413483 "),
    ("import", &["run", "import.kujo"], "42"),
    (
        "json",
        &["run", "examples/helper_hlp_015_canonical_json.kujo"],
        "ok: HLP-015 deterministic canonical JSON",
    ),
];

fn digest(path: &Path) -> String {
    #[cfg(target_os = "linux")]
    let out = Command::new("sha256sum").arg(path).output();
    #[cfg(target_os = "macos")]
    let out = Command::new("shasum").args(["-a", "256"]).arg(path).output();
    #[cfg(windows)]
    let out = Command::new("powershell.exe")
        .env("LAUNCH_INPUT", path)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-FileHash -LiteralPath $env:LAUNCH_INPUT -Algorithm SHA256).Hash",
        ])
        .output();
    let out = out.expect("hash tool");
    assert!(out.status.success());
    let hash = String::from_utf8(out.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .to_ascii_lowercase();
    assert!(hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()));
    hash
}

fn launch(exe: &Path, idx: usize) -> u64 {
    let (name, args, expected) = CASES[idx];
    let mut cmd = Command::new(exe);
    if name == "import" {
        cmd.arg("run").arg(exe.with_file_name("import.kujo"));
    } else {
        cmd.args(args);
    }
    let start = Instant::now();
    let out = cmd.output().expect("launch");
    let ns = start.elapsed().as_nanos() as u64;
    assert!(
        out.status.success() && out.stderr.is_empty() && ns > 0,
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = std::str::from_utf8(&out.stdout).unwrap().trim();
    let valid = match name {
        "help" => text.starts_with(expected) && text.contains("Usage:"),
        "version" => text.starts_with(expected) && text.len() > expected.len(),
        "arithmetic" => text.strip_prefix(expected).is_some_and(|s| s.parse::<u64>().is_ok()),
        _ => text == expected,
    };
    assert!(valid, "unexpected output for {name}");
    ns
}

fn random(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 32) as usize
}
fn shuffle<T>(items: &mut [T], seed: &mut u64) {
    for i in (1..items.len()).rev() {
        items.swap(i, random(seed) % (i + 1));
    }
}
fn median(sorted: &[f64]) -> f64 {
    (sorted[(sorted.len() - 1) / 2] + sorted[sorted.len() / 2]) * 0.5
}
fn quantile(sorted: &[f64], p: usize) -> f64 {
    sorted[(sorted.len() * p).div_ceil(100) - 1]
}
fn stats(mut v: Vec<f64>) -> String {
    v.sort_unstable_by(f64::total_cmp);
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    let var = v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (v.len() - 1) as f64;
    let m = median(&v);
    let mut dev = v.iter().map(|x| (x - m).abs()).collect::<Vec<_>>();
    dev.sort_unstable_by(f64::total_cmp);
    format!(
        r#"{{"min":{},"max":{},"mean":{mean},"variance":{var},"median":{m},"mad":{},"p90":{},"p95":{},"p99":{}}}"#,
        v[0],
        v.last().unwrap(),
        median(&dev),
        quantile(&v, 90),
        quantile(&v, 95),
        quantile(&v, 99)
    )
}
type Pair = [u64; 4]; // path swap, first slot, control ns, candidate ns
fn report(rows: &[Pair]) -> String {
    let ns = |i: usize| rows.iter().map(|r| r[i] as f64).collect::<Vec<_>>();
    let ratios = rows.iter().map(|r| r[3] as f64 / r[2] as f64).collect::<Vec<_>>();
    let slower = ratios.iter().filter(|r| **r >= 1.03).count();
    let mut seed = SEED;
    let mut sample = vec![0.; rows.len()];
    let mut boot = Vec::with_capacity(4096);
    for _ in 0..4096 {
        for x in &mut sample {
            *x = ratios[random(&mut seed) % rows.len()];
        }
        sample.sort_unstable_by(f64::total_cmp);
        boot.push(median(&sample));
    }
    boot.sort_unstable_by(f64::total_cmp);
    format!(
        r#"{{"pairs":{rows:?},"control_ns":{},"candidate_ns":{},"paired_ratio":{},"slower_ge_3pct":{slower},"paired_median_ci95":[{},{}]}}"#,
        stats(ns(2)),
        stats(ns(3)),
        stats(ratios),
        boot[102],
        boot[3993]
    )
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn main() {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    assert_eq!(args.len(), 2, "launch CONTROL CANDIDATE");
    for k in ["DISABLE_JIT", "DISABLE_FUNCTION_JIT", "DEBUG_VM", "DEBUG_JIT", "DEBUG_JIT_IR"] {
        assert!(env::var_os(k).is_none(), "unset {k}");
    }
    let start = Instant::now();
    let cwd = env::current_dir().unwrap();
    let bins = args.iter().map(|s| cwd.join(s)).collect::<Vec<_>>();
    let hashes = bins.iter().map(|p| digest(p)).collect::<Vec<_>>();
    let dir = env::current_exe().unwrap().with_file_name(format!("launch-{}", std::process::id()));
    fs::create_dir(&dir).expect("fresh staging directory");
    let scratch = Scratch(dir);
    let dir = &scratch.0;
    fs::write(dir.join("helper.kujo"), "export func answer() { return 42 }\n").unwrap();
    fs::write(dir.join("import.kujo"), "from helper import answer\nprint(answer())\n").unwrap();
    let paths = ["left", "right"].map(|s| dir.join(format!("{s}{}", env::consts::EXE_SUFFIX)));
    let mut seed = SEED;
    let mut reports = Vec::new();
    for (name, ids) in
        [("production", [0, 1]), ("identical_control", [0, 0]), ("identical_candidate", [1, 1])]
    {
        let cases = if name == "production" { CASES.len() } else { 2 };
        let mut data = vec![vec![]; cases];
        let mut initial = Vec::new();
        for swap in 0..2 {
            for slot in 0..2 {
                let p = &paths[slot ^ swap];
                fs::copy(&bins[ids[slot]], p).expect("stage executable");
                assert_eq!(digest(p), hashes[ids[slot]]);
            }
            // Record one unpaired first observation per fresh copy, then warm every command.
            for slot in [swap, 1 - swap] {
                initial.push([swap as u64, slot as u64, launch(&paths[slot ^ swap], 0)]);
            }
            let mut order = Vec::new();
            for idx in 0..cases {
                for first in 0..2 {
                    launch(&paths[first], idx);
                    for _ in 0..if idx < 2 { 25 } else { 3 } {
                        order.push((idx, first));
                    }
                }
            }
            shuffle(&mut order, &mut seed);
            for (idx, first) in order {
                assert!(start.elapsed() < Duration::from_secs(280), "campaign exceeded limit");
                let mut row = [swap as u64, first as u64, 0, 0];
                for slot in [first, 1 - first] {
                    row[slot + 2] = launch(&paths[slot ^ swap], idx);
                }
                data[idx].push(row);
            }
            for slot in 0..2 {
                let p = &paths[slot ^ swap];
                assert_eq!(digest(p), hashes[ids[slot]]);
                fs::remove_file(p).unwrap();
            }
        }
        let results = data
            .iter()
            .enumerate()
            .map(|(i, rows)| format!(r#""{}":{}"#, CASES[i].0, report(rows)))
            .collect::<Vec<_>>()
            .join(",");
        reports.push(format!(r#""{name}":{{"initial":{initial:?},{results}}}"#));
    }
    for (bin, hash) in bins.iter().zip(&hashes) {
        assert_eq!(&digest(bin), hash);
    }
    println!(
        r#"{{"schema":1,"os":"{}","arch":"{}","sha256":{hashes:?},"seed":{SEED},"comparisons":{{{}}}}}"#,
        env::consts::OS,
        env::consts::ARCH,
        reports.join(",")
    );
}

#[test]
fn order_statistics() {
    let v: Vec<f64> = (1..=100).map(f64::from).collect();
    assert_eq!(median(&v), 50.5);
    assert_eq!(quantile(&v, 95), 95.);
    assert_eq!(median(&v[..3]), 2.);
    assert_eq!(quantile(&v[..12], 95), 12.);
}

#[test]
fn pairing_is_independent_of_absolute_launch_times() {
    let rows: Vec<_> = (1..=100).map(|x| [x % 2, (x / 2) % 2, x * 10, x * 11]).collect();
    let result = report(&rows);
    assert!(result.contains(r#""paired_median_ci95":[1.1,1.1]"#));
    assert!(result.contains(r#""slower_ge_3pct":100"#));
}
