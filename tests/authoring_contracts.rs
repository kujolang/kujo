use std::process::{Command, Output};

fn run(source: &str, flags: &[&str]) -> Output {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("main.kujo");
    std::fs::write(&path, source).unwrap();
    std::fs::write(dir.path().join("helper.kujo"), "export func value() { return 42 }").unwrap();
    Command::new(env!("CARGO_BIN_EXE_kujo")).arg("run").args(flags).arg(path).output().unwrap()
}

fn check(source: &str, typed: bool, expected: &str) {
    for backend in ["--vm", "--safe-backend", "--interpreter"] {
        let mut flags = vec![backend];
        if typed {
            flags.push("--typed-builtins");
        }
        let out = run(source, &flags);
        assert!(out.status.success(), "{flags:?}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), expected, "{flags:?}");
    }
}

#[test]
fn contextual_from_supports_imports_bindings_and_reassignment() {
    check(
        r#"
        from helper import value
        mut from := 1
        from += 2
        func read(from) { return from }
        let [from_edge, to] := [from, value()]
        for edge in [[from_edge, to]] {
            let from := edge[0]
            print(to_json([read(from), edge[1]]))
        }
    "#,
        false,
        "[3,42]",
    );
    check("let [from, to] := [1, 2] print(from + to)", true, "3");
}

#[test]
fn reserved_binding_is_reported_without_a_brace_cascade() {
    let out = run("for edge in [[1,2]] { let while := edge[0] }", &[]);
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("Cannot bind reserved keyword 'while'"), "{stderr}");
    assert_eq!(stderr.matches("KUJOPARSE001").count(), 1, "{stderr}");
}

#[test]
fn numeric_results_are_opt_in_and_exact_for_ints() {
    let source = r#"print(to_json([min(2,3), max(2,3), min(2,3.5), max(3.5,4), pow(2,3)]))"#;
    check(source, false, "[2.0,3.0,2.0,4.0,8.0]");
    check(source, true, "[2,3,2.0,4.0,8.0]");
    check(
        r#"
        let small := min(9007199254740993, 9007199254740994)
        let big := max(9223372036854775806, 9223372036854775807)
        let rows := [[1],[2]]
        let hits := vec_top_k([1], rows, min(10,len(rows)))
        print(to_json([small,big,len(hits)]))
    "#,
        true,
        "[9007199254740993,9223372036854775807,2]",
    );
}

#[test]
fn membership_preserves_legacy_values_and_supports_boolean_negation() {
    let source = r#"
        let obj := {"key": null, "0": 2}
        print(to_json([has_key(obj,"key"),has_key(obj,"missing"),has_key(obj,0),
            contains("abc","a"),contains("abc","z"),contains([1],1),contains(obj,"key"),
            starts_with("abc","a"),ends_with("abc","z")]))
    "#;
    check(source, false, "[1,0,1,1,0,true,true,true,false]");
    check(source, true, "[true,false,true,true,false,true,true,true,false]");
    check(r#"print(to_json([!has_key({}, "key"),!contains("x","y")]))"#, true, "[true,true]");
}

#[test]
fn vector_error_reports_a_unique_direct_call_and_keeps_the_envelope() {
    for backend in ["--vm", "--interpreter"] {
        let out = run(
            "# vec_top_k(ignored)\nprint(vec_top_k([1], [[1]], 1.5))",
            &[backend, "--typed-builtins", "--json-runtime-diagnostics"],
        );
        assert_eq!(out.status.code(), Some(4));
        let payload: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(payload["exit_code"], 4);
        let diag = &payload["diagnostic"];
        assert_eq!(diag["line"], 2, "{diag}");
        assert_eq!(diag["column"], 7, "{diag}");
        let message = diag["message"].as_str().unwrap();
        assert!(message.contains("argument 3") && message.contains("float (1.5)"), "{message}");
        let out = run("vec_top_k([1], [[1]], 1)\nvec_top_k([1], [[1]], -1)", &[backend]);
        assert_eq!(out.status.code(), Some(4));
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("0:0") && err.contains("int (-1)"), "{err}");
    }
}

#[test]
fn malformed_from_imports_still_fail() {
    for source in ["from src..util import value", "from helper nope"] {
        let out = run(source, &[]);
        assert_eq!(out.status.code(), Some(3));
        assert!(String::from_utf8_lossy(&out.stderr).contains("from-import"));
    }
    check("func from(x) { return x } print(from(5))", false, "5");
}

#[test]
fn typed_division_changes_only_with_the_flag() {
    let source = "print(to_json([min(5,6)/2, max(5,6)/2]))";
    check(source, false, "[2.5,3.0]");
    check(source, true, "[2,3]");
}
