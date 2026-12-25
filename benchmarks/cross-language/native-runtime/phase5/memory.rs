// Separate untimed diagnostics. The child acknowledges every sampling point
// over a pipe. No host-side polling or interval-dependent sampling.
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

pub(crate) fn rss(child: &Child) -> u64 {
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("/bin/ps")
            .args(["-o", "rss=", "-p", &child.id().to_string()])
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap().trim().parse::<u64>().unwrap() * 1024
    }
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string(format!("/proc/{}/status", child.id())).unwrap();
        let row = status.lines().find(|row| row.starts_with("VmRSS:")).expect("VmRSS");
        assert!(row.trim_end().ends_with(" kB"));
        row.split_whitespace().nth(1).unwrap().parse::<u64>().unwrap() * 1024
    }
    #[cfg(windows)]
    {
        process(child).GetProcessMemoryInfo().unwrap().WorkingSetSize as u64
    }
}

#[cfg(windows)]
pub(crate) fn process(child: &Child) -> winsafe::guard::CloseHandleGuard<winsafe::HPROCESS> {
    use winsafe::{co::PROCESS, HPROCESS};
    HPROCESS::OpenProcess(PROCESS::QUERY_INFORMATION | PROCESS::VM_READ, false, child.id())
        .expect("open child for memory sampling")
}

pub(crate) fn sample(argv: &[String], large: bool) {
    let mut cmd = Command::new(&argv[0]);
    cmd.args(["run", "--scheduler-no-timeout"]);
    match argv[2].as_str() {
        "vm" => {
            cmd.arg("--vm");
        }
        "default" => {}
        "trace" => {
            let out = cmd.arg(&argv[1]).env("DEBUG_JIT", "1").output().unwrap();
            assert!(out.status.success());
            let stderr = String::from_utf8_lossy(&out.stderr);
            let final_line = stderr
                .lines()
                .find(|line| line.starts_with("JIT: automatic attempts="))
                .expect("native counts");
            let bytes: u64 = stderr
                .lines()
                .filter_map(|line| line.strip_prefix("JIT: emitted "))
                .filter_map(|rest| rest.split_whitespace().next())
                .map(|n| n.parse::<u64>().unwrap())
                .sum();
            println!("{final_line}\n{bytes}");
            return;
        }
        _ => panic!("vm|default|trace"),
    };
    let mut child = cmd.arg(&argv[1]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut input = child.stdin.take().unwrap();
    let stages: &[u64] = if large {
        &[0, 1, 2, 10, 50, 64, 100, 128, 160, 500, 1000, 2000]
    } else {
        &[0, 1, 2, 10, 64, 100, 128, 160, 1160]
    };
    for &n in stages {
        let mut row = String::new();
        assert!(output.read_line(&mut row).unwrap() > 0, "missing checkpoint {n}");
        let unique = n.min(if large { 1000 } else { 160 });
        let expected = n * (16384 * 16383 / 2) + unique * (unique + 1) / 2 + (n - unique);
        assert_eq!(row.trim(), format!("{n} {expected}"));
        let bytes = rss(&child);
        assert!(bytes > 0);
        println!("{n} {bytes}");
        writeln!(input, "continue").unwrap();
    }
    drop(input);
    assert!(child.wait().unwrap().success());
}
