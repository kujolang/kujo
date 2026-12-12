use kujo::interpreter::Value;
use kujo::module::ModuleLoader;
use std::fs;

#[test]
fn initializer_source_replacement_is_not_cached_as_the_replacement() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("rewriting_module.kujo");
    let replacement = "export answer := 222\n";
    fs::write(
        &path,
        format!(
            "write_file({}, {}, true)\nexport answer := 1\n",
            serde_json::to_string(path.to_str().unwrap()).unwrap(),
            serde_json::to_string(replacement).unwrap(),
        ),
    )
    .unwrap();
    let mut loader = ModuleLoader::new();
    loader.add_search_path(temp.path());
    assert!(matches!(loader.get_symbol("rewriting_module", "answer").unwrap(), Value::Int(1)));
    assert_eq!(fs::read_to_string(&path).unwrap(), replacement);
    assert!(matches!(loader.get_symbol("rewriting_module", "answer").unwrap(), Value::Int(222)));
}

#[test]
fn unchanged_source_reuses_evaluated_exports() {
    let temp = tempfile::tempdir().unwrap();
    let marker = temp.path().join("initialized.txt");
    fs::write(
        temp.path().join("stable_module.kujo"),
        format!(
            "append_file({}, \"initialized\\n\")\nexport answer := 42\n",
            serde_json::to_string(marker.to_str().unwrap()).unwrap(),
        ),
    )
    .unwrap();
    let mut loader = ModuleLoader::new();
    loader.add_search_path(temp.path());
    for _ in 0..3 {
        assert!(matches!(loader.get_symbol("stable_module", "answer").unwrap(), Value::Int(42)));
    }
    assert_eq!(fs::read_to_string(marker).unwrap(), "initialized\n");
}

#[test]
fn repeated_search_path_registration_refreshes_locked_package_discovery() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("initial_module.kujo"), "export answer := 1\n").unwrap();
    let mut loader = ModuleLoader::new();
    loader.add_search_path(temp.path());
    loader.get_symbol("initial_module", "answer").unwrap();

    let package = temp.path().join("kennel_packages/new-package");
    fs::create_dir_all(&package).unwrap();
    fs::write(package.join("newly_installed_module.kujo"), "export answer := 42\n").unwrap();
    fs::write(
        temp.path().join("kennel.lock"),
        "version = 1\n[[package]]\nname = \"new-package\"\ninstall_path = \"kennel_packages/new-package\"\n",
    )
    .unwrap();
    loader.add_search_path(temp.path());
    assert!(matches!(
        loader.get_symbol("newly_installed_module", "answer").unwrap(),
        Value::Int(42)
    ));
}

#[cfg(unix)]
#[test]
fn equal_size_and_mtime_do_not_hide_atomic_module_replacement() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("identity_module.kujo");
    let replacement = temp.path().join("staged.kujo");
    fs::write(&path, "export answer := 19\n").unwrap();
    fs::write(&replacement, "export answer := 91\n").unwrap();
    let original = path.metadata().unwrap();
    fs::File::options()
        .write(true)
        .open(&replacement)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(original.modified().unwrap()))
        .unwrap();

    let mut loader = ModuleLoader::new();
    loader.add_search_path(temp.path());
    assert!(matches!(loader.get_symbol("identity_module", "answer").unwrap(), Value::Int(19)));
    fs::rename(replacement, &path).unwrap();
    let updated = path.metadata().unwrap();
    assert_eq!(updated.len(), original.len());
    assert_eq!(updated.modified().unwrap(), original.modified().unwrap());
    assert!(matches!(loader.get_symbol("identity_module", "answer").unwrap(), Value::Int(91)));
}

#[test]
fn successful_initializer_can_remove_its_own_source() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("one_shot_module.kujo");
    fs::write(
        &path,
        format!(
            "delete_file({})\nexport answer := 42\n",
            serde_json::to_string(path.to_str().unwrap()).unwrap(),
        ),
    )
    .unwrap();
    let mut loader = ModuleLoader::new();
    loader.add_search_path(temp.path());
    assert!(matches!(loader.get_symbol("one_shot_module", "answer").unwrap(), Value::Int(42)));
    assert!(!path.exists());
    assert!(loader
        .get_symbol("one_shot_module", "answer")
        .unwrap_err()
        .message
        .contains("Module not found"));
}

#[test]
fn selective_import_uses_one_source_snapshot_in_both_runtimes() {
    let temp = tempfile::tempdir().unwrap();
    let replacement = "export first := 111\nexport second := 222\n";
    let initial = format!(
        "write_file(\"rewriting.kujo\", {}, true)\nexport first := 1\nexport second := 2\n",
        serde_json::to_string(replacement).unwrap(),
    );
    fs::write(
        temp.path().join("main.kujo"),
        concat!(
            "from rewriting import first, second\n",
            "print([first, second])\n",
            "from rewriting import first, second\n",
            "print([first, second])\n",
        ),
    )
    .unwrap();
    for interpreter in [false, true] {
        fs::write(temp.path().join("rewriting.kujo"), &initial).unwrap();
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.current_dir(temp.path()).args(["run", "main.kujo"]);
        if interpreter {
            command.arg("--interpreter");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().lines().collect::<Vec<_>>(),
            ["[1, 2]", "[111, 222]"]
        );
    }
}
