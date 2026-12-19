#![cfg(feature = "runtime-jit")]
use std::process::Command;

fn check(source: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("guard.kujo");
    std::fs::write(&program, source).unwrap();
    let run = |flag: &str, trace: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kujo"));
        cmd.args(["run", "--scheduler-no-timeout", flag])
            .arg(&program)
            .env_remove("DISABLE_JIT")
            .env_remove("DISABLE_FUNCTION_JIT")
            .env_remove("DEBUG_JIT");
        if trace {
            cmd.env("DEBUG_JIT", "1");
        }
        cmd.output().unwrap()
    };
    let vm = run("--vm", false);
    let auto = run("--auto-jit", false);
    assert!(vm.status.success(), "{}", String::from_utf8_lossy(&vm.stderr));
    assert_eq!(vm.status.code(), auto.status.code(), "{}", String::from_utf8_lossy(&auto.stderr));
    assert_eq!(vm.stdout, auto.stdout);
    assert_eq!(vm.stderr, auto.stderr);
    let trace = run("--auto-jit", true);
    assert_eq!(vm.stdout, trace.stdout);
    assert!(trace.status.success());
    String::from_utf8(trace.stderr).unwrap()
}

#[test]
fn private_branch_has_one_worker_and_no_generic_entry() {
    let trace = check(
        r#"
        func paths(n) { if n <= 1 { return 3 } return paths(n-2) + paths(n-1) }
        print(paths(19))
        print(paths(12))
        print(paths(-9))
        print(paths(0.75))
        try { print(paths(490)) } except e { print("depth") }
        print(paths(7))
    "#,
    );
    assert_eq!(trace.matches("function 'paths' (private recursion").count(), 1, "{trace}");
    assert!(!trace.contains("Compiled 'paths' with direct-arg"), "{trace}");
    assert!(trace.contains("private recursion declined"), "{trace}");
}

#[test]
fn overflow_restarts_unchanged_and_effects_never_enter_private_code() {
    let trace = check(
        r#"
        mut visits := 0
        func effect(n) { visits += 1 if n < 1 { return 1 } return effect(n-1) }
        func scale(n) { if n < 2 { return 1 } return n * scale(n-1) }
        mut i := 0
        while i < 350 { scale(9) effect(7) i += 1 }
        try { print(scale(21)) } except e { print("overflow") }
        print(scale(7))
        print(visits)
    "#,
    );
    assert!(trace.contains("function 'scale' (private recursion"), "{trace}");
    assert!(!trace.contains("function 'effect' (private recursion"), "{trace}");
    assert!(trace.contains("private recursion declined"), "{trace}");
}

#[test]
fn checked_local_pairs_preserve_both_comparison_arms_and_failure_order() {
    check(
        r#"
        func edges(x, y) {
            print(x < y) print(x <= y) print(x > y) print(x >= y)
            try { print(x*y+x) } except e { print("product") }
            try { print(x/y) } except e { print("division") }
            try { print(x%y) } except e { print("remainder") }
            try { print(x-y) } except e { print("subtract") }
        }
        edges(-9223372036854775807-1,-1)
        edges(9223372036854775807,2)
        edges(-31,7) edges(3,0) edges(2.5,4)
    "#,
    );
}

#[test]
fn second_argument_is_passed_to_both_arms_and_guarded() {
    let trace = check(
        r#"
        func split(n, x) { if n < 1 { return x } return split(n-1,x+2) + split(n-1,x-1) }
        print(split(13,3))
        print(split(4,-2))
        print(split(3,0.75))
        try { print(split(1,9223372036854775807)) } except e { print("range") }
        print(split(2,2))
    "#,
    );
    assert!(trace.contains("function 'split' (private recursion"), "{trace}");
    assert!(trace.contains("private recursion declined"), "{trace}");
}

#[test]
fn literal_returns_share_only_disjoint_guards_and_depth_stays_logical() {
    let trace = check(
        r#"
        func branch(n) {
            if n == 1 { return 7 }
            if n == 0 { return 3 }
            return branch(n-2) + branch(n-1)
        }
        print(branch(19))
        print(branch(1))
        print(branch(0))
        print(branch(3))
        try { print(branch(-2)) } except e { print("depth") }
        print(branch(6))
    "#,
    );
    assert!(trace.contains("function 'branch' (private recursion"), "{trace}");
    assert!(trace.contains("private recursion declined"), "{trace}");
}

#[test]
fn explicit_negation_stays_on_the_general_path() {
    let trace = check(
        r#"
        func branch(n) {
            if n == -1 { return 7 }
            if n == 0 { return -3 }
            return branch(n-2) + branch(n-1)
        }
        print(branch(19))
        print(branch(-1))
        print(branch(0))
        print(branch(3))
        try { print(branch(-2)) } except e { print("depth") }
        print(branch(6))
    "#,
    );
    assert!(!trace.contains("function 'branch' (private recursion"), "{trace}");
    assert!(!trace.contains("private recursion declined"), "{trace}");
}
