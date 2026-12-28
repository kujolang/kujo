//! Standalone Linux experiment. Run beside base, pack and rawgrep.
//! A joint process emits query-tagged records and only has a total time.
use std::{
    process::{Command, Stdio},
    time::Instant,
};

const QUERIES: [&str; 2] = ["TODO", "[A-Z]+_SUSPEND"];
const FLOOR: [&str; 5] = ["base", "raw", "off", "open", "read"];
const MODES: [&str; 8] =
    ["base", "raw", "off", "file", "pack", "both-file", "both-pack", "both-large"];

fn run(mode: &str, q: usize, j: &str, check: bool) -> (Vec<Vec<u8>>, f64) {
    let joint = mode.starts_with("both");
    let raw = matches!(mode, "raw" | "off");
    let mut cmd = Command::new(match mode {
        "base" => "./base",
        "raw" | "off" => "./rawgrep",
        _ => "./pack",
    });
    for key in [
        "KUJO_GREP_CACHE",
        "KUJO_GREP_WATCH",
        "RIPGREP_CONFIG_PATH",
        "RIPGREP_THREADS",
        "PACK_AUDIT",
    ] {
        cmd.env_remove(key);
    }
    cmd.stdin(Stdio::null());
    if !check {
        cmd.stdout(Stdio::null());
    }
    let control = matches!(mode, "open" | "read");
    if control {
        cmd.arg(format!("--{mode}")).args(["-j", j]);
    } else if raw {
        cmd.args(["-t", j]);
        if mode == "off" {
            cmd.arg("--no-cache");
        }
    } else {
        cmd.args(["grep", "-j", j]);
        cmd.env(
            "PACK_KIB",
            match mode {
                "file" | "both-file" => "0",
                "both-large" => "1024",
                _ => "256",
            },
        );
    }
    if !control {
        cmd.arg("-n");
        if joint {
            cmd.args(QUERIES);
        } else {
            cmd.arg(QUERIES[q]);
        }
    }
    cmd.arg(
        std::env::var_os("GREP_PACK_ROOT").expect("set GREP_PACK_ROOT to the drivers/net fixture"),
    );
    let start = Instant::now();
    let out = cmd.output().unwrap();
    let ms = start.elapsed().as_secs_f64() * 1e3;
    assert!(
        out.status.success() && out.stderr.is_empty(),
        "{cmd:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut rows = vec![];
    if check {
        for row in out.stdout.split_inclusive(|b| *b == b'\n') {
            let mut v = row.to_vec();
            if raw {
                let i = v.iter().enumerate().filter(|(_, b)| **b == b':').nth(1).unwrap().0;
                assert_eq!(v.remove(i + 1), b' ');
            }
            if joint {
                assert_eq!(v[1], b'\t');
                assert!(matches!(v[0], b'0' | b'1'));
            } else {
                v.splice(..0, [b'0' + q as u8, b'\t']);
            }
            rows.push(v);
        }
    }
    (rows, ms)
}

fn measure(mode: &str, j: &str, reverse: bool, check: bool) -> (Vec<Vec<u8>>, f64, f64) {
    let (mut a, x) = run(mode, reverse as usize, j, check);
    let mut y = 0.;
    if !mode.starts_with("both") {
        let (b, t) = run(mode, (!reverse) as usize, j, check);
        a.extend(b);
        y = t;
    }
    a.sort_unstable();
    if reverse && !mode.starts_with("both") {
        (a, y, x)
    } else {
        (a, x, y)
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert!(args.len() >= 3, "pass JOBS ROUNDS [--floor]");
    let modes: &[&str] = match &args[3..] {
        [] => &MODES,
        [flag] if flag == "--floor" => &FLOOR,
        _ => panic!("pass JOBS ROUNDS [--floor]"),
    };
    let j = &args[1];
    assert!((1..=64).contains(&j.parse::<usize>().unwrap()));
    let n: usize = args[2].parse().unwrap();
    assert!(n > 0);
    let verify = || {
        let oracle = measure("base", "1", false, true).0;
        assert_eq!(oracle.len(), 1660);
        assert_eq!(oracle.iter().filter(|x| x[0] == b'0').count(), 1015);
        for &m in modes {
            if matches!(m, "open" | "read") {
                assert!(measure(m, j, false, true).0.is_empty());
                continue;
            }
            assert!(measure(m, j, false, true).0 == oracle, "{m} differs");
        }
    };
    verify();
    println!("workers,round,mode,todo_ms,regex_ms,total_ms");
    for i in 0..n + 3 {
        for k in 0..modes.len() {
            let mode = modes[(k + i) % modes.len()];
            let (_, a, b) = measure(mode, j, i % 2 == 1, false);
            if i >= 3 {
                if mode.starts_with("both") {
                    println!("{j},{},{mode},,,{a:.6}", i - 2);
                } else {
                    println!("{j},{},{mode},{a:.6},{b:.6},{:.6}", i - 2, a + b);
                }
            }
        }
    }
    verify();
}
