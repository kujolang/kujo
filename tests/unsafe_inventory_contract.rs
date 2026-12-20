use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be valid")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("kujo_unsafe_inventory_{prefix}_{nanos}"));
    fs::create_dir_all(&path).expect("failed to create temp directory");
    path
}

fn inventory_shell() -> Command {
    // On Windows, System32/bash.exe is a WSL launcher, even on hosts
    // with no distributions. Git Bash accepts the native output paths.
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("ProgramFiles") {
        let git = PathBuf::from(root).join("Git");
        let shell = git.join("bin/bash.exe");
        if shell.is_file() {
            let mut cmd = Command::new(shell);
            let path = std::env::var_os("PATH").unwrap_or_default();
            let tools = std::iter::once(git.join("usr/bin")).chain(std::env::split_paths(&path));
            cmd.env("PATH", std::env::join_paths(tools).expect("Git tools PATH"));
            return cmd;
        }
    }
    Command::new("bash")
}

fn script_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scripts").join("generate_unsafe_inventory.sh")
}

#[test]
fn unsafe_inventory_script_generates_expected_artifacts() {
    let dir = unique_temp_dir("success");
    let output_md = dir.join("unsafe_inventory.md");
    let output_csv = dir.join("unsafe_inventory.csv");

    let output = inventory_shell()
        .arg(script_path())
        .arg("--output-md")
        .arg(&output_md)
        .arg("--output-csv")
        .arg(&output_csv)
        .arg("--strict")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("failed to execute unsafe inventory script");

    assert!(
        output.status.success(),
        "unsafe inventory script should succeed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let markdown = fs::read_to_string(&output_md).expect("unsafe inventory markdown should exist");
    assert!(markdown.contains("# Unsafe Inventory"));
    assert!(markdown.contains("| Path | Line | Kind | Classification | Text |"));
    assert!(markdown.contains("src/jit.rs"));
    assert!(markdown.contains("jit_executable"));

    let csv = fs::read_to_string(&output_csv).expect("unsafe inventory csv should exist");
    assert!(csv.contains("path,line,kind,classification,text"));
    assert!(csv.contains("\"src/jit.rs\""));
    assert!(csv.contains("\"executable\""));
    assert!(csv.contains("\"non_executable\""));
}

#[test]
fn unsafe_inventory_script_is_deterministic_for_repo_scan() {
    let dir = unique_temp_dir("determinism");
    let output_md_a = dir.join("unsafe_inventory_a.md");
    let output_csv_a = dir.join("unsafe_inventory_a.csv");
    let output_md_b = dir.join("unsafe_inventory_b.md");
    let output_csv_b = dir.join("unsafe_inventory_b.csv");

    let run_once = |output_md: &PathBuf, output_csv: &PathBuf| {
        let output = inventory_shell()
            .arg(script_path())
            .arg("--output-md")
            .arg(output_md)
            .arg("--output-csv")
            .arg(output_csv)
            .arg("--strict")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("failed to execute unsafe inventory script");

        assert!(
            output.status.success(),
            "unsafe inventory script should succeed: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    };

    run_once(&output_md_a, &output_csv_a);
    run_once(&output_md_b, &output_csv_b);

    let markdown_a = fs::read_to_string(&output_md_a).expect("first markdown output should exist");
    let markdown_b = fs::read_to_string(&output_md_b).expect("second markdown output should exist");
    assert_eq!(markdown_a, markdown_b);

    let csv_a = fs::read_to_string(&output_csv_a).expect("first csv output should exist");
    let csv_b = fs::read_to_string(&output_csv_b).expect("second csv output should exist");
    assert_eq!(csv_a, csv_b);
}

#[test]
fn unsafe_inventory_enforces_current_executable_budget() {
    let dir = unique_temp_dir("budget");
    let output_md = dir.join("unsafe_inventory_budget.md");
    let output_csv = dir.join("unsafe_inventory_budget.csv");

    let output = inventory_shell()
        .arg(script_path())
        .arg("--output-md")
        .arg(&output_md)
        .arg("--output-csv")
        .arg(&output_csv)
        .arg("--strict")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("failed to execute unsafe inventory script");

    assert!(
        output.status.success(),
        "unsafe inventory script should succeed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let markdown = fs::read_to_string(&output_md).expect("unsafe inventory markdown should exist");
    let executable_line = markdown
        .lines()
        .find(|line| line.starts_with("- Executable matches:"))
        .expect("summary should contain executable matches");
    let executable_count: usize = executable_line
        .split(':')
        .nth(1)
        .expect("executable summary should contain value")
        .trim()
        .parse()
        .expect("executable summary value should be numeric");

    // The web-data addition adds five reviewed FFI sites: Windows/macOS/Linux
    // no-replace rename (owned NUL-terminated path buffers remain alive), zero initialization of
    // libc::rusage (integer POD fields), and getrusage into that initialized
    // writable struct. Platform branches are counted separately by the scanner.
    // Native package ownership/lock checks add two reviewed geteuid calls.
    // These take no pointers or arguments and have no memory preconditions.
    // Routed HTTP graceful shutdown adds one reviewed libc::signal registration,
    // and its integration test adds one reviewed libc::kill call against its
    // owned live child process.
    // Windows opt-in lifetime ownership adds four reviewed job API sites:
    // fresh non-inheritable handle creation, typed limits, current-process
    // assignment, and error-path owned-handle close. Three test-only sites
    // retain, wait for and clean up owned fixture processes.
    // Merged regional JIT execution adds two reviewed local-slot helpers:
    // VM-owned context/vector pointers remain live for the synchronous call;
    // null/negative/out-of-range slots reject, get/get_mut bound access, and
    // only Int/Bool scalars are read or updated without resizing the vector.
    // Per-command Windows ownership adds twelve reviewed sites: fresh job,
    // snapshot and thread handles are checked before single OwnedHandle adoption;
    // job limits and THREADENTRY32 use live, correctly sized buffers; assignment
    // precedes resuming the owned suspended child's initial thread. Termination
    // uses the retained job handle. One test site waits on an owned descendant
    // process handle. No raw handle is inherited or adopted more than once.
    // Performance-era review is recorded in
    // benchmarks/langarena/UNSAFE_CONTRACT_REVIEW_2026_10_31.md: +100 JIT sites,
    // +15 VM bridge/test sites and +55 integration instrumentation sites.
    // Scope/metadata lifetimes, callback restoration and owned root identities
    // were reviewed; allocator accounting was made non-panicking on overflow.
    // Counts include declarations and test blocks, not just production operations.
    // The isolated VM code-owner candidate adds six reviewed sites: two JIT
    // declaration/free sites, one VM destruction call and three macOS mapping
    // test sites. See benchmarks/langarena/VM_MEMORY_CANDIDATE_2026_11_03.md for ownership,
    // pointer invalidation and OS send-right obligations; public compiler
    // destruction remains unchanged. Candidate platform acceptance is pending.
    // The optional Linux renderer adds 19 sites. Only a sealed, embedded
    // image is loaded, and it stays live while its entry points are used.
    // Synchronous callbacks copy borrowed slices before return. Images
    // have a single owner, are shared behind a mutex and are freed by the
    // allocating library. The remaining site converts an owned byte vector
    // immediately after SIMD validation of the entire unchanged buffer.
    // Guarded sequence length adds a JIT entry and two VM sites for exclusive
    // environment access. The arithmetic test invokes one live compiled function.
    // Four snapshot ACL sites cover LocalFree of the owned descriptor,
    // conversion of the NUL-terminated owner-rights policy, querying the
    // retained staging handle, and validating its descriptor-owned ACL.
    // Preserve exact total and module counts so new FFI requires explicit review.
    // Phase XII adds one test-only VirtualQuery in src/vm.rs. It reads a
    // mapping into an exclusive, sized output region without dereferencing
    // a retired entry. Keep all 318 prior sites independently accounted for.
    assert_eq!(
        executable_count, 319,
        "executable unsafe budget changed: expected 319, got {executable_count}"
    );

    let csv = fs::read_to_string(&output_csv).expect("unsafe inventory csv should exist");
    let queries = csv
        .lines()
        .filter(|line| {
            line.contains("\"src/vm.rs\"")
                && line.contains("\"executable\"")
                && line.contains("VirtualQuery(")
        })
        .count();
    assert_eq!(queries, 1, "review Windows mapping inspection changes");
    assert_eq!(executable_count - queries, 318);
    let platform_executable_count = csv
        .lines()
        .skip(1)
        .filter(|line| {
            line.contains("\"src/interpreter/native_functions/platform.rs\"")
                && line.contains("\"executable\"")
        })
        .count();
    assert_eq!(platform_executable_count, 2, "review any new native-platform FFI site");
    let web_data_executable_count = csv
        .lines()
        .skip(1)
        .filter(|line| {
            line.contains("\"src/interpreter/native_functions/web_data.rs\"")
                && line.contains("\"executable\"")
        })
        .count();
    assert_eq!(web_data_executable_count, 5, "review any new web-data FFI site");
    // Fence confined publication adds exactly six Windows sites: the NT ABI
    // declaration, status conversion, synchronous relative open, owned-handle
    // adoption, aligned rename buffer, and handle-based temporary deletion.
    // Keep both total and module counts exact; every future FFI change needs review.
    let confined_write_count = csv
        .lines()
        .skip(1)
        .filter(|line| {
            line.contains("\"src/interpreter/native_functions/confined_write_windows.rs\"")
                && line.contains("\"executable\"")
        })
        .count();
    assert_eq!(confined_write_count, 10, "review any new confined-write FFI site");
    for (path, expected) in [
        // Embedded Linux runtime entry, page handling and dynamic loader diagnostics.
        ("src/runtime_image.rs", 7),
        ("src/runtime_limits.rs", 1),
        ("src/interpreter/native_functions/media.rs", 10),
        ("src/interpreter/native_functions/pdf/bridge.rs", 9),
        // Search uses Windows platform calls, initialized spool copies,
        // feature-checked SIMD loads and opt-in queued Linux reads.
        ("src/search/command.rs", 3),
        ("src/search/presentation.rs", 1),
        ("src/search/probe.rs", 3),
        ("src/search/worker_eof.rs", 1),
        ("src/process_lifetime.rs", 4),
        ("src/interpreter/native_functions/process_job_windows.rs", 12),
        ("tests/process_lifetime_contracts.rs", 4),
        ("src/vm.rs", 22),
        ("tests/bytecode_call_profile.rs", 8),
        ("tests/jit_boolean_returns.rs", 1),
        ("tests/jit_checked_arithmetic.rs", 4),
        ("tests/jit_global_assignment.rs", 1),
        ("tests/jit_immediate_values.rs", 1),
        ("tests/jit_short_circuit.rs", 2),
        ("tests/json_serialization_profile.rs", 8),
        ("tests/native_call_transfer.rs", 13),
        ("tests/native_read_allocation.rs", 9),
        ("tests/scalar_append_allocation.rs", 9),
    ] {
        let count = csv
            .lines()
            .skip(1)
            .filter(|line| line.contains(&format!("\"{path}\"")) && line.contains("\"executable\""))
            .count();
        assert_eq!(count, expected, "review any new boundary in {path}");
    }
    let jit_executable_count = csv
        .lines()
        .skip(1)
        .filter(|line| line.contains("\"src/jit.rs\"") && line.contains("\"executable\""))
        .count();

    assert_eq!(
        jit_executable_count, 150,
        "jit executable unsafe budget changed: expected 150, got {jit_executable_count}"
    );
}
