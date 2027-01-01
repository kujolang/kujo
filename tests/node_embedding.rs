use kujo::embedding::Session;
use serde_json::json;
use std::fs;

#[test]
fn exact_modules_share_state_and_recover() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("helper.kujo"), "export func twice(n) { return n * 2 }").unwrap();
    let path = root.join("my.math ü.kujo");
    fs::write(
        &path,
        "from helper import twice
mut counter := 0
func hidden(n) { return twice(n) }
export func calculate(n) { return hidden(n) }
export func bump() { counter += 1 return counter }
export func current() { return counter }
export func stop() { exit(0) }",
    )
    .unwrap();
    let mut session = Session::new(root).unwrap();
    let manifest = session.inspect(&path).unwrap();
    assert_eq!(manifest["names"], json!(["bump", "calculate", "current", "stop"]));
    let id = session.instantiate(&path, manifest["digest"].as_str().unwrap()).unwrap();
    assert!(session.call(id, "hidden", json!([])).is_err());
    assert!(session.call(id, "stop", json!([])).unwrap_err().contains("CAPABILITY"));
    assert!(session.call(id, "calculate", json!([])).is_err());
    assert_eq!(session.call(id, "calculate", json!([["i", "42"]])).unwrap(), json!(["i", "84"]));
    assert_eq!(session.call(id, "bump", json!([])).unwrap(), json!(["i", "1"]));
    assert_eq!(session.call(id, "current", json!([])).unwrap(), json!(["i", "1"]));
}

#[test]
fn linking_is_inert_and_evaluation_checks_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.kujo");
    fs::write(&path, "exit(1) export func f() { return 1 }").unwrap();
    let mut session = Session::new(dir.path()).unwrap();
    let manifest = session.inspect(&path).unwrap();
    let digest = manifest["digest"].as_str().unwrap();
    assert!(session.instantiate(&path, digest).unwrap_err().contains("CAPABILITY"));
    fs::write(&path, "export func f() { return 2 }").unwrap();
    assert!(session.instantiate(&path, digest).is_err());
}
