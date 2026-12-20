#![cfg(feature = "runtime-jit")]

use std::process::Command;

fn compare(source: &str, expected: bool) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("cyclic.kujo");
    std::fs::write(&file, source).unwrap();
    let run = |mode: &str| {
        let result = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", "--scheduler-no-timeout", mode])
            .arg(&file)
            .env_remove("DISABLE_JIT")
            .env_remove("DISABLE_FUNCTION_JIT")
            .env_remove("DEBUG_JIT_IR")
            .env_remove("DEBUG_JIT_ASM")
            .env("DEBUG_JIT", "1")
            .output()
            .unwrap();
        let trace = String::from_utf8(result.stderr).unwrap();
        assert!(result.status.success(), "{mode}: {trace}");
        (result.stdout, trace)
    };
    let reference = run("--vm").0;
    let (output, trace) = run("--auto-jit");
    assert_eq!(output, reference);
    assert_eq!(trace.contains("executed precompiled array"), expected, "{trace}");
}

#[test]
fn private_updates_vary_stride_width_modulus_and_mirror() {
    for (width, stride, scale, modulus, mirror) in
        [(1, 1, 1, 2, true), (4, 1, 1, 257, false), (5, 19, 4, 32, true), (12, 4, 5, 1009, false)]
    {
        let cells = (1..width).map(|i| format!(", {i}")).collect::<String>();
        let paired = if mirror { format!(" + a[{}-k]", width - 1) } else { String::new() };
        compare(
            &format!(
                r#"
func accumulate(seed,n) {{
    mut a := [seed{cells}]
    mut total := 11
    mut i := 3
    while i < n {{
        let k := (i*{stride}) % {width}
        a[k] = (a[k]*{scale}+i) % {modulus}
        total += a[k]{paired}
        i += 1
    }}
    return total
}}
print(accumulate(123,18000))
print(accumulate(9223372036854775807,3))
print(accumulate(-2,13))
try {{ print(accumulate(9223372036854775807,33)) }} except e {{ print("overflow") }}
print(accumulate(17,33))
"#
            ),
            true,
        );
    }
}

#[test]
fn changed_index_can_raise_and_must_not_use_a_prefix_proof() {
    compare(
        r#"
func update(n) {
    mut a := [0,3,6]
    mut total := 0
    mut i := 0
    while i < n {
        let k := i % 3
        a[k] = (a[k]+i) % 19
        total += a[k] + a[3-k]
        i += 1
    }
    return total
}
try { print(update(20000)) } except e { print("bounds") }
"#,
        false,
    );
}
