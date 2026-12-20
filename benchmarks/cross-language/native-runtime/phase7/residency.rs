//! Untimed child snapshots. Emit only numeric observations, never mapping
//! addresses, paths, process identities or diagnostic tool output.
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

const SOURCE: &str = "benchmarks/cross-language/native-runtime/phase7/stages.kujo";
type Counters = BTreeMap<&'static str, u64>;

#[cfg(target_os = "linux")]
pub(crate) fn counters(child: &Child) -> Counters {
    use std::fs;
    let dir = format!("/proc/{}", child.id());
    let mut out = Counters::new();
    let kib = |line: &str| {
        let mut fields = line.split_whitespace().skip(1);
        let n = fields.next()?.parse::<u64>().ok()?;
        (fields.next()? == "kB").then_some(n * 1024)
    };
    let status = fs::read_to_string(format!("{dir}/status")).expect("child status");
    for line in status.lines() {
        let key = match line.split_whitespace().next() {
            Some("VmRSS:") => "rss_bytes",
            Some("VmHWM:") => "peak_rss_bytes",
            Some("VmSize:") => "virtual_bytes",
            Some("VmStk:") => "main_stack_virtual_bytes",
            Some("RssAnon:") => "anonymous_rss_bytes",
            Some("RssFile:") => "file_rss_bytes",
            _ => continue,
        };
        if let Some(n) = kib(line) {
            out.insert(key, n);
        }
    }
    if let Ok(stat) = fs::read_to_string(format!("{dir}/stat")) {
        // The command in parentheses can contain spaces and ')' characters.
        if let Some((_, tail)) = stat.rsplit_once(')') {
            let fields: Vec<_> = tail.split_whitespace().collect(); // starts at field 3
            for (i, key) in [(7, "minor_faults"), (9, "major_faults")] {
                if let Some(n) = fields.get(i).and_then(|s| s.parse().ok()) {
                    out.insert(key, n);
                }
            }
        }
    }
    if let Ok(maps) = fs::read_to_string(format!("{dir}/smaps")) {
        let exe = fs::read_link(format!("{dir}/exe")).ok();
        let mut region = None;
        for line in maps.lines() {
            let mut fields = line.split_whitespace();
            let Some(label) = fields.next() else { continue };
            if label.contains('-') && !label.ends_with(':') {
                let exec = fields.next().is_some_and(|p| p.contains('x'));
                let name = fields.skip(3).collect::<Vec<_>>().join(" ");
                region = match name.as_str() {
                    "[heap]" => Some("brk_heap_rss_bytes"),
                    "[stack]" => Some("main_stack_rss_bytes"),
                    "" if exec => Some("anonymous_exec_rss_bytes"),
                    _ if exec && exe.as_deref() == Some(std::path::Path::new(&name)) => {
                        Some("main_text_rss_bytes")
                    }
                    _ if exec => Some("other_exec_rss_bytes"),
                    _ => None,
                };
                continue;
            }
            let key = match label {
                "Rss:" => {
                    if let Some(n) = kib(line) {
                        *out.entry("mapped_rss_bytes").or_default() += n;
                    }
                    let Some(key) = region else { continue };
                    key
                }
                "Private_Clean:" => "private_clean_bytes",
                "Private_Dirty:" => "private_dirty_bytes",
                "Shared_Clean:" => "shared_clean_bytes",
                "Shared_Dirty:" => "shared_dirty_bytes",
                "Pss:" => "pss_bytes",
                _ => continue,
            };
            if let Some(n) = kib(line) {
                *out.entry(key).or_default() += n;
            }
        }
    }
    out
}

#[cfg(target_os = "macos")]
pub(crate) fn counters(child: &Child) -> Counters {
    let mut out = Counters::new();
    let pid = child.id().to_string();
    let tool = |path: &str, args: &[&str]| {
        let output = Command::new(path).args(args).arg(&pid).output().ok()?;
        output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    };
    if let Some(ps) = tool("/bin/ps", &["-o", "rss=", "-p"]) {
        if let Ok(n) = ps.trim().parse::<u64>() {
            out.insert("rss_bytes", n * 1024);
        }
    }
    // vmmap display units can be rounded. Missing fields remain absent
    // when task inspection is restricted on a particular runner.
    fn size(s: &str) -> Option<u64> {
        let (v, factor) = match s.as_bytes().last()? {
            b'K' => (&s[..s.len() - 1], 1024.0),
            b'M' => (&s[..s.len() - 1], 1048576.0),
            b'G' => (&s[..s.len() - 1], 1073741824.0),
            _ => (s, 1.0),
        };
        Some((v.parse::<f64>().ok()? * factor).round() as u64)
    }
    if let Some(map) = tool("/usr/bin/vmmap", &["-wide", "-resident"]) {
        let addr = map
            .lines()
            .find_map(|l| l.strip_prefix("Load Address:"))
            .and_then(|s| u64::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok());
        for line in map.lines() {
            if line.starts_with("__TEXT ") {
                let start = line
                    .split_whitespace()
                    .nth(1)
                    .and_then(|span| span.split_once('-'))
                    .and_then(|(base, _)| u64::from_str_radix(base, 16).ok());
                if let Some(n) = line
                    .split_once('[')
                    .and_then(|(_, cols)| cols.split_whitespace().nth(1))
                    .and_then(size)
                {
                    if start.is_some() && start == addr {
                        out.insert("main_text_rss_bytes", n);
                    } else {
                        *out.entry("other_text_rss_bytes").or_default() += n;
                    }
                }
            }
            for (prefix, key) in [
                ("Physical footprint:", "footprint_bytes"),
                ("Physical footprint (peak):", "peak_footprint_bytes"),
            ] {
                if let Some(n) = line.strip_prefix(prefix).and_then(|s| size(s.trim())) {
                    out.insert(key, n);
                }
            }
            if let Some(s) = line.strip_prefix("Stack ") {
                let mut cols = s.split_whitespace();
                if let (Some(v), Some(rss)) =
                    (cols.next().and_then(size), cols.next().and_then(size))
                {
                    out.insert("stack_virtual_bytes", v);
                    out.insert("stack_rss_bytes", rss);
                }
            }
        }
    }
    if let Some(heap) = tool("/usr/bin/heap", &["-s"]) {
        if let Some((count, bytes)) = heap
            .lines()
            .filter_map(|l| l.strip_prefix("All zones: "))
            .find_map(|s| s.strip_suffix(" bytes)")?.split_once(" nodes ("))
        {
            if let (Ok(count), Ok(bytes)) = (count.parse(), bytes.parse()) {
                out.insert("heap_nodes", count);
                out.insert("heap_bytes", bytes);
            }
        }
    }
    out
}

