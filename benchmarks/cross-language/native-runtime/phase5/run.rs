// A small process adapter for the Kujo driver. Build directly with rustc.
// Pass arguments as argv, never as a shell command.
mod memory;
use std::env;
use std::io::{self, Write};
use std::process::{Command, Output};
use std::time::Instant;

#[cfg(unix)]
fn timed(argv: &[String]) -> (Output, u64) {
    let mut cmd = Command::new("/usr/bin/time");
    #[cfg(target_os = "macos")]
    cmd.arg("-l");
    #[cfg(target_os = "linux")]
    cmd.args(["-f", "phase5_kib=%M"]);
    let out = cmd.env("LC_ALL", "C").args(argv).output().expect("time");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    #[cfg(target_os = "macos")]
    let peak = stderr
        .lines()
        .find(|line| line.trim().ends_with("maximum resident set size"))
        .and_then(|line| line.split_whitespace().next())
        .and_then(|v| v.parse::<u64>().ok());
    #[cfg(target_os = "linux")]
    let peak = stderr
        .lines()
        .find_map(|line| line.strip_prefix("phase5_kib="))
        .and_then(|v| v.trim().parse::<u64>().ok())
        .and_then(|n| n.checked_mul(1024));
    let bytes = peak.expect("expected maximum RSS from /usr/bin/time");
    (out, bytes)
}

#[cfg(windows)]
fn timed(argv: &[String]) -> (Output, u64) {
    use std::os::windows::io::{AsHandle, AsRawHandle};
    use std::process::Stdio;
    let child = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    // Retain the process object across wait_with_output (consumes Child).
    let handle = child.as_handle().try_clone_to_owned().expect("duplicate process handle");
    let out = child.wait_with_output().expect("collect child");
    (out, memory::working_set(handle.as_raw_handle()).0)
}

fn host() {
    #[cfg(target_os = "linux")]
    {
        let contents = std::fs::read_to_string("/proc/meminfo").unwrap();
        for line in contents
            .lines()
            .filter(|s| s.starts_with("MemTotal:") || s.starts_with("MemAvailable:"))
        {
            println!("{line}");
        }
        let cpu = std::fs::read_to_string("/proc/cpuinfo").unwrap();
        for key in ["model name", "CPU part", "CPU implementer"] {
            if let Some(line) = cpu.lines().find(|s| s.starts_with(key)) {
                println!("{line}");
            }
        }
    }
    #[cfg(unix)]
    assert!(Command::new("uname").arg("-srm").status().unwrap().success());
    #[cfg(target_os = "macos")]
    assert!(Command::new("sysctl")
        .args(["machdep.cpu.brand_string", "hw.memsize"])
        .status()
        .unwrap()
        .success());
    #[cfg(windows)]
    assert!(Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-Command",
        "$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[Text.Encoding]::UTF8; (Get-CimInstance Win32_Processor).Name; Get-CimInstance Win32_OperatingSystem | Select-Object Version,TotalVisibleMemorySize,FreePhysicalMemory | ConvertTo-Json -Compress"]).status().unwrap().success());
}

fn main() {
    let args: Vec<_> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--time") if args.len() > 2 => {
            let start = Instant::now();
            let (output, peak) = timed(&args[2..]);
            let ns = start.elapsed().as_nanos();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            // Short Linux processes may have a zero rusage high-water mark.
            // The Kujo driver permits this only for the Linux C reference.
            println!("{ns} {peak}");
            io::stdout().write_all(&output.stdout).unwrap();
        }
        Some("--sample") if args.len() == 5 => memory::sample(&args[2..], false),
        Some("--sample-large") if args.len() == 5 => memory::sample(&args[2..], true),
        Some("--host") => host(),
        Some("--verify-auto") => {
            let out = Command::new(&args[2])
                .args([
                    "run",
                    "--scheduler-no-timeout",
                    &args[3],
                    "eight",
                    "16384",
                    "17",
                    "1",
                    "none",
                ])
                // Keep exercising the optimizing backend even when a prebuilt
                // plan can handle this loop. Phase VII checks normal dispatch
                // independently without requesting generated IR.
                .env("DEBUG_JIT_IR", "1")
                .env("DEBUG_JIT", "1")
                .output()
                .unwrap();
            let trace = String::from_utf8_lossy(&out.stderr);
            assert!(
                out.status.success()
                    && trace.contains("Successfully compiled function 'eight'")
                    && trace.contains("JIT: automatic attempts="),
                "expected trusted automatic rollout: {trace}"
            );
            assert!(String::from_utf8_lossy(&out.stdout).starts_with("0 522865605 "));
            println!("automatic");
        }
        Some("smoke" | "full" | "extended") if args.len() == 7 => {
            for key in
                ["DISABLE_JIT", "DISABLE_FUNCTION_JIT", "DEBUG_VM", "DEBUG_JIT", "DEBUG_JIT_IR"]
            {
                assert!(env::var_os(key).is_none(), "unset {key} before sampling");
            }
            std::fs::create_dir(&args[6]).expect("fresh output directory under an existing parent");
            let path = |s: &str| {
                if cfg!(windows) && !s.to_lowercase().ends_with(".exe") {
                    format!("{s}.exe")
                } else {
                    s.to_owned()
                }
            };
            let status = Command::new(path(&args[2]))
                .args([
                    "run",
                    "--vm",
                    "--scheduler-no-timeout",
                    "benchmarks/cross-language/native-runtime/phase5/run.kujo",
                ])
                .arg(env::current_exe().unwrap())
                .args([&args[1], &path(&args[2]), &args[3], &path(&args[4]), &args[5], &args[6]])
                .arg(env::consts::OS)
                .arg(env::consts::ARCH)
                .status()
                .expect("Kujo driver");
            std::process::exit(status.code().unwrap_or(1));
        }
        _ => panic!("smoke|full|extended BASE BASE_REV CANDIDATE CANDIDATE_REV OUT"),
    }
}
