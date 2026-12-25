//! The CLI is the controller. Kill it at observable boundaries, never on a timer.
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::tempdir;

const BIN: &str = env!("CARGO_BIN_EXE_kujo");
const MODES: [&str; 2] = ["--vm", "--interpreter"];
const INPUT: &str = "examples/recovery/orders.json";
const READ: &[&str] = &["--allow-fs-read"];
const MUTATE: &[&str] =
    &["--allow-fs-read", "--allow-fs-write", "--allow-clock", "--allow-fs-delete"];
const SECRET: &str = "D_PRIVATE_SENTINEL";
fn cli(mode: &str, flags: &[&str], script: &str) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.args(["run", mode, "--untrusted"])
        .args(flags)
        .arg(format!("examples/recovery/{script}.kujo"))
        .arg("--");
    cmd
}
fn run(cmd: &mut Command) -> Output {
    let out = cmd.output().unwrap();
    for bytes in [&out.stdout, &out.stderr] {
        assert!(!String::from_utf8_lossy(bytes).contains(SECRET));
    }
    out
}
fn ok(out: Output) -> String {
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}
fn rejected(out: Output, reason: &str) {
    assert!(
        !out.status.success() && String::from_utf8_lossy(&out.stderr).contains(reason),
        "{out:?}"
    );
}
fn snapshot(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(dir)
        .unwrap()
        .map(|p| {
            let file = p.unwrap();
            (file.file_name().into_string().unwrap(), fs::read(file.path()).unwrap())
        })
        .collect()
}

