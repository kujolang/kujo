#![cfg(feature = "runtime-jit")]

use std::process::Command;

#[test]
fn proven_integer_loops_preserve_error_exits_and_dynamic_backedges() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("integer_loops.kujo");
    std::fs::write(
        &file,
        r#"
        func hash_loop() {
            mut acc := -17
            mut i := 0
            while i < 300 {
                acc = (acc * 31 - i) % 1000003
                i += 1
            }
            return acc
        }
        func nested() {
            mut i := 0
            mut acc := 0
            while i < 15 {
                mut j := 0
                while j < 8 {
                    j += 1
                    if j == 2 { continue }
                    if i == 13 { break }
                    acc = acc + i * j
                }
                i += 1
            }
            return acc
        }
        func mixed(flag) {
            mut total := 0
            mut i := 0
            while i < 6 {
                if flag { total = total + 0.25 }
                total += i
                i += 1
            }
            return total
        }
        func failing(limit) {
            mut acc := 1
            mut i := 0
            while i < limit { acc = acc * 2 i += 1 }
            return acc
        }
        func zero_divisor() {
            mut i := 3
            mut x := 100
            while i >= 0 { x = x / i i -= 1 }
            return x
        }
        mut i := 0
        while i < 110 {
            assert_equal(mixed(false), 15)
            assert_equal(failing(4), 16)
            i += 1
        }
        print(hash_loop())
        print(nested())
        print(mixed(true))
        mut caught := 0
        try { failing(64) } except e { caught += 1 }
        try { zero_divisor() } except e { caught += 1 }
        print(caught)
        print(failing(5))
    "#,
    )
    .unwrap();
    for mode in [None, Some("--interpreter"), Some("--jit")] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.arg("run").arg(&file);
        if let Some(flag) = mode {
            command.arg(flag);
        }
        if mode == Some("--jit") {
            command.env("DEBUG_JIT", "1");
        }
        let output = command.output().unwrap();
        let diagnostic = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{mode:?}: {diagnostic}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).lines().collect::<Vec<_>>(),
            ["-753652", "3128", "16.5", "2", "32"],
            "{mode:?}: {diagnostic}"
        );
        if mode == Some("--jit") {
            assert!(
                diagnostic.lines().any(|line| line
                    .strip_prefix("JIT: 'hash_loop' proven integer sites: ")
                    .and_then(|count| count.parse::<usize>().ok())
                    .is_some_and(|count| count > 0)),
                "{diagnostic}"
            );
            assert!(
                diagnostic.contains("Successfully compiled function 'hash_loop'"),
                "{diagnostic}"
            );
        }
    }
}
#[test]
fn integer_loop_guard_rechecks_arguments_at_the_same_call_site() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("guard.kujo");
    std::fs::write(
        &script,
        r#"
func accumulate(n, x) {
    mut i := 0
    mut total := x
    while i < n {
        total = total + i
        i += 1
    }
    return total
}
mut failures := 0
for v in [4, 0.5, true, 3, null, 1.25, 7, [8], 9] {
    try { print(accumulate(5, v)) } except e { failures += 1 }
}
print(failures)
"#,
    )
    .unwrap();
    for mode in ["vm", "jit", "interpreter"] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kujo"));
        cmd.arg("run").env("DEBUG_JIT", "1");
        if mode != "vm" {
            cmd.arg(format!("--{mode}"));
        }
        let out = cmd.arg(&script).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{mode}: {err}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).lines().collect::<Vec<_>>(),
            ["14", "10.5", "13", "11.25", "17", "19", "3"],
            "{mode}: {err}"
        );
        if mode == "jit" {
            assert!(err.contains("guarded integer loop for accumulate"), "{err}");
        }
    }
}

#[test]
fn moving_an_input_into_the_first_local_preserves_loop_specialization() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("move.kujo");
    std::fs::write(
        &file,
        r#"
        func reduce(n, input) {
            mut carry := input
            mut i := 0
            while i < n { carry = (carry * 7 + i) % 101 i += 1 }
            return carry
        }
        print(reduce(35, 12))
        print(reduce(0, 2.5))
        print(reduce(35, -12))
    "#,
    )
    .unwrap();
    let run = |mode: &str| {
        Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", mode])
            .arg(&file)
            .env("DEBUG_JIT", "1")
            .output()
            .unwrap()
    };
    let reference = run("--interpreter");
    let native = run("--jit");
    let trace = String::from_utf8_lossy(&native.stderr);
    assert!(reference.status.success() && native.status.success(), "{trace}");
    assert_eq!(reference.stdout, native.stdout);
    assert!(trace.contains("ReleaseDeadLocal"), "{trace}");
    assert!(trace.contains("guarded integer loop for reduce"), "{trace}");
}
