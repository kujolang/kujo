use std::process::{Command, Output};
fn execute(code: &str, backend: &str, flags: &[&str]) -> Output {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("example.kujo"), code).unwrap();
    std::fs::write(dir.path().join("helper.kujo"), "export func append(x) { print(x) }").unwrap();
    std::fs::write(dir.path().join("records"), "{\"id\":1}\r\n{\"id\":2}\r\n").unwrap();
    Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(dir.path())
        .args(["run", backend])
        .args(flags)
        .arg("example.kujo")
        .output()
        .unwrap()
}
fn verify(code: &str, want: &str) {
    for backend in ["--vm", "--interpreter", "--safe-backend"] {
        let o = execute(code, backend, &[]);
        assert!(o.status.success(), "{backend}: {}", String::from_utf8_lossy(&o.stderr));
        let got: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(got, serde_json::from_str::<serde_json::Value>(want).unwrap(), "{backend}");
    }
}
#[test]
fn comprehensions_are_scoped_and_capture_once() {
    verify(
        r#"
 let x := 20
 let factor := 3
 let a := [x * factor for x in [1,2,3] if x > 1 && x < 4]
 let b := {str(x): x + 1 for x in a if x > 6}
 let c := [[i+j for i in [1,2]] for j in [10,20]]
 print_json([a,b,x,c,[x for x in []]])
 "#,
        r#"[[6,9],{"9":10},20,[[11,12],[21,22]],[]]"#,
    );
}
#[test]
fn append_is_statement_only_and_preserves_previous_value() {
    verify(
        "mut a := [1] let b := a a.append(2) let c := push(a,3) print_json([a,b,c])",
        "[[1,2],[1],[1,2,3]]",
    );
    for backend in ["--vm", "--interpreter"] {
        assert!(!execute("let a := [] a.append(1)", backend, &[]).status.success());
    }
}
#[test]
fn existing_user_function_and_module_method_still_work() {
    verify("func read_json(x) { return x } print(read_json(34))", "34");
    verify("import helper helper.append(9)", "9");
}
#[test]
fn record_operators_are_stable_and_typed() {
    verify(
        r#"
 let rows := [{"id":"b","n":2},{"id":"a","n":1},{"id":"b","n":3}]
 let groups := group_by(rows,"id")
 let last := index_by(rows,"id")
 print_json([pluck(groups["b"],"n"), count_by(rows,"id"), sum_by(rows,"id","n"),
 last["b"]["n"],pluck(distinct_by(rows,"id"),"n"),pluck(sort_by_key(rows,"id"),"n"),
 pluck(top_k(rows,"n",2),"n"),pluck(weighted_rank(rows,{"n": -1}),"n")])
 "#,
        r#"[[2,3],{"a":1,"b":2},{"a":1,"b":5},3,[2,1],[1,2,3],[3,2],[1,2,3]]"#,
    );
}
#[test]
fn windows_and_message_budget_keep_boundaries() {
    verify(
        r#"
 let items := [1,2,3,4,5]
 print_json([windows(items,2),windows(items,3,2,true),windows(items,3,2,false),
 batches(items,2),text_chunks("a b c d e",3,2),fit_budget([2,1,9,2,1],5,1),fit_budget([],0,0)])
 "#,
        r#"[[[1,2],[2,3],[3,4],[4,5]],[[1,2,3],[3,4,5],[5]],[[1,2,3],[3,4,5]],[[1,2],[3,4],[5]],["a b c","c d e","e"],[2,2,1],[]]"#,
    );
}
#[test]
fn files_round_trip_and_respect_permissions() {
    verify(
        r#"
 let rows := read_jsonl("records")
 write_json("a",rows)
 write_jsonl("b",read_json("a"))
 print_json([r["id"] for r in read_jsonl("b")])
 "#,
        "[1,2]",
    );
    for backend in ["--vm", "--interpreter"] {
        for source in [
            r#"read_json("records")"#,
            r#"read_jsonl("records")"#,
            r#"write_json("a",1)"#,
            r#"write_jsonl("b",[1])"#,
        ] {
            let o = execute(source, backend, &["--untrusted"]);
            assert!(!o.status.success());
            assert!(
                String::from_utf8_lossy(&o.stderr).to_lowercase().contains("capability"),
                "{}",
                String::from_utf8_lossy(&o.stderr)
            );
        }
    }
}
#[test]
fn invalid_inputs_do_not_silently_change_results() {
    for code in [
        r#"count_by([{}],"absent")"#,
        r#"fit_budget([3],2,1)"#,
        "windows([1],1,0,true)",
        "windows([1],2,1)",
        "batches([],0)",
        r#"write_json("records",1)"#,
        r#"sum_by([{"k":"x","n":9223372036854775807},{"k":"x","n":1}],"k","n")"#,
    ] {
        for backend in ["--vm", "--interpreter"] {
            assert!(!execute(code, backend, &[]).status.success(), "{backend}: {code}");
        }
    }
}
#[test]
fn reference_has_versioned_signatures_and_runnable_examples() {
    for mode in ["--compact", "--agent"] {
        let o = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["reference", mode, "--json"])
            .output()
            .unwrap();
        assert!(o.status.success());
        let doc: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(doc["version"], 1);
        assert!(doc["functions"].as_array().unwrap().len() >= 17);
        if mode == "--agent" {
            let code = doc["examples"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect::<Vec<_>>()
                .join("\n")
                .replace("\"input\"", "\"records\"");
            verify(&code, "[1,2]");
        }
    }
}

