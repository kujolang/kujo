use std::{fs, process::Command};

fn compare(source: &str, ok: bool) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("main.kujo"), source).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_kujo"))
            .current_dir(dir.path())
            .env_remove("KUJO_BYTECODE_CACHE")
            .env_remove("DEBUG_VM")
            .env_remove("DEBUG_AST")
            .arg("run")
            .args(args)
            .arg("main.kujo")
            .output()
            .unwrap()
    };
    let baseline = run(&["--vm"]);
    let current = run(&[]);
    assert_eq!(baseline.status.success(), ok, "{source}: {baseline:?}");
    assert_eq!(current.status.code(), baseline.status.code(), "{source}");
    assert_eq!(current.stdout, baseline.stdout, "{source}");
    assert_eq!(current.stderr, baseline.stderr, "{source}");
}

#[test]
fn script_loop_limits_and_fallbacks() {
    for args in ["-7, 5", "8, 0", "10, 1, -2", "2.5, 9.1", "0", "2, 12, 1"] {
        compare(&format!("mut n := 0\nfor i in range({args}) {{ n += i }}\nprint(n)"), true);
    }
    for args in ["1000001", "0, 4, 0", "\"bad\""] {
        compare(&format!("for i in range({args}) {{ print(i) }}"), false);
    }
    compare("for i in range(5) { print(10 % (i - 2)) }", false);
    compare("let x := 0\nfor i in range(2) { x += i }", false);
}

#[test]
fn script_loop_nested_slots_and_aliases() {
    compare(
        r#"mut a := []
        let saved := a
        for i in range(-4, 8) {
            mut n := 0
            for j in range(i, 8) {
                if j == 2 { continue }
                if j > 5 { break }
                n += j
            }
            a = push(a, n)
        }
        print(to_json(a))
        print(to_json(saved))"#,
        true,
    );
    compare(
        r#"mut total := 0
        for n in range(1, 500) {
            mut factor := 1
            while factor * factor <= n && n % factor == 0 { factor += 1 }
            total += factor
        }
        print(total)"#,
        true,
    );
}
