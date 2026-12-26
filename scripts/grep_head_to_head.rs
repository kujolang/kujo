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
        for (label, mut times) in LABELS.iter().zip(samples) {
            if times.is_empty() {
                continue;
            }
            times.sort_by(f64::total_cmp);
            let mean = times.iter().sum::<f64>() / runs as f64;
            eprintln!("{label} mean {mean:.2} ms, median {:.2} ms", times[runs / 2]);
        }
    }
}
