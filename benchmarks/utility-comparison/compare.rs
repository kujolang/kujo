//! Three-way, warm Linux file workloads. See README.md for the exact build.
#[allow(dead_code)]
#[path = "../../scripts/utility_bench.rs"]
mod bench;

use std::{
    env, fs,
    path::PathBuf,
    process::{Command, Stdio},
};

const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [2, 1, 0], [1, 2, 0], [0, 2, 1], [2, 0, 1], [1, 0, 2]];

fn main() {
    let mut paths = env::args_os().skip(1).peekable();
    let search = paths.peek().is_some_and(|arg| arg == "--search");
    if search {
        paths.next();
    }
    let bins: Vec<PathBuf> = paths.map(|p| fs::canonicalize(p).unwrap()).collect();
    if search {
        assert_eq!(bins.len(), 5, "provide kujo, find, grep, bfd, bgrep in order");
    } else {
        assert_eq!(bins.len(), 7, "provide kujo, du, awk, jq, bdu, bawk, bjq in order");
    }
    for (i, path) in bins.iter().enumerate() {
        assert!(!bins[..i].contains(path), "duplicate executable {path:?}");
    }
    let utilities = [
        ("du", "summary", vec!["-sk", "tree"]),
        ("du", "directories", vec!["-k", "tree"]),
        ("awk", "filter", vec!["-F,", "$1 % 2 == 0 {print $0}", "data.csv"]),
        ("awk", "group", vec!["-F,", "{s[$1]+=$2} END{print s[NR-1]}", "data.csv"]),
        ("jq", "extract", vec!["-c", ".id", "data.jsonl"]),
        ("jq", "construct", vec!["-c", "{id,v:.payload.value}", "data.jsonl"]),
    ];
    let searches = [
        ("find", "all", vec!["-t", "f", ".", "tree"]),
        ("find", "alias", vec!["-t", "f", "alias", "tree"]),
        ("grep", "dense", vec!["-F", "id", "data.jsonl"]),
        ("grep", "sparse", vec!["-F", ":0,", "data.jsonl"]),
    ];
    let cases = if search { &searches[..] } else { &utilities[..] };
    let blood_start = 1 + cases.len() / 2;
    println!("tool,case,n,sink,round,original_ns,blood_ns,kujo_ns");
    eprintln!("case,n,sink,original_us,blood_us,kujo_us,original_p95_us,blood_p95_us,kujo_p95_us,original_kib,blood_kib,kujo_kib");
    for n in [1, 1000, 100000] {
        let root = env::temp_dir().join(format!("kujo comparison {} {n}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let _guard = bench::Temp(root.clone());
        bench::corpus(&root, n);
        for (i, (tool, name, args)) in cases.iter().enumerate() {
            let mut commands = [1 + i / 2, blood_start + i / 2, 0].map(|index| {
                let mut cmd = Command::new(&bins[index]);
                if index == 0 {
                    cmd.arg(tool);
                }
                if index == 1 && *tool == "find" {
                    cmd.args(["tree", "-type", "f"]);
                    if *name == "alias" {
                        cmd.args(["-name", "alias"]);
                    }
                } else {
                    cmd.args(args);
                }
                cmd.current_dir(&root).env("LC_ALL", "C").stdin(Stdio::null());
                cmd
            });
            let mut golden = None;
            for cmd in &mut commands {
                let result = cmd.output().unwrap();
                assert!(
                    result.status.success() && result.stderr.is_empty(),
                    "{cmd:?} {:?}",
                    String::from_utf8_lossy(&result.stderr)
                );
                let mut data = result.stdout;
                if *tool == "du" || *tool == "find" {
                    // Directory listings may have different sibling order. Keep all bytes in each row.
                    assert!(data.ends_with(b"\n"));
                    let mut lines: Vec<_> = data.split_inclusive(|&c| c == b'\n').collect();
                    lines.sort_unstable();
                    data = lines.concat();
                }
                assert!(!data.is_empty() || *name == "filter");
                if let Some(first) = &golden {
                    assert!(
                        first == &data,
                        "mismatch {cmd:?} at size {n}: {:?}",
                        String::from_utf8_lossy(&data[..data.len().min(120)])
                    );
                } else {
                    golden = Some(data)
                }
            }
            let memory = commands
                .each_ref()
                .map(|cmd| bench::rss(cmd, &root).parse::<u64>().unwrap() / 1024);
            for sink in ["null", "file"] {
                let path =
                    if sink == "null" { PathBuf::from("/dev/null") } else { root.join("output") };
                let mut samples = [[0u128; 24]; 3];
                for round in 0..24 {
                    for index in ORDERS[round % 6] {
                        samples[index][round] = bench::measure(&mut commands[index], &path);
                    }
                    println!(
                        "{tool},{name},{n},{sink},{round},{},{},{}",
                        samples[0][round], samples[1][round], samples[2][round]
                    );
                }
                for times in &mut samples {
                    times.sort_unstable();
                }
                let [a, b, c] = samples.each_ref().map(|t| (t[11] + t[12] + 1000) / 2000);
                let [x, y, z] = samples.each_ref().map(|t| (t[22] + 500) / 1000);
                let [r, s, t] = memory;
                eprintln!("{name},{n},{sink},{a},{b},{c},{x},{y},{z},{r},{s},{t}");
            }
        }
    }
}
