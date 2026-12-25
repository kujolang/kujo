use std::fs;
use std::process::{Command, Output};

const REPORT: &str = "examples/orders-report/report.kujo";
const SUMMARY: &str = "scripts/utility_summary.kujo";
const CSV: &str = "examples/orders-report/orders.csv";

fn run(mode: &str, script: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kujo"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("ORDERS_MINIMUM", "300")
        .env("NO_COLOR", "1")
        .args(["run", mode, script, "--"])
        .args(args)
        .output()
        .unwrap()
}

fn success(out: Output) -> String {
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n")
}

#[test]
fn report_contract() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = tmp.path().join("münchen config.json");
    fs::write(&cfg, r#"{"minimum":150,"json":true}"#).unwrap();
    let config = cfg.to_str().unwrap();
    for mode in ["--vm", "--interpreter"] {
        let report = |args: &[&str]| success(run(mode, REPORT, args));
        assert_eq!(report(&[CSV]), include_str!("../examples/orders-report/expected.txt"));
        assert_eq!(
            report(&["-j", "--", CSV]),
            include_str!("../examples/orders-report/expected.json")
        );
        assert_eq!(report(&[CSV, "--config", config]), "{\"EUR\":200,\"USD\":375}\n");
        assert_eq!(report(&[CSV, "--config", config, "--use-env"]), "{\"USD\":375}\n");
        assert_eq!(
            report(&[
                CSV,
                "--config",
                config,
                "--use-env",
                "-m",
                "400",
                "--minimum=0",
                "--json=false"
            ]),
            "EUR 200\nUSD 500\n"
        );
        for args in [
            &[CSV, "--minimum="][..],
            &[CSV, "-m", ""],
            &[CSV, "-m", "-1"],
            &[CSV, "-m", "abc"],
            &[CSV, "--unknown"],
            &["examples/orders-report/invalid.csv", "-j"],
            &[CSV, CSV],
        ] {
            let out = run(mode, REPORT, args);
            assert_eq!(out.status.code(), Some(2), "{args:?} {out:?}");
            assert!(out.stdout.is_empty() && !out.stderr.is_empty(), "{out:?}");
        }
    }
}

#[test]
fn shared_parser_and_existing_measurement_cli() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("paired Δ.csv");
    fs::write(&file, "du,X,1000,kujo,file,0,2000000,1000000,12,10\n".repeat(20)).unwrap();
    let path = file.to_str().unwrap();
    for mode in ["--vm", "--interpreter"] {
        success(run(mode, "tests/cli_module.kujo", &[]));
        for (script, flag) in [(REPORT, "--minimum"), (SUMMARY, "--input")] {
            let help = success(run(mode, script, &["-h"]));
            let completion = success(run(mode, script, &["--completion"]));
            assert!(help.starts_with("Usage: ") && help.contains(flag));
            assert!(completion.starts_with("complete -W ") && completion.contains(flag));
        }
        let standard = success(run(mode, SUMMARY, &[path]));
        assert!(standard
            .ends_with("du,X,1000,kujo,file,2.000,1.000,1.000,2.000,2.000,2.000,1000000,12,10\n"));
        assert_eq!(standard, success(run(mode, SUMMARY, &["-i", path])));
        assert_eq!(standard, success(run(mode, SUMMARY, &["--", path])));
        let bad = run(mode, SUMMARY, &["--input="]);
        assert_eq!(bad.status.code(), Some(2));
        assert!(bad.stdout.is_empty() && !bad.stderr.is_empty());
    }
}

#[test]
fn host_flags_never_become_script_arguments() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("argv.kujo");
    fs::write(&file, "print(to_json(args()))").unwrap();
    for mode in ["--vm", "--interpreter"] {
        for args in [vec![], vec!["--"], vec!["--", "", "left\u{1f}right", "--help"]] {
            let output = Command::new(env!("CARGO_BIN_EXE_kujo"))
                .env_remove("KUJO_SCRIPT_ARGS")
                .env_remove("KUJO_ISOLATED_IMPORTS")
                .env("KUJO_SCRIPT_ARGS_JSON", "[\"stale\"]")
                .args(["run", mode, "--untrusted"])
                .arg(&file)
                .args(&args)
                .output()
                .unwrap();
            let value: Vec<String> = serde_json::from_str(&success(output)).unwrap();
            assert_eq!(value, args.get(1..).unwrap_or_default());
        }
    }
}
