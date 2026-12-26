// Standalone host driver. Instant measures the compiler process, including startup.
use std::{fs, process::Command, time::Instant};

fn sources(n: i64, seed: i64) -> ([String; 3], i64) {
    let mut kujo = String::new();
    let mut go = String::from("package main\nimport \"fmt\"\n");
    let mut silk = String::from(
        "import silk.core.effect { Effect }
import silk.concurrency.sync { Arc }
import silk.io.logger { Logger }
import silk.io.logger_native { StdoutLogger }
import silk.mem.allocator { Allocator, OutOfMemoryError }
",
    );
    let mut expected = seed;
    let mut calls = String::new();
    for i in 1..=n {
        let body = format!("{{\n if x > {i} {{ return x - {i} }}\n return x + {i}\n}}\n");
        kujo += &format!("func step{i}(x) {body}");
        go += &format!("func step{i}(x int64) int64 {body}");
        silk += &format!("fn step{i}(x: i64) -> i64 {body}");
        calls += &format!("x = step{i}(x)\n");
        expected = if expected > i { expected - i } else { expected + i };
    }
    kujo += &format!("mut x := {seed}\n{calls}print(x)\n");
    go += &format!("func main() {{\nvar x int64 = {seed}\n{calls}fmt.Println(x)\n}}\n");
    let mutable = if n == 0 { "" } else { "mut " };
    silk += &format!(
        "pub effect fn main() -> () ! OutOfMemoryError {{
let {mutable}x: i64 = {seed}
{calls}let mut allocator = Allocator.systemAllocatorProvider()
let logger = run Arc<StdoutLogger>.make(StdoutLogger.make())
  |> Effect.provideMut<Allocator>(&mut allocator)
let values = .{{ result: x }}
run Effect.log(\"{{result}}\\n\", &values) |> Effect.provideAmbient<Logger>(&logger)
}}\n"
    );
    ([kujo, go, silk], expected)
}

fn main() {
    let kujo = std::env::var("KUJO").expect("set KUJO to the experimental binary");
    let silk = std::env::var("SILKC").expect("set SILKC to the Silk compiler");
    let go_cache = std::env::current_dir().unwrap().join("go-cache");
    let mut verify = String::from("set -eu\ncd /work\n");
    let mut rows = String::from("functions,round,language,source_bytes,elf_bytes,elapsed_us\n");
    for n in [0, 16, 256] {
        let mut times = [vec![], vec![], vec![]];
        for round in 0..=6 {
            let (src, answer) = sources(n, 41 + round as i64);
            for offset in 0..3 {
                let idx = (round + offset) % 3;
                let lang = ["kujo", "go", "silk"][idx];
                let input = format!("main.{lang}");
                let out = format!("app-{n}-{round}-{lang}");
                assert!(!std::path::Path::new(&out).exists(), "use an empty directory");
                fs::write(&input, &src[idx]).unwrap();
                let mut cmd = Command::new([&kujo, "go", &silk][idx]);
                match idx {
                    0 => cmd.args(["native", &input, "--allow-stdout", "-o", &out]),
                    1 => cmd
                        .env("GOCACHE", &go_cache)
                        .env("GOOS", "linux")
                        .env("GOARCH", "amd64")
                        .env("CGO_ENABLED", "0")
                        .args(["build", "-o", &out, &input]),
                    _ => cmd.args([
                        "build",
                        &input,
                        "--target",
                        "x86_64-unknown-linux-gnu",
                        "--cache-dir",
                        "silk-cache",
                        "--backend",
                        "direct",
                        "--optimization",
                        "none",
                        "-o",
                        &out,
                    ]),
                };
                let start = Instant::now();
                let result = cmd.output().unwrap();
                let us = start.elapsed().as_micros();
                assert!(result.status.success(), "{cmd:?}: {result:?}");
                let size = fs::metadata(&out).unwrap().len();
                verify += &format!("./{out} > /tmp/actual 2> /tmp/errors\ntest ! -s /tmp/errors\nprintf '{answer}\\n' | cmp - /tmp/actual\n");
                if round != 0 {
                    times[idx].push(us);
                    rows += &format!("{n},{round},{lang},{},{size},{us}\n", src[idx].len());
                }
            }
        }
        for (lang, mut data) in ["kujo", "go", "silk"].into_iter().zip(times) {
            data.sort();
            eprintln!(
                "{n} {lang}: {:.2} ms median ({data:?} us)",
                (data[2] + data[3]) as f64 / 2000.
            );
        }
    }
    fs::write("verify.sh", verify).unwrap();
    let mount = format!("{}:/work:ro", std::env::current_dir().unwrap().display());
    assert!(Command::new("docker")
        .args([
            "run",
            "--rm",
            "--network=none",
            "-v",
            &mount,
            "ubuntu:24.04",
            "sh",
            "/work/verify.sh"
        ])
        .status()
        .unwrap()
        .success());
    print!("{rows}");
}
