use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn reserve_port() -> Option<u16> {
    match TcpListener::bind("127.0.0.1:0") {
        Ok(listener) => listener.local_addr().ok().map(|address| address.port()),
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => None,
        Err(error) => panic!("failed to reserve local port: {error}"),
    }
}

fn temp_script(label: &str, source: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should follow the Unix epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "kujo_http_concurrency_{label}_{}_{}_{}.kujo",
        std::process::id(),
        nonce,
        TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&path, source).expect("failed to write temporary Kujo script");
    path
}

fn spawn_server(script: &Path, interpreter: bool, maximum: usize) -> Child {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
    command.arg("run").arg(script);
    if interpreter {
        command.arg("--interpreter");
    }
    command
        .args(["--allow-net-server", "--allow-clock"])
        .env("KUJO_HTTP_SERVER_MAX_IN_FLIGHT", maximum.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("failed to launch routed HTTP server")
}

fn wait_until_ready(port: u16, expected_status: u16) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if let Ok((status, _)) = request(port, "/ready") {
            assert_eq!(status, expected_status);
            return;
        }
        thread::sleep(Duration::from_millis(20));
    }
    panic!("server on port {port} did not become ready");
}

fn request(port: u16, path: &str) -> std::io::Result<(u16, String)> {
    let mut stream = TcpStream::connect_timeout(
        &format!("127.0.0.1:{port}").parse().expect("valid test address"),
        Duration::from_millis(500),
    )?;
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    write!(stream, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n")?;
    stream.flush()?;
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes)?;
    let text = String::from_utf8_lossy(&bytes);
    let status = text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "missing status"))?;
    let body = text.split_once("\r\n\r\n").map(|(_, body)| body).unwrap_or_default();
    Ok((status, body.to_string()))
}

fn terminate(mut child: Child, script: &Path) {
    if child.try_wait().ok().flatten().is_none() {
        let _ = child.kill();
    }
    let _ = child.wait();
    let _ = fs::remove_file(script);
}

fn for_each_runtime(mut check: impl FnMut(bool)) {
    check(false);
    check(true);
}

#[test]
fn wildcard_server_teardown_does_not_wait_for_a_network_connect_timeout() {
    let server = tiny_http::Server::http("0.0.0.0:0").expect("wildcard listener");
    let (completed, completion) = std::sync::mpsc::channel();
    thread::spawn(move || {
        drop(server);
        let _ = completed.send(());
    });
    completion
        .recv_timeout(Duration::from_secs(1))
        .expect("dropping a wildcard listener must wake accept through loopback");
}

#[test]
fn slow_handler_does_not_block_fast_handler() {
    for_each_runtime(|interpreter| {
        let Some(port) = reserve_port() else { return };
        let script = temp_script(
            "overlap",
            &format!(
                "server := http_server({port})\nserver = server.route(\"GET\", \"/ready\", func(req) {{ return http_response(200, \"ready\") }})\nserver = server.route(\"GET\", \"/slow\", func(req) {{ sleep(400) return http_response(200, \"slow\") }})\nserver = server.route(\"GET\", \"/fast\", func(req) {{ return http_response(200, \"fast\") }})\nserver.listen()\n"
            ),
        );
        let child = spawn_server(&script, interpreter, 4);
        wait_until_ready(port, 200);

        let slow = thread::spawn(move || request(port, "/slow"));
        thread::sleep(Duration::from_millis(60));
        let started = Instant::now();
        let (status, body) = request(port, "/fast").expect("fast request should complete");
        let fast_elapsed = started.elapsed();
        let slow_result =
            slow.join().expect("slow request thread should join").expect("slow request");

        assert_eq!((status, body.as_str()), (200, "fast"));
        assert_eq!((slow_result.0, slow_result.1.as_str()), (200, "slow"));
        assert!(fast_elapsed < Duration::from_millis(250), "fast request took {fast_elapsed:?}");
        terminate(child, &script);
    });
}

