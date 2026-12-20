//! Compare specialized private table updates with ordinary interpreter
//! dispatch. A failed candidate must discard its counters before retry.
use std::process::Command;

#[test]
fn weighted_tables_preserve_order_and_restart_from_unchanged_input() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("counters.kujo");
    let source = r#"
func weighted(keys, width) {
    mut bins := []
    mut i := 0
    while i < width {
        bins = push(bins, 9)
        i += 1
    }
    mut total := 17
    i = 0
    while i < len(keys) {
        let k := keys[i]
        bins[k] -= 3
        total -= bins[k]*(k-4)
        i += 1
    }
    return total
}
func totals(keys, labels) {
    mut bins := {}
    for label in labels { bins[label] = 2 }
    mut total := 13
    mut i := 0
    while i < len(keys) {
        let k := keys[i]
        bins[k] += 7
        total += bins[k] * (i-3)
        i += 1
    }
    return total
}
func varying(keys, width) {
    mut bins := []
    mut i := 0
    while i < width {
        bins = push(bins, 1)
        i += 1
    }
    mut total := 13
    i = 0
    while i < len(keys) {
        let k := keys[i]
        bins[k] += i
        total += bins[k] * (i+2)
        i += 1
    }
    return total
}
func large(keys, width) {
    mut bins := []
    mut i := 0
    while i < width {
        bins = push(bins, 9223372036854775805)
        i += 1
    }
    mut total := 0
    i = 0
    while i < len(keys) {
        let k := keys[i]
        bins[k] += 1
        total += bins[k] * 0
        i += 1
    }
    return total
}
let keys := [6,0,4,6,6,1]
print(weighted(keys,7))
print(weighted([],0))
print(totals(["猫","β","猫","β"],["猫","猫","β"]))
print(varying(keys,7))
print(large([0,0],1))
try { print(large([0,0,0],1)) } except e { print("overflow") }
try { print(weighted([1,2,3,4],4)) } except e { print("bounds") }
try { print(weighted([1,2,"s"],4)) } except e { print("type") }
try { print(totals(["a","b"],["a"])) } except e { print("missing") }
print(weighted(keys,7))
print(keys)
"#;
    std::fs::write(&file, source).unwrap();
    let run = |mode: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", "--scheduler-no-timeout"])
            .args([mode].into_iter().filter(|arg| !arg.is_empty()))
            .arg(&file)
            .env("DEBUG_JIT", "1")
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(output.status.success(), "{mode}: {log}");
        (String::from_utf8(output.stdout).unwrap().replace("\r\n", "\n"), log)
    };
    let expected = run("--interpreter").0;
    assert_eq!(
        expected,
        "41\n17\n-48\n143\n0\noverflow\nbounds\ntype\nmissing\n41\n[6, 0, 4, 6, 6, 1]\n"
    );
    for mode in ["", "--vm", "--jit", "--auto-jit"] {
        let (output, log) = run(mode);
        assert_eq!(output, expected, "{mode}");
        for (name, count) in [("weighted", 3), ("totals", 1), ("large", 1), ("varying", 0)] {
            let marker = format!("fused typed grouped reduction for Some(\"{name}\")");
            assert_eq!(log.matches(&marker).count(), count, "{mode}: {log}");
        }
        assert!(log.contains("typed grouped reduction for Some(\"varying\")"), "{log}");
    }
}
