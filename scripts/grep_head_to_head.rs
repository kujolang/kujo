//! Standalone Linux comparison. See docs/search/rawgrep-comparison.md.
use std::{
    env, fs,
    io::{BufRead, BufReader},
    os::unix::fs::{DirBuilderExt, PermissionsExt},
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

fn command(
    id: usize,
    args: &[String],
    pattern: &str,
    cache: &Path,
    jobs: Option<std::num::NonZeroUsize>,
) -> Command {
    let mut cmd = Command::new(&args[[1, 2, 3, 3, 3, 4, 4][id]]);
    cmd.env_remove("RIPGREP_CONFIG_PATH")
        .env_remove("RIPGREP_THREADS")
        .env_remove("KUJO_GREP_CACHE")
        .env_remove("KUJO_GREP_WATCH")
        .stdin(Stdio::null());
    if id < 5 {
        cmd.arg("grep");
    }
    if let Some(n) = jobs {
        cmd.arg(if id < 5 { "-j" } else { "-t" }).arg(n.to_string());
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

// Some tools retain auxiliary state even with their search cache off.
// Give every invocation a new private home before starting its timer.
fn isolate_home(cmd: &mut Command, root: &Path, index: usize) {
    let home = root.join(index.to_string());
    fs::DirBuilder::new().mode(0o700).create(&home).unwrap();
    cmd.env("HOME", &home).env("XDG_CACHE_HOME", home.join(".cache"));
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

// With a fixed cyclic order every tool follows the same predecessor.
// Rotate and reverse the five-tool Williams design so each ordered pair
// occurs twice within rounds over ten rounds.
fn uncached_order(round: usize) -> [usize; 5] {
    let mut order = [0, 1, 4, 2, 3].map(|index| (index + round % 5) % 5);
    if round % 10 >= 5 {
        order.reverse();
    }
    order
}

fn median(sorted: &[f64]) -> f64 {
    (sorted[(sorted.len() - 1) / 2] + sorted[sorted.len() / 2]) / 2.0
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
    let jobs = env::var_os("GREP_BENCH_JOBS").map(|value| {
        value
            .to_str()
            .and_then(|n| n.parse::<std::num::NonZeroUsize>().ok())
            .expect("GREP_BENCH_JOBS must be a positive integer")
    });
    if let Some(n) = jobs {
        eprintln!("requesting {n} workers from both tools");
    }
    let require_win = env::var_os("REQUIRE_WIN").is_some_and(|s| s == "1");
    assert!(!require_win || uncached, "REQUIRE_WIN=1 requires --uncached");
    let homes = env::var_os("GREP_BENCH_FRESH_HOMES").map(std::path::PathBuf::from);
    if let Some(root) = &homes {
        assert!(uncached && root.is_absolute(), "fresh homes need --uncached and an absolute path");
        fs::DirBuilder::new().mode(0o700).create(root).unwrap();
        eprintln!("using a new HOME and XDG_CACHE_HOME for each process");
    }
    let mut invocation = 0;
    let mut won = true;
    println!("pattern,run,tool,ms");
    for pattern in ["TODO", "[A-Z]+_SUSPEND"] {
        let mut make = |id| {
            let mut cmd = command(id, &args, pattern, cache, jobs);
            if let Some(root) = &homes {
                isolate_home(&mut cmd, root, invocation);
                invocation += 1;
            }
            cmd
        };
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
            let order = uncached_order(round);
            for i in 0..ids.len() {
                let id = if uncached { ids[order[i]] } else { ids[(i + round) % ids.len()] };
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
        if uncached {
            // Check the result after the timed runs as well as on first use.
            for &id in ids {
                assert!(
                    records(make(id), id >= 5) == expected,
                    "post-run mismatch {} {pattern}",
                    LABELS[id]
                );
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
            for reference in [1, 5, 6] {
                let wins =
                    samples[2].iter().zip(&samples[reference]).filter(|(a, b)| a < b).count();
                eprintln!(
                    "{pattern} candidate faster than {} in {wins}/{runs} rounds",
                    LABELS[reference]
                );
            }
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
            eprintln!("{label} mean {mean:.2} ms, median {:.2} ms", median(&times));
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

#[test]
fn uncached_order_balances_positions_and_predecessors_after_warmup() {
    let mut positions = [[0; 5]; 5];
    let mut pairs = [[0; 5]; 5];
    for round in 5..15 {
        let order = uncached_order(round);
        let mut sorted = order;
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 1, 2, 3, 4]);
        for (position, id) in order.into_iter().enumerate() {
            positions[position][id] += 1;
        }
        for pair in order.windows(2) {
            pairs[pair[0]][pair[1]] += 1;
        }
    }
    assert_eq!(positions, [[2; 5]; 5]);
    for (i, row) in pairs.iter().enumerate() {
        for (j, &count) in row.iter().enumerate() {
            assert_eq!(count, if i == j { 0 } else { 2 });
        }
    }
}

#[test]
fn median_uses_both_middle_samples_for_even_runs() {
    assert_eq!(median(&[3.0]), 3.0);
    assert_eq!(median(&[1.0, 2.0, 8.0]), 2.0);
    assert_eq!(median(&[1.0, 2.0, 8.0, 17.0]), 5.0);
}

#[test]
fn fresh_homes_separate_processes_and_cache_directories() {
    let root = env::temp_dir().join(format!("grep-home-test-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
    for index in 0..2 {
        let mut cmd = Command::new("grep");
        isolate_home(&mut cmd, &root, index);
        let home = root.join(index.to_string());
        let vars: std::collections::HashMap<_, _> = cmd.get_envs().collect();
        assert_eq!(vars[std::ffi::OsStr::new("HOME")], Some(home.as_os_str()));
        assert_eq!(
            vars[std::ffi::OsStr::new("XDG_CACHE_HOME")],
            Some(home.join(".cache").as_os_str())
        );
        assert_eq!(home.metadata().unwrap().permissions().mode() & 0o077, 0);
        assert!(home.read_dir().unwrap().next().is_none());
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn worker_limit_is_optional_and_applies_to_both_tools() {
    let args = vec![String::from("fixture"); 7];
    for id in 0..LABELS.len() {
        let flag = if id < 5 { "-j" } else { "-t" };
        let make = |jobs| command(id, &args, "TODO", Path::new("cache"), jobs);
        assert!(!make(None).get_args().any(|arg| arg == flag));
        let cmd = make(std::num::NonZeroUsize::new(4));
        let mut args = cmd.get_args().skip_while(|arg| *arg != flag);
        assert_eq!(args.nth(1).unwrap(), "4");
    }
}
