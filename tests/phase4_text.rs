use std::process::Command;

fn run(source: &str, mode: &str) -> (String, String) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("rows.kujo");
    std::fs::write(&file, source).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kujo"));
    cmd.arg("run")
        .arg("--scheduler-no-timeout")
        .arg(&file)
        .env_remove("DEBUG_VM")
        .env("DEBUG_JIT", "1");
    if !mode.is_empty() {
        cmd.arg(mode);
    }
    let out = cmd.output().unwrap();
    let trace = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{mode}: {trace}");
    (String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n"), trace)
}

#[test]
fn runtime_delimiters_and_escaped_records_preserve_errors_and_short_circuiting() {
    let source = r#"
func sums(lines, delim) {
    mut sum := 3
    for line in lines {
        let p := split(line, delim)
        if starts_with(p[0],"ok") {
            sum += to_int(p[2]) * byte_length(p[1]) - len(p[1])
        }
    }
    return sum
}
func read_rows(text) {
    let rows := parse_json(text)
    mut sum := 0
    for row in rows {
        if ends_with(row["s"], "β") {
            sum += row["n"] * len(row["s"])
        }
    }
    return sum
}
print(sums(["ok|é| +2 ","no","ok||-3|x"],"|"))
print(sums(["ok→😀→-7","omit"],"→"))
try { print(sums(["ok|yes|7","ok|no"],"|")) } except e { print("short") }
try { print(sums(["ok|x|1","ok|xx|9223372036854775807"],"|")) } except e { print("overflow") }
print(read_rows("[{\"s\":\"x\\nβ\",\"n\":4,\"flag\":true,\"a\":null,\"ratio\":1.5},{\"s\":\"skip\",\"n\":null},{\"s\":\"β\",\"n\":false,\"n\":-2}]"))
try { print(read_rows("[{\"s\":\"β\",\"n\":3},{\"n\":4}]")) } except e { print("missing") }
try { print(read_rows("[{\"s\":\"β\",\"n\":4}] more")) } except e { print("trailing") }
    "#;
    let (expected, _) = run(source, "--interpreter");
    assert_eq!(expected, "6\n-26\nshort\noverflow\n10\nmissing\ntrailing\n");
    for mode in ["--vm", "", "--jit", "--auto-jit"] {
        let (out, trace) = run(source, mode);
        assert_eq!(out, expected, "{mode}");
        assert!(trace.contains("borrowed reduction for Some(\"sums\")"), "{trace}");
        assert!(trace.contains("streaming borrowed reduction for Some(\"read_rows\")"), "{trace}");
    }
}

#[test]
fn expression_and_binding_guards_reject_unsafe_substitutions() {
    let source = r#"
    func boolean_result(rows) {
        mut result := 1
        for row in rows { result = starts_with(row, "x") }
        return result
    }
    func ends_with(text, suffix) { print("guest") return true }
    func shadow(rows) {
        mut total := 0
        for row in rows { if ends_with(row, "z") { total += len(row) } }
        return total
    }
    print(boolean_result(["other","x"]))
    print(shadow(["x","aβ"]))
    "#;
    let (expected, _) = run(source, "--interpreter");
    assert_eq!(expected, "true\nguest\nguest\n3\n");
    for mode in ["--vm", "", "--auto-jit"] {
        let (actual, trace) = run(source, mode);
        assert_eq!(actual, expected);
        assert!(!trace.contains("borrowed reduction"), "{trace}");
    }
}

#[test]
fn repeated_split_columns_follow_aliases_and_checked_arithmetic() {
    let source = r#"
func amounts(rows, sep) {
    mut value := 4
    for item in rows {
        let p := split(item, sep)
        value += to_int(p[0]) * byte_length(p[1]) - to_int(p[2])
    }
    return value
}
mut rows := []
for i in range(0, 600) { rows = push(rows, "7|é|3") }
print(amounts(rows,"|"))
print(amounts(rows,"|"))
print(amounts(rows,"|"))
let original := rows
rows[0] = "-2|abc|8"
print(amounts(rows,"|"))
print(amounts(rows,"|"))
print(amounts(original,"|"))
try { print(amounts(rows,":")) } except err { print("separator") }
rows[1] = "2147483648|x|3"
print(amounts(rows,"|"))
print(amounts(rows,"|"))
rows[1] = "9223372036854775807|xx|0"
try { print(amounts(rows,"|")) } except err { print("overflow") }
try { print(amounts(rows,"|")) } except err { print("overflow") }
"#;
    let (expected, _) = run(source, "--interpreter");
    assert_eq!(expected, "6604\n6604\n6604\n6579\n6579\n6604\nseparator\n2147490213\n2147490213\noverflow\noverflow\n");
    for mode in ["--vm", "", "--jit", "--auto-jit"] {
        let (out, trace) = run(source, mode);
        assert_eq!(out, expected, "{mode}");
        assert!(trace.contains("VM: projected split columns"), "{trace}");
    }
}