#[test]
fn offline_sequence_and_hermetic_misses() {
    let ai = Path::new("tests/fixtures/ai_cassettes");
    let before = snapshot(ai);
    let dir = tempdir().unwrap();
    let path = dir.path().join("fixture");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    for mode in MODES {
        let replay = |region: &str, n: &str| {
            run(cli(mode, READ, "replay")
                .env("HTTP_PROXY", format!("http://{}", listener.local_addr().unwrap()))
                .arg(&path)
                .args([region, n]))
        };
        rejected(replay("us", "0"), "replay miss");
        fs::write(&path, format!("{{\"cookie\":\"{SECRET}\"}}")).unwrap();
        rejected(replay("us", "0"), "replay corrupt");
        fs::write(&path, "{").unwrap();
        rejected(replay("us", "0"), "replay corrupt");
        fs::copy(INPUT, &path).unwrap();
        rejected(replay("eu", "0"), "replay miss");
        assert_eq!(ok(replay("us", "0")), r#"{"USD":125}"#);
        rejected(replay("us", "1"), "recorded HTTP 503");
        rejected(replay("us", "2"), "replay exhausted");
        rejected(replay(SECRET, "0"), "request rejected");
        fs::remove_file(&path).unwrap();
    }
    assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
    assert_eq!(snapshot(ai), before);
}

#[cfg(feature = "runtime-network")]
#[test]
fn explicit_capture_allowlist() {
    for mode in MODES {
        for second in [
            r#"{"error":"unavailable"}"#.to_owned(),
            format!("{{\"error\":\"unavailable\",\"private\":\"{SECRET}\"}}"),
            SECRET.repeat(60),
        ] {
            let accepted = second == r#"{"error":"unavailable"}"#;
            let server = TcpListener::bind("127.0.0.1:0").unwrap();
            server.set_nonblocking(true).unwrap();
            let port = server.local_addr().unwrap().port().to_string();
            let dir = tempdir().unwrap();
            let path = dir.path().join("fixture");
            let capture = || {
                // Explicit allow flags restrict effects while permitting this loopback fixture.
                let mut cmd = Command::new(BIN);
                cmd.args([
                    "run",
                    mode,
                    "--allow-net-client",
                    "--allow-fs-write",
                    "examples/recovery/record.kujo",
                    "--",
                ]);
                cmd.args(["--record-synthetic", &port, "us"]).arg(&path);
                cmd
            };
            rejected(run(capture().arg(SECRET)), "");
            assert_eq!(server.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
            let serve = thread::spawn(move || {
                for (status, body) in [
                    ("200 OK", r#"{"currency":"USD","minor":125,"paid":true}"#),
                    ("503 Unavailable", &second),
                ] {
                    let start = Instant::now();
                    let mut socket = loop {
                        if let Ok((s, _)) = server.accept() {
                            break s;
                        }
                        assert!(start.elapsed() < Duration::from_secs(10));
                        thread::sleep(Duration::from_millis(5));
                    };
                    socket.set_nonblocking(false).unwrap();
                    socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                    let lines = BufReader::new(&socket)
                        .lines()
                        .map(Result::unwrap)
                        .take_while(|l| !l.is_empty())
                        .collect::<Vec<_>>()
                        .join("\n")
                        .to_lowercase();
                    assert!(lines.starts_with("get /orders http/"));
                    assert!(
                        lines.contains("accept: application/json")
                            && lines.contains("x-region: us")
                    );
                    assert!(!lines.contains("cookie:") && !lines.contains("authorization:"));
                    let _=write!(socket,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nSet-Cookie: {SECRET}\r\nX-Private: {SECRET}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
                }
            });
            let result = run(&mut capture());
            serve.join().unwrap();
            if accepted {
                ok(result);
                assert_eq!(fs::read(path).unwrap(), fs::read(INPUT).unwrap());
            } else {
                rejected(result, "record rejected");
                assert!(snapshot(dir.path()).is_empty());
            }
        }
    }
}

#[cfg(unix)]
mod recovery {
    use super::*;
    struct Run {
        root: tempfile::TempDir,
        mode: &'static str,
    }
    impl Run {
        fn new(mode: &'static str) -> Self {
            let r = Self { root: tempdir().unwrap(), mode };
            let plan = r.invoke("plan", READ, "");
            assert_eq!(plan["opaque"], json!(["Eval", "RunLedger"]));
            assert!(snapshot(r.root.path()).is_empty());
            ok(run(cli(mode, MUTATE, "init").arg(r.root.path())));
            r.approve();
            r
        }
        fn path(&self, name: &str) -> std::path::PathBuf {
            self.root.path().join(name)
        }
        fn get(&self, name: &str) -> Value {
            serde_json::from_slice(&fs::read(self.path(name)).unwrap()).unwrap()
        }
        fn cmd(&self, action: &str, flags: &[&str], arg: &str) -> Command {
            let mut cmd = cli(self.mode, flags, "job");
            cmd.arg(action).arg(self.root.path()).arg(INPUT);
            if !arg.is_empty() {
                cmd.arg(arg);
            }
            cmd
        }
        fn invoke(&self, action: &str, flags: &[&str], arg: &str) -> Value {
            serde_json::from_str(&ok(run(&mut self.cmd(action, flags, arg)))).unwrap()
        }
        fn approve(&self) {
            let plan = self.invoke("plan", READ, "");
            self.invoke("approve", MUTATE, plan["operation"]["key"].as_str().unwrap());
        }
        fn verify(&self) {
            let destination = self.get("destination.json");
            assert_eq!(destination["counter"], 1);
            assert_eq!(destination["report"], json!({"USD":125}));
            assert_eq!(destination["key"], self.get("checkpoint.json")["operation"]["key"]);
            assert_eq!(self.get("report.json"), destination["report"]);
            assert!(!self.path("render.tmp").exists());
        }
        fn lost(&self) {
            rejected(run(&mut self.cmd("execute", MUTATE, "drop")), "reply lost");
            let before = snapshot(self.root.path());
            let status = self.invoke("inspect", READ, "");
            assert_eq!(status["phase"], "submitting");
            assert_eq!(status["lookup"], "present");
            self.invoke("plan", READ, "");
            assert_eq!(snapshot(self.root.path()), before);
        }
    }

    #[test]
    fn killed_controllers_and_overlapping_resume() {
        for mode in MODES {
            for fault in ["prepared", "committed", "acknowledged"] {
                let r = Run::new(mode);
                let mut child =
                    r.cmd("execute", MUTATE, fault).stdout(Stdio::null()).spawn().unwrap();
                let start = Instant::now();
                while !r.path("paused.json").exists() {
                    if start.elapsed() > Duration::from_secs(15)
                        || child.try_wait().unwrap().is_some()
                    {
                        let _ = child.kill();
                        let _ = child.wait();
                        panic!("did not reach {fault}");
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                let conflict = run(&mut r.cmd("resume", MUTATE, ""));
                child.kill().unwrap();
                child.wait().unwrap();
                assert!(!conflict.status.success());
                assert_eq!(r.get("paused.json")["boundary"], fault);
                assert_eq!(r.get("destination.json")["counter"], i32::from(fault != "prepared"));
                assert_eq!(
                    r.get("checkpoint.json")["phase"],
                    if fault == "committed" { "submitting" } else { fault }
                );
                let mut first = r
                    .cmd("resume", MUTATE, "")
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap();
                let second = run(&mut r.cmd("resume", MUTATE, ""));
                assert!(first.wait().unwrap().success() || second.status.success());
                r.invoke("resume", MUTATE, "");
                r.verify();
                assert!(!r.path("terminal.json").exists());
            }
        }
    }

    #[test]
    fn uncertainty_never_resubmits() {
        for mode in MODES {
            let r = Run::new(mode);
            r.lost();
            let block = |reason| rejected(run(&mut r.cmd("resume", MUTATE, "")), reason);
            let dest = r.path("destination.json");
            let original = fs::read(&dest).unwrap();
            fs::remove_file(&dest).unwrap();
            block("lookup unavailable");
            fs::write(&dest, r#"{"counter":0,"key":"","report":{},"revision":1}"#).unwrap();
            block("uncertain submission");
            assert_eq!(r.get("destination.json")["counter"], 0);
            fs::write(&dest, r#"{"counter":1,"key":"wrong","report":{},"revision":2}"#).unwrap();
            block("conflicting destination");
            fs::write(&dest, &original).unwrap();
            let changed = r.path("changed.json");
            fs::write(&changed, SECRET).unwrap();
            rejected(
                run(cli(mode, MUTATE, "job").arg("resume").arg(r.root.path()).arg(changed)),
                "replay corrupt",
            );
            fs::remove_file(r.path("approval.json")).unwrap();
            block("missing authority");
            r.approve();
            let mut stale = r.get("approval.json");
            stale["expires"] = json!(1);
            fs::write(r.path("approval.json"), stale.to_string()).unwrap();
            block("stale authority");
            r.approve();
            let checkpoint = r.path("checkpoint.json");
            let raw = fs::read(&checkpoint).unwrap();
            fs::write(&checkpoint, "{}").unwrap();
            block("changed input");
            fs::remove_file(&checkpoint).unwrap();
            block("missing intent");
            fs::write(checkpoint, raw).unwrap();
            r.invoke("resume", MUTATE, "");
            r.verify();
            fs::write(r.path("report.json"), "{}").unwrap();
            block("parent output mismatch");
            assert_eq!(fs::read(dest).unwrap(), original);
            assert!(!r.path("terminal.json").exists());
        }
    }

    #[test]
    fn cleanup_requires_repair_then_new_approval() {
        for mode in MODES {
            let r = Run::new(mode);
            let restricted = &["--allow-fs-read", "--allow-fs-write", "--allow-clock"];
            rejected(run(&mut r.cmd("execute", restricted, "")), "cleanup failed");
            assert!(r.path("render.tmp").exists());
            let evidence = r.get("cleanup-failed.json");
            rejected(run(&mut r.cmd("resume", MUTATE, "")), "repair required");
            r.invoke("repair", MUTATE, "");
            assert_eq!(r.get("checkpoint.json")["phase"], "acknowledged");
            rejected(run(&mut r.cmd("resume", MUTATE, "")), "wrong authority");
            r.approve();
            r.invoke("resume", MUTATE, "");
            assert_eq!(r.get("cleanup-failed.json"), evidence);
            r.verify();
        }
    }

    #[test]
    #[ignore = "requires sibling Eval and RunLedger checkouts at the audited revisions"]
    fn ecosystem_finalization() {
        for mode in MODES {
            let r = Run::new(mode);
            r.lost();
            let grants =
                &["--allow-fs-read", "--allow-fs-write", "--allow-clock", "--allow-process-exec"];
            rejected(run(&mut r.cmd("finalize", grants, BIN)), "incomplete parent");
            r.invoke("resume", MUTATE, "");
            rejected(run(&mut r.cmd("finalize", MUTATE, BIN)), "allow-process-exec");
            assert!(!r.path("terminal.json").exists());
            let result = r.invoke("finalize", grants, BIN);
            assert_eq!(result["result"], "verified");
            assert_eq!(r.invoke("resume", MUTATE, ""), result);
            r.verify();
            let receipt = r.get("receipt.json");
            assert_eq!(receipt["id"], result["key"]);
            assert_eq!(receipt["status"], "pass");
            assert!(!receipt.to_string().contains(r.root.path().to_str().unwrap()));
            assert_eq!(r.get("evaluation.json")["checks"], 4);
            fs::write(r.path("receipt.json"), "{}").unwrap();
            rejected(run(&mut r.cmd("resume", MUTATE, "")), "terminal evidence mismatch");
        }
    }
}

#[test]
fn recovery_usage_and_leftover_evidence_fail_before_publication() {
    for mode in MODES {
        for (script, argv) in [
            ("replay", vec![INPUT, "us"]),
            ("replay", vec![INPUT, "us", "0", "extra"]),
            ("init", vec!["unexpected", "extra"]),
            ("job", vec!["plan", ".", INPUT, "extra"]),
            ("job", vec!["inspect", ".", INPUT, "extra"]),
            ("job", vec!["repair", ".", INPUT, "extra"]),
        ] {
            let output = run(cli(mode, &[], script).args(argv));
            assert_eq!(output.status.code(), Some(2), "{script} {output:?}");
            assert!(output.stdout.is_empty() && !output.stderr.is_empty());
        }
        for name in ["evaluation.json", "receipt.json", "paused.json", "cleanup-failed.json"] {
            let root = tempdir().unwrap();
            let evidence = root.path().join(name);
            fs::write(&evidence, "previous").unwrap();
            rejected(run(cli(mode, MUTATE, "init").arg(root.path())), "existing run");
            assert_eq!(fs::read_to_string(evidence).unwrap(), "previous");
            assert!(!root.path().join("destination.json").exists());
        }
    }
}
