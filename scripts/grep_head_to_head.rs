//! Standalone Linux comparison. See docs/search/rawgrep-comparison.md.
use std::{
    env, fs,
    io::{BufRead, BufReader},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Stdio},
    time::Instant,
};

const LABELS: [&str; 7] = [
    "release",
    "main",
    "candidate",
    "candidate_cache",
    "candidate_watch",
    "rawgrep",
    "rawgrep_no_cache",
];

fn command(id: usize, args: &[String], pattern: &str, cache: &Path) -> Command {
    let mut cmd = Command::new(&args[[1, 2, 3, 3, 3, 4, 4][id]]);
    cmd.env_remove("RIPGREP_CONFIG_PATH")
        .env_remove("RIPGREP_THREADS")
        .env_remove("KUJO_GREP_CACHE")
        .env_remove("KUJO_GREP_WATCH")
        .stdin(Stdio::null());
    if id < 5 {
        cmd.arg("grep");
    }
    if id == 3 || id == 4 {
        cmd.env("KUJO_GREP_CACHE", cache);
    }
    if id == 4 {
        cmd.env("KUJO_GREP_WATCH", "use");
    }
    if id == 6 {
        cmd.arg("--no-cache");
    }
    cmd.args(["-n", pattern, &args[5]]);
    cmd
}

fn records(mut cmd: Command, raw: bool) -> Vec<Vec<u8>> {
    let out = cmd.output().unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{cmd:?}: {out:?}");
    assert!(out.stdout.ends_with(b"\n"));
    let mut rows = Vec::new();
    for line in out.stdout.split_inclusive(|&b| b == b'\n') {
        let mut row = line.to_vec();
        // The Linux drivers corpus has no colons in its paths.
        if raw {
            let colon = line.iter().enumerate().filter(|&(_, b)| *b == b':').nth(1).unwrap().0;
            assert_eq!(row.remove(colon + 1), b' ');
        }
        rows.push(row);
    }
    rows.sort_unstable();
    rows
}

struct Session(std::process::Child);
impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// Evaluate unrounded paired-run means. Each query must clear both
// competitors and the independent absolute budget.
fn meets_target(candidate: f64, raw: f64, raw_off: f64) -> bool {
    candidate < 46.0 && candidate <= 0.8 * raw && candidate <= 0.8 * raw_off
}

fn mean(times: &[f64]) -> f64 {
    times.iter().sum::<f64>() / times.len() as f64
}

fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(
        args.len(),
        7,
        "pass release main candidate rawgrep tree fresh-cache-dir|--uncached"
    );
    let cache = Path::new(&args[6]);
    let uncached = cache == Path::new("--uncached");
    if !uncached {
        assert!(cache.is_absolute());
        fs::create_dir(cache).unwrap();
        fs::set_permissions(cache, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let ids: &[usize] = if uncached { &[0, 1, 2, 5, 6] } else { &[0, 1, 2, 3, 4, 5, 6] };
    let runs: usize = env::var("RUNS").unwrap_or_else(|_| "75".into()).parse().unwrap();
    assert!(runs > 0);
    let require_win = env::var_os("REQUIRE_WIN").is_some_and(|s| s == "1");
    assert!(!require_win || uncached, "REQUIRE_WIN=1 requires --uncached");
    let mut won = true;
    println!("pattern,run,tool,ms");
    for pattern in ["TODO", "[A-Z]+_SUSPEND"] {
        let make = |id| command(id, &args, pattern, cache);
        let mut session = None;
        if !uncached {
            let start = Instant::now();
            let mut watcher = Session(
                make(3)
                    .env("KUJO_GREP_WATCH", "serve")
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped())
                    .spawn()
                    .unwrap(),
            );
            let mut ready = String::new();
            BufReader::new(watcher.0.stderr.take().unwrap()).read_line(&mut ready).unwrap();
            assert!(ready.contains("watching until"), "{ready}");
            eprintln!(
                "{pattern} watch preparation {:.2} ms",
                start.elapsed().as_secs_f64() * 1000.0
            );
            session = Some(watcher);
        }
        let expected = records(make(0), false);
        for &id in &ids[1..] {
            assert!(records(make(id), id >= 5) == expected, "mismatch {} {pattern}", LABELS[id]);
        }
        if !uncached {
            assert!(fs::read_dir(cache).unwrap().any(|entry| entry
                .unwrap()
                .metadata()
                .unwrap()
                .len()
                > 64));
            assert!(records(make(3), false) == expected, "warm mismatch");
        }
        eprintln!("{pattern} verified {} matching lines", expected.len());
        let mut samples: [Vec<f64>; 7] = Default::default();
        for round in 0..runs + 5 {
            for i in 0..ids.len() {
                let id = ids[(i + round) % ids.len()];
                let mut cmd = make(id);
                cmd.stdout(Stdio::null());
                let start = Instant::now();
                let status = cmd.status().unwrap();
                let ms = start.elapsed().as_secs_f64() * 1000.0;
                assert!(status.success(), "{cmd:?}: {status}");
                if round >= 5 {
                    samples[id].push(ms);
                    println!("{pattern},{},{},{ms:.6}", round - 4, LABELS[id]);
                }
            }
        }
        if let Some(mut watcher) = session {
            assert!(watcher.0.try_wait().unwrap().is_none());
        }
        if uncached {
            let candidate = mean(&samples[2]);
            let raw = mean(&samples[5]);
            let raw_off = mean(&samples[6]);
            let pass = meets_target(candidate, raw, raw_off);
            won &= pass;
            eprintln!(
                "{pattern} uncached target {} (20% below both rawgrep means, {:.3} ms, and under 46 ms)",
                if pass { "met" } else { "missed" },
                0.8 * raw.min(raw_off)
            );
        }
        for (label, mut times) in LABELS.iter().zip(samples) {
            if times.is_empty() {
                continue;
            }
            times.sort_by(f64::total_cmp);
            let mean = mean(&times);
            eprintln!("{label} mean {mean:.2} ms, median {:.2} ms", times[runs / 2]);
        }
    }
    if require_win && !won {
        std::process::exit(1);
    }
}

#[test]
fn win_requires_both_rawgrep_modes_and_strict_absolute_budget() {
    assert!(meets_target(12.0, 15.0, 35.0));
    assert!(!meets_target(12.0001, 15.0, 35.0));
    assert!(!meets_target(12.0001, 35.0, 15.0));
    assert!(!meets_target(46.0, 60.0, 60.0));
    assert!(meets_target(45.999, 60.0, 60.0));
}
