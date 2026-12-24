use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kujo"))
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn check(args: &[&str], input: &[u8], expected: &[u8]) {
    let output = run(args, input);
    assert!(output.status.success(), "{args:?}: {output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(output.stdout, expected, "{args:?}");
}

#[test]
fn first_run() {
    check(
        &["awk", "-F,", r#"{ sum[$1] += $2 } END { print sum["a"] }"#],
        b"a,2\nb,5\na,3\n",
        b"5\n",
    );
    check(
        &["jq", "-r", ".items[] | select(.ready) | .name"],
        br#"{"items":[{"name":"ok","ready":true}]}"#,
        b"ok\n",
    );
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("small file");
    std::fs::write(&file, b"abc").unwrap();
    let name = file.to_str().unwrap();
    check(&["du", "-b", name], b"", format!("3\t{name}\n").as_bytes());
}

#[test]
fn record_programs() {
    check(
        &[
            "awk",
            "-v",
            "n=2",
            r#"function twice(x){return x*2} BEGIN{OFS=":"} /x/{next} { $2=twice($2)+n; print NR,$0 } END {print NR}"#,
        ],
        b"x 1\ny 2\nz 3",
        b"2:y:6\n3:z:8\n3\n",
    );
    check(&["awk", r#"BEGIN{for(i=0;i<3;i++) printf "%02d ",i}"#], b"", b"00 01 02 ");
    check(&["awk", r#"NR==2,NR==3 {gsub(/a/,"b");print $NF}"#], b"1\n2 a\n3 aa\n4 a\n", b"b\nbb\n");
    let output = run(&["awk", "BEGIN {exit 7} END {print 4}"], b"");
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(output.stdout, b"4\n");
}

#[test]
fn json_streams() {
    check(&["jq", "-c", "map(.v) | add"], br#"[{"v":1},{"v":2}] [{"v":4}]"#, b"3\n4\n");
    check(
        &["jq", "-r", "--arg", "fallback", "other", ".k // $fallback"],
        br#"{"k":"text"} {}"#,
        b"text\nother\n",
    );
    check(&["jq", "-sc", "reduce .[] as $v (0; .+$v)"], b"1\n2\n3", b"6\n");
    check(&["jq", "-cn", "--argjson", "a", "[1,2]", "$a | map(. * 2)"], b"", b"[2,4]\n");
    check(&["jq", "-c", ".a |= . + 1"], br#"{"a":41}"#, b"{\"a\":42}\n");
    for (filter, code) in [("false", 1), ("null", 1), ("empty", 4), ("0", 0), ("if", 3)] {
        let output = run(&["jq", "-ne", filter], b"");
        assert_eq!(output.status.code(), Some(code), "{filter}: {output:?}");
    }
}

#[test]
fn machine_contracts_and_failures() {
    for name in ["du", "awk", "jq"] {
        let output = run(&[name, "--kujo-capabilities"], b"");
        let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(data["tool"], name);
        assert_eq!(data["version"], 1);
    }
    for args in [
        vec!["du", "--kujo-untrusted", "Cargo.toml"],
        vec!["awk", "--kujo-untrusted", "-f", "Cargo.toml"],
        vec!["jq", "--kujo-untrusted", ".", "Cargo.toml"],
        vec!["awk", r#"BEGIN {print "bad" > "x"}"#],
        vec!["awk", r#"BEGIN {system("true")}"#],
    ] {
        let output = run(&args, b"");
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
    }
    check(&["awk", "--kujo-untrusted", "END{print NR}"], b"x\ny", b"2\n");
    let output = run(&["jq", "--kujo-untrusted", "--kujo-events", ".a"], br#"{"a":1} {"#);
    assert_eq!(output.status.code(), Some(5), "{output:?}");
    let lines: Vec<serde_json::Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(lines[0]["value"], 1);
    assert_eq!(lines[1]["kind"], "diagnostic");
    assert_eq!(lines[2]["kind"], "complete");
    assert_eq!(lines[2]["truncated"], true);
}

#[cfg(unix)]
#[test]
fn filesystem_identity_and_raw_paths() {
    use std::os::unix::{ffi::OsStrExt, fs::symlink};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let file = root.join(".a");
    std::fs::write(&file, b"abc").unwrap();
    let alias = root.join("b");
    std::fs::hard_link(&file, &alias).unwrap();
    let (a, b) = (file.to_str().unwrap(), alias.to_str().unwrap());
    check(&["du", "-bc", a, b], b"", format!("3\t{a}\n3\ttotal\n").as_bytes());
    check(&["du", "-blc", a, b], b"", format!("3\t{a}\n3\t{b}\n6\ttotal\n").as_bytes());
    #[cfg(target_os = "macos")]
    let raw = root.join("line\nname");
    #[cfg(not(target_os = "macos"))]
    let raw = root.join(std::ffi::OsStr::from_bytes(b"line\n\xff"));
    std::fs::write(&raw, b"x").unwrap();
    let mut bytes = raw.as_os_str().as_bytes().to_vec();
    bytes.push(0);
    let mut expected = b"1\t".to_vec();
    expected.extend_from_slice(&bytes);
    check(&["du", "-b0", "--files0-from=-"], &bytes, &expected);
    symlink(root, root.join("cycle")).unwrap();
    let output = run(&["du", "-L", root.to_str().unwrap()], b"");
    assert!(!output.status.success());
}

#[test]
fn embedded_and_cancelled() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("test modules.kujo");
    std::fs::write(
        &path,
        r#"
from std.jq import compile_filter, filter_values
from std.awk import visit_records
from std.du import visit_usage
func stop_text(text,n,events) { print(text); return false }
func stop_disk(path,n,problem,o,events) { return false }
print(filter_values(compile_filter(".a"), {"a":42}, {})[0])
print(visit_records(["{print $1}"],stop_text,false)["count"])
print(visit_usage(["-bl","Cargo.toml","README.md"],stop_disk,false)["count"])
"#,
    )
    .unwrap();
    for mode in ["--vm", "--interpreter"] {
        let output = run(&["run", mode, path.to_str().unwrap()], b"a\nb\n");
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"42\na\n\n1\n1\n", "{output:?}");
    }
}

#[test]
fn projections_and_reductions() {
    check(
        &["jq", "-c", "{id,v:.payload.value}"],
        br#"{"payload":{"value":3},"id":2} {}"#,
        b"{\"id\":2,\"v\":3}\n{\"id\":null,\"v\":null}\n",
    );
    check(&["jq", "-Rs", "."], b"a\nb\n", b"\"a\\nb\\n\"\n");
    check(
        &["awk", r#"{totals[$2]+=$1} END{print totals["a"],totals["b"]}"#],
        b"2 a\n3 b\n4 a\n",
        b"6 3\n",
    );
    check(
        &["awk", r#"BEGIN{totals["x"]=5} {totals[$1]+=$2} END{print totals["x"]}"#],
        b"x 1\n",
        b"6\n",
    );
}

#[cfg(unix)]
#[test]
fn summary_counts_hidden_sparse_and_nested_files() {
    use std::os::unix::fs::MetadataExt;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let dir = root.join(".hidden");
    std::fs::create_dir(&dir).unwrap();
    let sparse = dir.join("sparse");
    std::fs::File::create(&sparse).unwrap().set_len(1 << 20).unwrap();
    let name = root.to_str().unwrap();
    let units: u64 = [root, &dir, &sparse].iter().map(|p| p.metadata().unwrap().blocks()).sum();
    // GNU du 9.4 and 9.7 both exclude directory metadata in apparent-size mode.
    let logical: u64 = 1 << 20;
    check(&["du", "-sB512", name], b"", format!("{units}\t{name}\n").as_bytes());
    check(&["du", "-sb", name], b"", format!("{logical}\t{name}\n").as_bytes());
    check(&["du", "-b", "--max-depth=0", name], b"", format!("{logical}\t{name}\n").as_bytes());
}

#[test]
fn selected_rows_match_event_mode() {
    let input = b"1,a\n2,b\n3.0,c\n4,d\n";
    for (rule, expected) in [
        ("$1%2==0 { print $2 }", "b\nd\n"),
        ("$1>1 { print $2 }", "b\nc\nd\n"),
        ("{ print $2 }", "a\nb\nc\nd\n"),
    ] {
        check(&["awk", "-F,", rule], input, expected.as_bytes());
        let output = run(&["awk", "--kujo-events", "-F,", rule], input);
        assert!(output.status.success(), "{output:?}");
        let events: Vec<serde_json::Value> = String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .collect();
        let actual: String = events.iter().filter_map(|e| e["text"].as_str()).collect();
        assert_eq!(actual, expected);
        assert_eq!(events.last().unwrap()["count"], expected.lines().count());
    }
    check(
        &["awk", "-F,", r#"{s[$1]+=$2} END{print s["x"],NR,$0}"#],
        b"x,1.5\nx,3.25",
        b"4.75 2 x,3.25\n",
    );
    check(&["jq", "-c", ".x[0].id"], br#"{"x":[{"id":2}]} {"x":[]}"#, b"2\nnull\n");
    assert_eq!(run(&["jq", "-ce", ".x"], br#"{"x":true} {}"#).status.code(), Some(1));
}

#[test]
fn stdin_limit_is_not_eof() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("large");
    std::fs::write(&path, vec![b'x'; 8 * 1024 * 1024 + 1]).unwrap();
    let output = run(&["awk", "--kujo-events", "END {print NR}", path.to_str().unwrap()], b"");
    assert!(!output.status.success());
    let last = String::from_utf8(output.stdout).unwrap();
    let event: serde_json::Value = serde_json::from_str(last.lines().last().unwrap()).unwrap();
    assert_eq!(event["truncated"], true);
}

#[test]
fn static_file_plans_match_module_execution() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("records with spaces");
    let file = path.to_str().unwrap();
    for (tool, flag, program, data) in [
        ("awk", "-F:", "$2 % 3 != 1 {print $1}", "x:7\ny:5\nz:9"),
        ("awk", "-F:", "{sum[$2]+=$1} END {print sum[NR-2]}", "7:1\n-5:1\n3:2\n"),
        ("awk", "-F:", "{sum[$1]+=$2} END {print sum[\"x\"]}", "x:2\nx:3\n"),
        ("awk", "-F:", "$1>1 {print $2}", "2:y\n3.5:z\n"),
        ("jq", "-c", "{z:.a.b,x}", r#"{"a":{"b":-22},"x":true}{"x":"text","a":null}{}"#),
        ("jq", "-c", ".a.b", r#"{"a":{"b":1},"a":{"b":2}} {"a":{},"b":3}"#),
        ("jq", "-c", ".x", r#"{"x":12} {"x":"a\nb"} {"x":1.5}"#),
        ("jq", "-c", ".x", r#"{"x":true} {"x":"café"}"#),
        ("jq", "-c", ".x", r#"{"x":1} {"x":02}"#),
        ("jq", "-c", ".x", r#"{"x":1} {"x":false,}"#),
        ("jq", "-c", ".x", r#"{"x":1} {"x":-}"#),
        ("jq", "-c", ".user.name", r#"{"user":{"name":"a"}} {}"#),
        ("jq", "-c", "{z:.a.b,x}", r#"{"a":{"b":42},"x":true} {}"#),
        ("jq", "-c", ".a", r#"{"a":1} {"a":[true]}"#),
        ("jq", "-c", ".a", r#"{"a":1} {"#),
    ] {
        std::fs::write(&path, data).unwrap();
        let expected = run(&[tool, flag, program], data.as_bytes());
        let actual = run(&[tool, flag, program, file], b"");
        assert_eq!(actual.status, expected.status, "{program}: {actual:?}");
        assert_eq!(actual.stdout, expected.stdout, "{program}");
        assert_eq!(actual.stderr.is_empty(), expected.stderr.is_empty(), "{program}");
        let denied = run(&[tool, "--kujo-untrusted", flag, program, file], b"");
        assert!(!denied.status.success());
        assert!(denied.stdout.is_empty());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn parallel_usage_preserves_postorder_and_link_ownership() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    for name in ["z", "a", "d", "b", "e", "c"] {
        std::fs::create_dir(root.join(name)).unwrap();
        std::fs::write(root.join(name).join("data"), name).unwrap();
    }
    // Include enough siblings for the wide traversal, with files between
    // directories and a shared inode spanning several worker stripes.
    for i in 0..64 {
        let sub = root.join(format!("m{i:02}"));
        std::fs::create_dir(&sub).unwrap();
        std::fs::hard_link(root.join("z/data"), sub.join("alias")).unwrap();
        std::fs::write(root.join(format!("m{i:02}-leaf")), b"1").unwrap();
    }
    std::fs::hard_link(root.join("z/data"), root.join("a/alias")).unwrap();
    std::fs::hard_link(root.join("d/data"), root.join("b/alias")).unwrap();
    std::fs::hard_link(root.join("e/data"), root.join("c/alias")).unwrap();
    let path = root.to_str().unwrap();
    for flags in ["-ab", "-ak", "-sb", "-sk", "-al0", "-k", "-b", "-bl", "-lk0"] {
        let a = run(&["du", flags, path], b"");
        let b = run(&["du", "--kujo-allow-fs-read", flags, path], b"");
        assert!(a.status.success() && b.status.success(), "{a:?} {b:?}");
        assert_eq!(a.stdout, b.stdout, "{flags}");
    }
}

#[test]
fn many_groups_keep_early_and_late_contributions() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("many.csv");
    let mut input = String::new();
    for key in 0..5000 {
        input.push_str(&format!("{key},2\n"));
    }
    input.push_str("17,8");
    std::fs::write(&path, input).unwrap();
    check(
        &["awk", "-F,", r#"{s[$1]+=$2} END{print s["17"]}"#, path.to_str().unwrap()],
        b"",
        b"10\n",
    );
    check(&["awk", "-F,", "{s[$1]+=$2} END{print s[NR-2]}", path.to_str().unwrap()], b"", b"2\n");
}

#[test]
fn apparent_leaf_events_and_link_counting() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("file with spaces");
    std::fs::write(&file, b"abc").unwrap();
    let name = file.to_str().unwrap();
    let output = run(&["du", "--kujo-events", "-b", name], b"");
    assert!(output.status.success(), "{output:?}");
    let rows: Vec<serde_json::Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["kind"], "data");
    assert_eq!(rows[0]["bytes"], 3);
    assert_eq!(rows[0]["path"], name);
    assert_eq!(rows[1]["kind"], "complete");
    assert_eq!(rows[1]["status"], 0);
    assert_eq!(rows[1]["count"], 1);
    check(&["du", "-blc", name, name], b"", format!("3\t{name}\n3\t{name}\n6\ttotal\n").as_bytes());
    let denied = run(&["du", "--kujo-untrusted", "-b", name], b"");
    assert_eq!(denied.status.code(), Some(1));
    assert!(denied.stdout.is_empty());
}

#[cfg(not(unix))]
#[test]
fn missing_identity_rejects_allocation_traversal_and_implicit_deduplication() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("leaf");
    std::fs::write(&file, b"abc").unwrap();
    let name = file.to_str().unwrap();
    for args in [
        vec!["du", name],
        vec!["du", "-b", dir.path().to_str().unwrap()],
        vec!["du", "-b", name, name],
    ] {
        let result = run(&args, b"");
        assert_eq!(result.status.code(), Some(1), "{args:?}");
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("filesystem identity unavailable"));
    }
}
