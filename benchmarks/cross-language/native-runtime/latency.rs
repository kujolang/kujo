// Kujo spawn_process polls the child. Measure short CLI calls inside that
// boundary so the poll interval cannot quantize startup or check latency.
use std::{env, process::Command, time::Instant};

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let expected = if args[1] == "run" { "ready" } else { "" };
    let started = Instant::now();
    let output = Command::new(&args[0]).args(&args[1..]).output().expect("run CLI");
    let elapsed = started.elapsed().as_nanos();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(std::str::from_utf8(&output.stdout).unwrap().trim(), expected);
    println!("{elapsed}");
}