#[cfg(windows)]
pub(crate) fn counters(child: &Child) -> Counters {
    use std::os::windows::io::AsRawHandle;
    // PROCESS_MEMORY_COUNTERS_EX, in the field order from psapi.h.
    #[repr(C)]
    #[derive(Default)]
    struct ProcessMemory {
        size: u32,
        page_faults: u32,
        peak: usize,
        working: usize,
        pool_quotas: [usize; 4],
        pagefile: usize,
        peak_pagefile: usize,
        private: usize,
    }
    #[link(name = "psapi")]
    extern "system" {
        fn GetProcessMemoryInfo(
            handle: *mut std::ffi::c_void,
            info: *mut ProcessMemory,
            size: u32,
        ) -> i32;
    }
    let size = std::mem::size_of::<ProcessMemory>() as u32;
    let mut c = ProcessMemory { size, ..Default::default() };
    // SAFETY: the child owns the handle for the duration of this synchronous
    // call. The initialized ABI-sized output buffer is exclusively borrowed.
    // GetProcessMemoryInfo retains neither the pointer nor the handle.
    let ok = unsafe { GetProcessMemoryInfo(child.as_raw_handle(), &mut c, size) };
    assert_ne!(ok, 0, "GetProcessMemoryInfo: {}", std::io::Error::last_os_error());
    Counters::from([
        ("rss_bytes", c.working as u64),
        ("peak_rss_bytes", c.peak as u64),
        ("private_commit_bytes", c.private as u64),
        ("peak_pagefile_bytes", c.peak_pagefile as u64),
        ("page_faults", u64::from(c.page_faults)),
    ])
}

fn main() {
    let bins: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(bins.len(), 2, "expected control and candidate executable paths");
    let expected = (0..16384).fold(17_i64, |x, i| (x * 31 + i) % 1_000_003);
    let mut rows = Vec::new();
    for (binary, slot, mode) in [
        ("control", 0, "vm"),
        ("candidate", 1, "auto-jit"),
        ("candidate", 1, "vm"),
        ("control", 0, "auto-jit"),
    ] {
        let mut child = Command::new(&bins[slot])
            .env_remove("DEBUG_JIT")
            .env_remove("DEBUG_JIT_IR")
            .env_remove("DEBUG_JIT_ASM")
            .env_remove("DEBUG_VM")
            .env_remove("DISABLE_FUNCTION_JIT")
            .env_remove("DISABLE_JIT")
            .args(["run", "--scheduler-no-timeout", &format!("--{mode}"), SOURCE])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("launch staged probe");
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let mut input = child.stdin.take().unwrap();
        for calls in [0, 1, 2, 10, 100, 1000] {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let checksum = calls * expected;
            assert_eq!(line.trim(), format!("{calls} {checksum}"), "{binary} {mode}");
            let counters = counters(&child);
            assert!(counters.get("rss_bytes").is_some_and(|&n| n > 0), "missing process RSS");
            let fields =
                counters.iter().map(|(k, v)| format!(r#""{k}":{v}"#)).collect::<Vec<_>>().join(",");
            rows.push(format!(r#"{{"binary":"{binary}","mode":"{mode}","calls":{calls},"checksum":{checksum},{fields}}}"#));
            writeln!(input, "continue").unwrap();
        }
        drop(input);
        assert_eq!(reader.read_line(&mut String::new()).unwrap(), 0, "unexpected trailing output");
        assert!(child.wait().unwrap().success());
    }
    println!(
        r#"{{"schema":"kujo-phase7-residency/v1","os":"{}","arch":"{}","rows":[{}]}}"#,
        std::env::consts::OS,
        std::env::consts::ARCH,
        rows.join(",")
    );
}
