// Wall clock includes startup, cassette IO, output capture and shutdown.
// Run at repository root. Keep contents of cassettes out of the report.
use std::{env, process::Command, time::Instant};

fn main() {
    let binaries: Vec<_> = env::args_os().skip(1).collect();
    assert_eq!(binaries.len(), 2, "expected baseline and candidate paths");
    let cases: &[(usize, &str)] = if env::var_os("KUJO_REPLAY_BENCH_VM").is_some() {
        &[
            (0, "default"),
            (0, "vm"),
            (0, "jit"),
            (1, "default"),
            (1, "vm"),
            (1, "jit"),
            (1, "auto-jit"),
        ]
    } else {
        &[(0, "default"), (0, "jit"), (1, "default"), (1, "jit"), (1, "auto-jit")]
    };
    let mut reference = None;
    let mut samples = Vec::new();
    for round in 0..=15 {
        for k in 0..cases.len() {
            let offset = if round % 2 == 0 { k } else { cases.len() - k - 1 };
            let (binary, mode) = cases[(round + offset) % cases.len()];
            let mut cmd = Command::new(&binaries[binary]);
            cmd.env("KUJO_AI_REPLAY", "tests/fixtures/ai_cassettes")
                .env("KUJO_AI_REPLAY_MODE", "strict")
                .arg("run");
            if mode != "default" {
                cmd.arg(format!("--{mode}"));
            }
            cmd.arg("examples/ai_enterprise_replay_showcase.kujo");
            let started = Instant::now();
            let output = cmd.output().expect("launch Kujo");
            let ns = started.elapsed().as_nanos();
            assert!(output.status.success(), "{mode} failed in round {round}");
            let text = String::from_utf8(output.stdout).unwrap().replace("\r\n", "\n");
            assert!(text.contains("chat_message: hello from cassette"));
            assert!(text.contains("schema_valid: true"));
            assert!(text.contains("stream_chunks: 2"));
            assert!(text.contains("secret_redacted: ***"));
            assert_eq!(&text, reference.get_or_insert_with(|| text.clone()));
            samples.push(format!(
                r#"{{"round":{round},"binary":{binary},"mode":"{mode}","elapsed_ns":{ns}}}"#
            ));
        }
    }
    println!(r#"{{"verified":true,"warmup_round":0,"samples":[{}]}}"#, samples.join(","));
}
