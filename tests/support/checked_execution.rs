use std::path::Path;

#[track_caller]
pub fn verify(metrics: &Path, stderr: &str, outcome: &str, debug: bool, names: &[&str]) {
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(metrics).unwrap()).unwrap();
    assert_eq!(report["outcome"], outcome, "{stderr}");
    let counters = &report["counters"];
    assert!(counters["vm_entries"].as_u64().unwrap() > 0, "{counters}");
    for key in ["jit_compile_entries", "jit_native_boundary_entries", "jit_native_function_entries"]
    {
        assert_eq!(counters[key], 0, "{key}: {counters}");
    }

    let diagnostic = "Kujo: --jit uses checked execution with bytecode fallback";
    assert_eq!(
        stderr.lines().filter(|line| *line == diagnostic).count(),
        usize::from(debug),
        "{stderr}"
    );
    for trace in ["Executing compiled loop", "Successfully compiled function", "jit_call_function:"]
    {
        assert!(!stderr.contains(trace), "{stderr}");
    }
    for name in names {
        let prefix = format!("Kujo: checked dispatch {name} (");
        let calls = stderr.lines().find_map(|line| {
            line.strip_prefix(&prefix)?.strip_suffix(" calls)")?.parse::<u64>().ok()
        });
        assert!(calls.is_some_and(|count| count > 0), "missing checked calls to {name}: {stderr}");
    }
}