#[test]
fn concurrent_requests_keep_request_state_isolated() {
    for_each_runtime(|interpreter| {
        let Some(port) = reserve_port() else { return };
        let script = temp_script(
            "isolation",
            &format!(
                "server := http_server({port})\nserver = server.route(\"GET\", \"/echo/:id\", func(req) {{ sleep(30) return http_response(200, req[\"params\"][\"id\"]) }})\nserver.listen()\n"
            ),
        );
        let child = spawn_server(&script, interpreter, 8);
        // An unmatched route answers synchronously without taking a permit.
        // A routed readiness handler can still own a slot after client EOF,
        // leaving fewer than eight slots for the eight simultaneous echoes.
        wait_until_ready(port, 404);

        let handles: Vec<_> = (0..8)
            .map(|id| thread::spawn(move || (id, request(port, &format!("/echo/{id}")))))
            .collect();
        for handle in handles {
            let (id, result) = handle.join().expect("request thread should join");
            let (status, body) = result.expect("isolated request should complete");
            assert_eq!(status, 200);
            assert_eq!(body, id.to_string());
        }
        terminate(child, &script);
    });
}

type PendingResponse = thread::JoinHandle<std::io::Result<(u16, String)>>;

fn hold_request(
    script: &Path,
    interpreter: bool,
    port: u16,
) -> (Child, PendingResponse, thread::JoinHandle<()>) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
    command.arg("run").arg(script);
    if interpreter {
        command.arg("--interpreter");
    }
    let mut child = command
        .args(["--allow-net-server", "--allow-clock"])
        .env("KUJO_HTTP_SERVER_MAX_IN_FLIGHT", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("launch held request probe");

    // Use the actual first request as the readiness probe. A separate
    // /ready response can still own the only worker after client EOF.
    // The caller releases the admitted handler through stdin.
    let first = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match request(port, "/hold") {
                Err(e)
                    if e.kind() == std::io::ErrorKind::ConnectionRefused
                        && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(10))
                }
                result => break result,
            }
        }
    });
    let out = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let reader = thread::spawn(move || {
        use std::io::BufRead;
        for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
            if line.trim() == "holding" {
                let _ = tx.send(());
            }
        }
    });
    if rx.recv_timeout(Duration::from_secs(6)).is_err() {
        terminate(child, script);
        panic!("first handler did not acquire capacity");
    }
    (child, first, reader)
}

#[test]
fn exhausted_capacity_returns_service_unavailable() {
    for_each_runtime(|interpreter| {
        let Some(port) = reserve_port() else { return };
        let script = temp_script(
            "capacity",
            &format!(
                "server := http_server({port})\nserver = server.route(\"GET\", \"/hold\", func(req) {{ print(\"holding\") input(\"\") return http_response(200, \"done\") }})\nserver.listen()\n"
            ),
        );
        let (mut child, first, reader) = hold_request(&script, interpreter, port);
        let second = request(port, "/hold");
        let release = child.stdin.take().unwrap().write_all(b"release\n");
        let response = first.join();
        terminate(child, &script);
        reader.join().unwrap();
        let (status, body) = second.expect("overload response should complete");
        assert_eq!(status, 503);
        assert_eq!(body, "Service Unavailable");
        release.expect("release first worker");
        assert_eq!(response.expect("first request joins").expect("first request").0, 200);
    });
}

#[test]
#[cfg(unix)]
fn process_shutdown_terminates_in_flight_handlers() {
    for_each_runtime(|interpreter| {
        let Some(port) = reserve_port() else { return };
        let script = temp_script(
            "shutdown",
            &format!(
                "server := http_server({port})\nserver = server.route(\"GET\", \"/hold\", func(req) {{ print(\"holding\") input(\"\") sleep(350) return http_response(200, \"done\") }})\nserver.listen()\n"
            ),
        );
        // Signal only after the request has entered its handler, even on a busy runner.
        let (mut child, pending, reader) = hold_request(&script, interpreter, port);

        let started = Instant::now();
        use rustix::process::{kill_process, Pid, Signal};
        kill_process(Pid::from_child(&child), Signal::TERM).expect("SIGTERM should be delivered");
        child.stdin.take().unwrap().write_all(b"release\n").expect("release handler");
        let status = child.wait().expect("terminated server should be waitable");
        reader.join().unwrap();
        assert!(status.success(), "graceful server shutdown should succeed");
        assert!(started.elapsed() < Duration::from_secs(1));
        let (pending_status, pending_body) = pending
            .join()
            .expect("pending request thread should join")
            .expect("in-flight request should drain");
        assert_eq!((pending_status, pending_body.as_str()), (200, "done"));
        let _ = fs::remove_file(script);
    });
}
