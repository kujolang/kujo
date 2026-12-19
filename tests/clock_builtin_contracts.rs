use std::fs;
use std::process::Command;

#[test]
fn timing_units_share_an_origin_in_both_runtimes() {
    let root = tempfile::tempdir().unwrap();
    let script = root.path().join("clock.kujo");
    fs::write(
        &script,
        r#"
let start := time_ns()
sleep(25)
let before := time_ns()
let milliseconds := performance_now()
let microseconds := time_us()
let after := time_ns()
print(before - start >= 20000000)
print(milliseconds * 1000000 >= before - 1000)
print(milliseconds * 1000000 <= after + 1000)
print(microseconds * 1000 >= before - 1000)
print(microseconds * 1000 <= after + 1000)
print(format_duration(-1250))
print(format_duration(-12.5))
print(format_duration(-0.12345))
print(format_duration(-0.000789))
"#,
    )
    .unwrap();

    for interpreter in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.arg("run");
        if interpreter {
            command.arg("--interpreter");
        }
        let output = command.arg(&script).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            "true\ntrue\ntrue\ntrue\ntrue\n-1.25s\n-12.50ms\n-123.45μs\n-789ns\n"
        );
    }
}
