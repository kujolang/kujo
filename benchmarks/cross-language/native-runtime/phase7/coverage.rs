// Independent diagnostic children. Never use their durations for performance claims.
use std::env;
use std::path::Path;
use std::process::Command;

const PROBE: &str = "benchmarks/cross-language/native-runtime/phase5/probe.kujo";

// Mirror phase5/corpus.kujo extended. The campaign verifier also checks each
// invocation count and checksum against the campaign configuration.
type Case = (&'static str, &'static str, u32, u32, usize, u64, &'static str);
const CASES: [Case; 10] = [
    ("fib", "fib", 25, 17, 6, 75025, "precompiled_recursion"),
    ("lucas", "lucas", 24, 17, 6, 103682, "precompiled_recursion"),
    ("tree", "tree", 15, 17, 6, 1294336, "precompiled_recursion"),
    ("fixed8", "eight", 80000, 17, 6, 2610400548, "precompiled_array"),
    ("strided7", "seven", 80000, 17, 6, 5236226954, "precompiled_array"),
    ("dynamic", "scatter", 16384, 127, 100, 139191394, "vm_grouped"),
    ("arithmetic", "arithmetic", 1000000, 17, 6, 8082, "precompiled_affine"),
    ("calls", "calls", 80000, 17, 6, 61451, "precompiled_affine"),
    ("invoice", "invoice", 8192, 29, 6, 369097215, "vm_borrowed"),
    ("short", "calls", 512, 17, 1000, 53299, "precompiled_affine"),
];

fn digest(path: &Path) -> String {
    #[cfg(target_os = "linux")]
    let out = Command::new("sha256sum").arg(path).output();
    #[cfg(target_os = "macos")]
    let out = Command::new("shasum").args(["-a", "256"]).arg(path).output();
    #[cfg(windows)]
    let out = Command::new("certutil.exe").arg("-hashfile").arg(path).arg("SHA256").output();
    let out = out.expect("start platform SHA-256 tool");
    assert!(out.status.success(), "failed to hash input");
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .find(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .expect("missing digest")
        .to_ascii_lowercase()
}

fn checked(stdout: &str, count: usize, checksum: u64) -> bool {
    let mut lines = stdout.lines();
    for pass in 0..count {
        let Some(line) = lines.next() else { return false };
        let mut fields = line.split_whitespace();
        if fields.next().and_then(|s| s.parse::<usize>().ok()) != Some(pass)
            || fields.next().and_then(|s| s.parse::<u64>().ok()) != Some(checksum)
            || !matches!(fields.next().and_then(|s| s.parse::<u64>().ok()), Some(1..))
            || fields.next().is_some()
        {
            return false;
        }
    }
    lines.next().is_none()
}

fn executions(trace: &str, path: &str, function: &str) -> usize {
    let prefix = match path {
        "precompiled_recursion" => "JIT: executed precompiled private recursion",
        "precompiled_affine" => "JIT: executed precompiled affine",
        "precompiled_array" => "JIT: executed precompiled array",
        "vm_grouped" => "VM: fused typed grouped reduction",
        "vm_borrowed" => "VM: borrowed reduction",
        _ => unreachable!(),
    };
    let marker = format!("{prefix} for Some(\"{function}\")");
    trace.lines().filter(|line| *line == marker).count()
}

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    assert_eq!(args.len(), 2, "expected candidate executable and extended results directory");
    let bin = Path::new(&args[0]);
    let results = Path::new(&args[1]);
    let executable = digest(bin);
    let source = digest(Path::new(PROBE));
    let mut cases = vec![];
    let mut verified = true;
    let mut backend_free = true;
    let mut backend_activations = 0;
    for (name, function, size, seed, invocations, checksum, path) in CASES {
        let fixture = match name {
            "dynamic" | "invoice" => results.join(format!("{name}.json")),
            _ => "none".into(),
        };
        let output = Command::new(bin)
            .env_remove("DISABLE_JIT")
            .env_remove("DISABLE_FUNCTION_JIT")
            .env_remove("DEBUG_VM")
            .env_remove("DEBUG_JIT_IR")
            .env_remove("DEBUG_JIT_ASM")
            .env("DEBUG_JIT", "1")
            .args(["run", "--scheduler-no-timeout", PROBE, function])
            .arg(size.to_string())
            .arg(seed.to_string())
            .arg(invocations.to_string())
            .arg(fixture)
            .output()
            .expect("launch diagnostic child");
        let output_verified = output.status.success()
            && checked(&String::from_utf8_lossy(&output.stdout), invocations, checksum);
        let trace = String::from_utf8_lossy(&output.stderr);
        let executions = executions(&trace, path, function);
        let mut activations = 0;
        let mut attempts = 0u64;
        for line in trace.lines() {
            if let Some(summary) = line.strip_prefix("JIT: automatic attempts=") {
                activations += 1;
                attempts += summary.split_whitespace().next().unwrap().parse::<u64>().unwrap();
            }
        }
        let failures = trace.matches("Failed to initialize JIT compiler").count();
        let emissions = trace.lines().filter(|s| s.starts_with("JIT: emitted ")).count();
        let ok = output_verified && executions == invocations;
        verified &= ok;
        backend_activations += activations;
        backend_free &= activations == 0 && failures == 0 && emissions == 0;
        cases.push(format!(
            r#""{name}":{{"path":"{path}","invocations":{invocations},"executions":{executions},"checksum":{checksum},"output_verified":{output_verified},"backend_activations":{activations},"compile_attempts":{attempts},"initialization_failures":{failures},"emissions":{emissions},"verified":{ok}}}"#
        ));
    }
    assert_eq!(executable, digest(bin));
    assert_eq!(source, digest(Path::new(PROBE)));
    println!(
        r#"{{"schema":"kujo-phase7-coverage/v1","executable":"{executable}","source":"{source}","verified":{verified},"backend_free":{backend_free},"backend_activations":{backend_activations},"cases":{{{}}}}}"#,
        cases.join(",")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_decline_and_unrelated_entries_are_not_success() {
        let trace = "JIT: Selected function 'calls' (precompiled affine, VM fallback)\n\
                     JIT: affine declined for Some(\"calls\")\n\
                     JIT: executed precompiled affine for Some(\"other\")\n\
                     JIT: executed precompiled array for Some(\"calls\")\n";
        assert_eq!(executions(trace, "precompiled_affine", "calls"), 0);
        assert_eq!(executions(trace, "precompiled_affine", "other"), 1);
        assert_eq!(executions(trace, "precompiled_array", "calls"), 1);
        assert_eq!(
            executions(
                "VM: borrowed reduction for Some(\"invoice\")\r\n",
                "vm_borrowed",
                "invoice"
            ),
            1
        );
    }

    #[test]
    fn require_exact_invocation_sequence_and_checksum() {
        assert!(checked("0 31 4\r\n1 31 3\r\n", 2, 31));
        for rows in [
            "0 31 4",
            "0 31 4\n1 32 3",
            "0 31 4\n0 31 3",
            "0 31 4\n1 31 0",
            "0 31 4\n1 31 3\n2 31 4",
        ] {
            assert!(!checked(rows, 2, 31));
        }
    }
}