#[test]
fn append_paths_evaluate_subscripts_once() {
    verify(
        r#"
        mut group := {"key": [[0]]}
        let old := group
        group["key"][0].append(1)
        print_json([old["key"][0],group["key"][0]])
    "#,
        "[[0],[0,1]]",
    );
    for backend in ["--vm", "--interpreter", "--safe-backend"] {
        let out = execute(
            r#"
            func lookup() { print(1) return "key" }
            mut group := {"key": []}
            group[lookup()].append(2)
            print_json(group["key"])
        "#,
            backend,
            &[],
        );
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), "1\n[2]");
        assert!(!execute(r#"let group := {"key": []} group["key"].append(1)"#, backend, &[])
            .status
            .success());
    }
}

#[test]
fn script_array_reads_and_writes_preserve_snapshots_and_callbacks() {
    verify(
        r#"
mut a := []
for i in range(0,128) { a.append(i) }
let snapshot := a
let last := -1
a[last] = 42
mut caught := 0
try { a[128] = 7 } except e { caught += 1 }
try { print(a[128]) } except e { caught += 1 }
func observe() { return a[last] }
print_json([a[0],a[last],snapshot[last],observe(),caught])
"#,
        "[0,42,127,42,2]",
    );
    verify("func is_array(x) { return 1 } mut a := [] a.append(2) print_json(a)", "[2]");
}

#[test]
fn directed_traversals_use_discovery_order_and_sparse_nodes() {
    verify(
        r#"
let edges := [[0,5],[0,2],[0,5],[5,9],[2,9],[9,0],[9,-7],[-7,-7]]
print_json([graph_bfs(edges,0),shortest_path(edges,0,9),shortest_path(edges,-7,0),
 shortest_path([],42,42),graph_bfs([],100000000000)])
"#,
        "[[0,5,2,9,-7],[0,5,9],[],[42],[100000000000]]",
    );
}

#[test]
fn collection_queries_keep_order_missing_and_null_distinct() {
    verify(
        r#"
let rows := [{"x":1,"n":3},{"x":2,"n":4},{"x":1,"n":0.5}]
let selected := where_eq(rows,"x",1)
print_json([lookup_many({"a":null,"2":3},[2,"a","b",2],-1),
pluck(selected,"n"),sum_field(selected,"n"),sum_field([],"n")])
"#,
        "[[3,null,-1,3],[3,0.5],3.5,0]",
    );
    verify("func shortest_path(x) { return x } print(shortest_path(9))", "9");
    for code in [
        "shortest_path([[1]],1,1)",
        "graph_bfs([[0,true]],0)",
        "lookup_many({},[[]],0)",
        r#"where_eq([{}],"x",null)"#,
        r#"sum_field([{"n":9223372036854775807},{"n":1}],"n")"#,
        r#"sum_field([{"n":"x"}],"n")"#,
    ] {
        for backend in ["--vm", "--interpreter", "--safe-backend"] {
            assert!(!execute(code, backend, &[]).status.success(), "{backend}: {code}");
        }
    }
}

#[test]
fn integer_dot_is_exact_and_keeps_float_contract() {
    verify(
        r#"
print_json([vec_dot_int([9007199254740993],[1]),vec_dot_int([],[]),
vec_dot_int([-2,3],[2,5]),vec_dot_int([9223372036854775807,9223372036854775807],[2,-2]),
vec_dot([1,2],[3,4]),vec_dot([0.25],[2])])
"#,
        "[9007199254740993,0,11,0,11.0,0.5]",
    );
    verify("func vec_dot_int(x) {return x} print(vec_dot_int(42))", "42");
    for backend in ["--vm", "--interpreter", "--safe-backend"] {
        for bad in [
            "vec_dot_int([1.0],[2])",
            "vec_dot_int([1],[])",
            "vec_dot_int([9223372036854775807],[2])",
            "vec_dot_int([true],[2])",
            "vec_dot_int([1])",
        ] {
            assert!(!execute(bad, backend, &[]).status.success(), "{backend}: {bad}");
        }
    }
}

