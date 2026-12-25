#![forbid(unsafe_code)]

use std::{fs, process::Command};

#[test]
fn zero_gate_checks_new_files_macros_and_tokenization_failures() {
    let root = std::env::temp_dir().join(format!("kujo-inventory-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let result = std::panic::catch_unwind(|| {
        assert!(Command::new("git")
            .current_dir(&root)
            .args(["init", "-q"])
            .status()
            .unwrap()
            .success());
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/jit.rs"), "fn main() {} // unsafe {}").unwrap();
        let scan = || {
            Command::new(env!("CARGO_BIN_EXE_kujo-unsafe-inventory"))
                .current_dir(&root)
                .arg("--zero")
                .output()
                .unwrap()
        };
        assert!(scan().status.success());
        let new_file = root.join("build.rs");
        fs::write(&new_file, "macro_rules! m { () => { unsafe {} } }").unwrap();
        let output = scan();
        assert!(!output.status.success());
        assert!(String::from_utf8(output.stdout).unwrap().contains("build.rs"));
        fs::write(&new_file, "fn broken(").unwrap();
        let output = scan();
        assert!(!output.status.success());
        assert!(String::from_utf8(output.stderr).unwrap().contains("build.rs"));
    });
    fs::remove_dir_all(root).unwrap();
    result.unwrap();
}
