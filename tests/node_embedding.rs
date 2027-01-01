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

#[test]
fn application_root_and_module_limits_are_enforced() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("app");
    fs::create_dir(&root).unwrap();
    let outside = dir.path().join("outside.kujo");
    fs::write(&outside, "export func f() { return 1 }").unwrap();
    let mut session = Session::new(&root).unwrap();
    assert!(session.inspect(&outside).is_err());
    let path = root.join("entry.kujo");
    fs::write(&path, [0xff]).unwrap();
    assert!(session.inspect(&path).is_err());
    fs::write(&path, " ".repeat(1048577)).unwrap();
    assert!(session.inspect(&path).is_err());
    fs::write(&path, "import outside").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, root.join("outside.kujo")).unwrap();
    let manifest = session.inspect(&path).unwrap();
    assert!(session.instantiate(&path, manifest["digest"].as_str().unwrap()).is_err());
    for i in 0..65 {
        fs::write(
            root.join(format!("m{i}.kujo")),
            if i == 64 { String::new() } else { format!("import m{}", i + 1) },
        )
        .unwrap();
    }
    let path = root.join("m0.kujo");
    let manifest = session.inspect(&path).unwrap();
    let err = session.instantiate(&path, manifest["digest"].as_str().unwrap()).unwrap_err();
    assert!(err.contains("depth exceeds 64"), "{err}");
}

#[test]
fn directory_and_dotted_imports_use_the_same_pinned_module() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("pkg")).unwrap();
    let shared = root.join("pkg/state.kujo");
    fs::write(&shared, "mut n := 0 export func bump() { n += 1 return n }").unwrap();
    let entry = root.join("main.kujo");
    fs::write(&entry, "from pkg.state import bump export func nextValue() { return bump() }")
        .unwrap();
    let mut session = Session::new(root).unwrap();
    let manifest = session.inspect(&entry).unwrap();
    let id = session.instantiate(&entry, manifest["digest"].as_str().unwrap()).unwrap();
    assert_eq!(session.call(id, "nextValue", json!([])).unwrap(), json!(["i", "1"]));
    fs::write(&shared, "exit(7)").unwrap();
    let manifest = session.inspect(&shared).unwrap();
    let shared_id = session.instantiate(&shared, manifest["digest"].as_str().unwrap()).unwrap();
    assert_eq!(session.call(shared_id, "bump", json!([])).unwrap(), json!(["i", "2"]));
}
