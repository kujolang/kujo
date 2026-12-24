//! Compare closed-loop index proofs and repeated grouped inputs with the interpreter.
use std::process::Command;

fn check_modes(source: &str, check: impl Fn(&str, &str)) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("arrays.kujo");
    std::fs::write(&file, source).unwrap();
    let run = |mode: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", "--scheduler-no-timeout", mode])
            .arg(&file)
            .env("DEBUG_JIT", "1")
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(output.status.success(), "{mode}: {log}");
        (String::from_utf8(output.stdout).unwrap().replace("\r\n", "\n"), log)
    };
    let expected = run("--interpreter").0;
    for mode in ["--vm", "--jit", "--auto-jit"] {
        let (output, log) = run(mode);
        assert_eq!(output, expected, "{mode}");
        check(&output, &log);
    }
}

#[test]
fn repeated_keys_recheck_table_size_and_detach_on_writes() {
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
mut keys := [KEYS]
print(weighted(keys,7))
print(weighted(keys,9))
try { print(weighted(keys,6)) } except e { print("bounds") }
keys[0] = 6
print(weighted(keys,7))
print(weighted(keys,7))
let saved := keys
keys[0] = 1
print(weighted(saved,7))
print(weighted(keys,7))
print(weighted(keys,7))
keys[1] = "mixed"
try { print(weighted(keys,7)) } except e { print("mixed") }
try { print(weighted(keys,7)) } except e { print("mixed") }
print(weighted(saved,7))
"#;
    let keys = (0..2048).map(|i| (i % 7).to_string()).collect::<Vec<_>>().join(",");
    check_modes(&source.replace("KEYS", &keys), |out, log| {
        let lines = out.lines().collect::<Vec<_>>();
        assert_eq!(lines[0], lines[1]);
        assert_eq!(lines[2], "bounds");
        assert_ne!(lines[0], lines[3]);
        assert_eq!(lines[3], lines[4]);
        assert_eq!(lines[4], lines[5]);
        assert_ne!(lines[5], lines[6]);
        assert_eq!(lines[6], lines[7]);
        assert_eq!(&lines[8..10], &["mixed", "mixed"]);
        assert_eq!(lines[5], lines[10]);
        assert!(log.contains("packed grouped indices"), "{log}");
    });
}

#[test]
fn bounds_are_specific_to_a_value_length_and_dominating_path() {
    check_modes(
        r#"
func wrap(n) {
    mut a := [2,3,5,7,11,13,17,19]
    mut b := [23,29,31]
    mut i := 0
    mut total := 0
    while i < n {
        let k := i % 8
        let j := i % 3
        a[k] = a[k]+i
        b[j] = b[j]+a[k]
        total += b[j]
        i += 1
    }
    return total
}
func stride(n) {
    mut a := [1,3,5,7,9,11,13]
    mut total := 0
    mut i := 0
    while i < n {
        let j := (i*5+1) % 7
        a[j] = a[j]+i
        total += a[j]+a[6-j]
        i += 1
    }
    return total
}
func bad_stride(n) {
    let a := [1,3,5,7]
    mut total := 0
    mut i := 0
    while i < n {
        let j := (i*9223372036854775807) % 4
        total += a[j]
        i += 1
    }
    return total
}
func shorter(n) {
    let a := [3,4,5,6]
    let b := [3,4]
    mut i := 0
    mut total := 0
    while i < n {
        let k := i % 4
        total += a[k]+b[k]
        i += 1
    }
    return total
}
func no_iteration(n, index) {
    let values := [5,7]
    mut i := 0
    mut total := 0
    while i < n {
        total += values[index]
        i += 1
    }
    return total+values[index]
}
func signed_start(n) {
    let values := [3,4,5,6]
    mut i := -1
    mut total := 0
    while i < n {
        total += values[i % 4]
        i += 1
    }
    return total
}
func reordered(n) {
    let keys := ["b","a","c"]
    mut cells := {"a":2,"b":17,"c":11}
    mut i := 0
    mut total := 0
    while i < n {
        let k := keys[i % 3]
        cells[k] = cells[k]+1
        total += cells[k]
        i += 1
    }
    return total
}
print(wrap(0))
print(wrap(321))
print(stride(333))
try { print(bad_stride(3)) } except e { print("overflow") }
print(reordered(43))
print(shorter(2))
try { print(shorter(3)) } except e { print("smaller") }
try { print(no_iteration(0,2)) } except e { print("exit") }
try { print(signed_start(5)) } except e { print("negative") }
print(no_iteration(100,1))
"#,
        |out, _| {
            assert!(out.contains("overflow\n"));
            assert!(out.contains("smaller\nexit\n"));
            assert!(out.ends_with("707\n"));
        },
    );
}
