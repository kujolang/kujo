//! Standalone Rust harness for wall-clock and process RSS measurements.
//! Build with rustc --edition=2021 -O scripts/utility_bench.rs -o target/utility-bench.
use std::{
    env,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Instant,
};

pub(crate) struct Temp(pub(crate) PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn corpus(root: &Path, n: usize) {
    fs::create_dir(root.join("tree")).unwrap();
    let mut csv = std::io::BufWriter::new(File::create(root.join("data.csv")).unwrap());
    let mut json = std::io::BufWriter::new(File::create(root.join("data.jsonl")).unwrap());
    for i in 0..n {
        let dir = root.join("tree").join((i / 100).to_string());
        if i % 100 == 0 {
            fs::create_dir(&dir).unwrap();
        }
        let path = dir.join(i.to_string());
        fs::write(&path, [1u8; 16]).unwrap();
        if i % 100 == 0 {
            fs::hard_link(path, dir.join("alias")).unwrap();
        }
        writeln!(csv, "{i},2").unwrap();
        writeln!(json, "{{\"id\":{i},\"payload\":{{\"value\":{i}}}}}").unwrap();
    }
}

fn canonical(tool: &str, mut bytes: Vec<u8>) -> Vec<u8> {
    if tool == "du" {
        // Directory order determines which of two names for the same inode
        // is emitted. Canonicalize only the hard links created by corpus().
        let text = String::from_utf8(bytes).unwrap();
        let mut lines: Vec<_> = text
            .lines()
            .map(|line| {
                if let Some(prefix) = line.strip_suffix("/alias") {
                    let dir: usize = prefix.rsplit('/').next().unwrap().parse().unwrap();
                    format!("{prefix}/{}", dir * 100)
                } else {
                    line.to_string()
                }
            })
            .collect();
        lines.sort_unstable();
        bytes = lines.join("\n").into_bytes();
    }
    bytes
}
pub(crate) fn measure(cmd: &mut Command, sink: &Path) -> u128 {
    cmd.stdout(File::create(sink).unwrap());
    let start = Instant::now();
    let status = cmd.status().unwrap();
    let ns = start.elapsed().as_nanos();
    assert!(status.success(), "{cmd:?}");
    ns
}
pub(crate) fn rss(cmd: &Command, root: &Path) -> String {
    let mut time = Command::new("/usr/bin/time");
    if cfg!(target_os = "macos") {
        time.arg("-l");
    } else {
        time.args(["-f", "%M"]);
    }
    let result = time
        .arg(cmd.get_program())
        .args(cmd.get_args())
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .env("LC_ALL", "C")
        .output()
        .unwrap();
    assert!(result.status.success());
    let stderr = String::from_utf8_lossy(&result.stderr);
    if cfg!(target_os = "macos") {
        stderr
            .lines()
            .find(|s| s.contains("maximum resident set size"))
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .to_owned()
    } else {
        (stderr.trim().parse::<u64>().unwrap() * 1024).to_string()
    }
}

fn main() {
    let args: Vec<_> = env::args().collect();
    assert!(
        args.len() >= 5,
        "usage: utility-bench BIN_DIR /path/to/gdu /path/to/awk /path/to/jq [sizes...]"
    );
    let bin = fs::canonicalize(&args[1]).unwrap();
    let cases = [
        ("du", "summary", vec!["-sk", "tree"]),
        ("du", "full", vec!["-ak", "tree"]),
        ("awk", "filter", vec!["-F,", "$1 % 2 == 0 {print $0}", "data.csv"]),
        ("awk", "group", vec!["-F,", "{s[$1]+=$2} END{print s[NR-1]}", "data.csv"]),
        ("jq", "extract", vec!["-c", ".id", "data.jsonl"]),
        ("jq", "construct", vec!["-c", "{id,v:.payload.value}", "data.jsonl"]),
    ];
    let mut sizes: Vec<usize> = args[5..].iter().map(|s| s.parse().unwrap()).collect();
    if sizes.is_empty() {
        sizes = vec![1, 1000, 100000]
    }
    println!("tool,case,n,entry,sink,pair,reference_ns,kujo_ns,reference_rss_bytes,kujo_rss_bytes");
    for n in sizes {
        let root = env::temp_dir().join(format!("kujo utility bench {} {n}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let _guard = Temp(root.clone());
        corpus(&root, n);
        for (index, (tool, case, argv)) in cases.iter().enumerate() {
            let oracle = fs::canonicalize(&args[2 + index / 2]).unwrap();
            for entry in ["kujo", *tool] {
                let candidate = fs::canonicalize(bin.join(entry)).unwrap();
                assert_ne!(oracle, candidate);
                let mut a = Command::new(&oracle);
                let mut b = Command::new(candidate);
                if entry == "kujo" {
                    b.arg(tool);
                }
                for cmd in [&mut a, &mut b] {
                    cmd.current_dir(&root).env("LC_ALL", "C").args(argv).stdin(Stdio::null());
                }
                let left = a.output().unwrap();
                let right = b.output().unwrap();
                assert!(
                    left.status.success()
                        && left.status == right.status
                        && left.stderr == right.stderr
                        && canonical(tool, left.stdout) == canonical(tool, right.stdout),
                    "output mismatch: {tool} {case} {n} {entry}"
                );
                let ar = rss(&a, &root);
                let br = rss(&b, &root);
                for sink in ["null", "file"] {
                    let path = if sink == "null" {
                        PathBuf::from("/dev/null")
                    } else {
                        root.join("result")
                    };
                    for pair in 0..20 {
                        let (x, y) = if pair % 2 == 0 {
                            (measure(&mut a, &path), measure(&mut b, &path))
                        } else {
                            let y = measure(&mut b, &path);
                            (measure(&mut a, &path), y)
                        };
                        println!("{tool},{case},{n},{entry},{sink},{pair},{x},{y},{ar},{br}");
                    }
                }
            }
        }
    }
}
