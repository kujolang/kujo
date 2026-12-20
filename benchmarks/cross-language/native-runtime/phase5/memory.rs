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
        use std::os::windows::io::AsRawHandle;
        working_set(child.as_raw_handle()).1
    }
}

#[cfg(windows)]
pub(crate) fn working_set(handle: std::os::windows::io::RawHandle) -> (u64, u64) {
    // PROCESS_MEMORY_COUNTERS from psapi.h. DWORD fields precede eight SIZE_Ts.
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32,
        page_faults: u32,
        peak: usize,
        current: usize,
        other_sizes: [usize; 6],
    }
    #[link(name = "psapi")]
    extern "system" {
        fn GetProcessMemoryInfo(
            process: *mut std::ffi::c_void,
            counters: *mut Counters,
            size: u32,
        ) -> i32;
    }
    let mut c = Counters { size: std::mem::size_of::<Counters>() as u32, ..Counters::default() };
    let size = c.size;
    // SAFETY: both callers own a live child process handle through this call.
    // c is an initialized uniquely borrowed ABI-sized struct. The API does
    // not retain its pointer or close the process handle.
    let ok = unsafe { GetProcessMemoryInfo(handle, &mut c, size) };
    assert_ne!(ok, 0, "GetProcessMemoryInfo: {}", std::io::Error::last_os_error());
    (c.peak as u64, c.current as u64)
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