#[test]
fn script_operations_preserve_scopes_aliases_and_errors() {
    verify(
        r#"
let a := 7
let b := 3
mut total := 0
for i in [1,2,3] {
    let b := i
    total += a * b
}
let d := {"id":42}
let k := "id"
mut caught := 0
let zero := 0
let large := 9223372036854775807
try {print(a / zero)} except e {caught += 1}
try {print(large + 1)} except e {caught += 1}
try {print(a % zero)} except e {caught += 1}
print_json([a+b,a-b,a*b,a/b,a%b,total,d[k],caught,a+0.5])
"#,
        "[10,4,21,2,1,42,42,3,7.5]",
    );
    verify("func vec_dot(a,b) {return 12} print(vec_dot([],[]))", "12");
}

#[test]
fn opt_in_configuration_preserves_legacy_files_and_explicit_values() {
    verify(
        r#"
let old := {"limit": 7}
let new := {"enabled": true, "limits": {"a": 0}}
print_json([config_flag(old,"enabled"), config_flag(new,"enabled"),
    config_flag({"enabled":false},"enabled"),get(old,"enabled",true),
    get(get(old,"limits",{}),"a",7), get(get(new,"limits",{}),"a",7)])
"#,
        "[false,true,false,true,7,0]",
    );
    verify("func config_flag(x) {return x} print(config_flag(9))", "9");
    for backend in ["--vm", "--interpreter"] {
        for code in [
            r#"config_flag({"f": null},"f")"#,
            r#"config_flag({"f": 1},"f")"#,
            r#"config_flag({"f": "false"},"f")"#,
            "config_flag({},1)",
            "config_flag({})",
        ] {
            assert!(!execute(code, backend, &[]).status.success(), "{backend}: {code}");
        }
    }
}

#[test]
fn script_counters_keep_snapshot_shadowing_and_checked_errors() {
    verify(
        r#"
mut d := {}
let k := str(-2)
d[k] = 4
let saved := d
for x in [1,2,3] {
    if has_key(d,k) {d[k] = d[k] + 2}
    d[k] = d[k] - 1
}
let before := d[k]
d[k] = 9223372036854775807
mut caught := 0
try {d[k] = d[k] + 1} except e {caught += 1}
print_json([k,saved[k],before,d[k],caught])
"#,
        r#"["-2",4,7,9223372036854775807,1]"#,
    );
    verify(
        r#"func has_key(m,k){return 17} func str(x){return "custom"}
mut m := {} let k := str(1) m[k] = 5 print_json([has_key(m,k),k])"#,
        r#"[17,"custom"]"#,
    );
    for backend in ["--vm", "--interpreter"] {
        let o = execute(
            r#"mut d := {} let k := str(5) d[k] = 0 print_json([has_key(d,k),has_key(d,"x")])"#,
            backend,
            &["--typed-builtins"],
        );
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "[true,false]");
    }
}

#[test]
fn large_json_folds_match_the_interpreter_and_keep_fallback_behavior() {
    let rows = vec!["-20,31,4000000000,11"; 100].join(",");
    let code = format!(
        r#"let rows := parse_json("[{rows}]")
        mut seen := {{}}
        mut result := 3
        for x in rows {{
            let q := str(11 - x)
            let k := str(x)
            if has_key(seen, q) {{ result += seen[q] }}
            if has_key(seen, k) == 0 {{ seen[k] = 0 }}
            seen[k] = seen[k] + 1
        }}
        print(to_json(result))"#
    );
    verify(&code, "10003");
    verify(
        &code
            .replace("mut result", "let old := seen mut result")
            .replace("to_json(result)", "to_json([result,len(old),len(seen)])"),
        "[10003,0,4]",
    );
    let bad = code.replace("31,4000000000,11]", "31,4000000000,11,]");
    assert!(!execute(&bad, "--vm", &[]).status.success());
}

#[test]
fn nested_appends_preserve_snapshots_for_inline_and_deep_paths() {
    verify(
        r#"
mut doc := {"a": [[[[[1]]]]]}
let original := doc
doc["a"][0][0][0][0] = push(doc["a"][0][0][0][0], 2)
mut rows := {"items": [1]}
let copy := rows
rows["items"] = push(rows["items"], 3)
print_json([original["a"][0][0][0][0], doc["a"][0][0][0][0], copy["items"], rows["items"]])
"#,
        "[[1],[1,2],[1],[1,3]]",
    );
}
