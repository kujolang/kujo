#![cfg(unix)]

#[cfg(not(debug_assertions))]
mod enabled {
    use std::fs;
    use std::os::unix::fs::{symlink, PermissionsExt};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    struct Fixture {
        root: tempfile::TempDir,
        script: PathBuf,
        cache: PathBuf,
    }

    impl Fixture {
        fn new(source: &str) -> Self {
            let root = tempfile::tempdir().unwrap();
            let script = root.path().join("example.kujo");
            let cache = root.path().join("cache");
            fs::create_dir(&cache).unwrap();
            chmod(&cache, 0o700);
            fs::write(&script, source).unwrap();
            Self { root, script, cache }
        }
        fn cmd(&self) -> Command {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_kujo"));
            cmd.current_dir(self.root.path()).env("KUJO_BYTECODE_CACHE", &self.cache).arg("run");
            cmd
        }
        fn measure(&self, flags: &[&str], hit: bool, expected: &[u8]) {
            let report = self.root.path().join("report");
            let out = self
                .cmd()
                .args(flags)
                .arg("--measurements")
                .arg(&report)
                .arg(&self.script)
                .output()
                .unwrap();
            success(out, expected);
            let data: serde_json::Value =
                serde_json::from_slice(&fs::read(&report).unwrap()).unwrap();
            fs::remove_file(report).unwrap();
            let ns = data["counters"]["bytecode_compile_wall_ns"].as_u64().unwrap();
            assert_eq!(ns == 0, hit, "compile took {ns} ns, expected hit={hit}");
        }
        fn entries(&self) -> Vec<PathBuf> {
            fs::read_dir(&self.cache).unwrap().map(|e| e.unwrap().path()).collect()
        }
    }

    fn chmod(path: &Path, mode: u32) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }
    fn success(out: Output, expected: &[u8]) {
        assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
        assert_eq!(out.stdout, expected);
    }

    #[test]
    fn cold_hit_source_change_corruption_and_disable() {
        let f = Fixture::new("func twice(x) { return x * 2 }\nprint(twice(21))\n");
        success(
            f.cmd().env_remove("KUJO_BYTECODE_CACHE").arg(&f.script).output().unwrap(),
            b"42\n",
        );
        assert!(f.entries().is_empty());
        f.measure(&[], false, b"42\n");
        f.measure(&[], true, b"42\n");
        let path = f.entries().pop().unwrap();
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        let original = fs::read(&path).unwrap();
        fs::write(&path, &original[..12]).unwrap();
        f.measure(&[], false, b"42\n");
        assert_eq!(fs::read(&path).unwrap(), original);
        let mut broken = original.clone();
        *broken.last_mut().unwrap() ^= 1;
        fs::write(&path, broken).unwrap();
        f.measure(&[], false, b"42\n");
        f.measure(&[], true, b"42\n");
        fs::write(&f.script, "func twice(x) { return x * 3 }\nprint(twice(21))\n").unwrap();
        f.measure(&[], false, b"63\n");
        f.measure(&[], true, b"63\n");
        fs::write(&f.script, vec![b' '; 1_048_577]).unwrap();
        assert_eq!(f.cmd().arg(&f.script).output().unwrap().status.code(), Some(3));
    }

    #[test]
    fn permissions_links_and_restricted_runs_bypass_cached_code() {
        let f = Fixture::new("print(42)\n");
        f.measure(&["--untrusted"], false, b"42\n");
        f.measure(&["--allow-fs-read"], false, b"42\n");
        assert!(f.entries().is_empty());
        chmod(&f.cache, 0o755);
        f.measure(&[], false, b"42\n");
        assert!(f.entries().is_empty());
        chmod(&f.cache, 0o700);
        f.measure(&[], false, b"42\n");
        f.measure(&[], true, b"42\n");
        f.measure(&["--untrusted"], false, b"42\n");
        chmod(&f.cache, 0o500);
        f.measure(&[], false, b"42\n");
        chmod(&f.cache, 0o700);
        let slot = f.entries().pop().unwrap();
        let target = f.root.path().join("outside");
        fs::rename(&slot, &target).unwrap();
        let bytes = fs::read(&target).unwrap();
        symlink(&target, &slot).unwrap();
        f.measure(&[], false, b"42\n");
        assert_eq!(fs::read(target).unwrap(), bytes);
    }

    #[test]
    fn cached_multi_symbol_import_reads_one_current_module() {
        let f = Fixture::new("from payload import a, b\nprint(a + b)\n");
        let dep = f.root.path().join("payload.kujo");
        fs::write(&dep, "export a := 20\nexport b := 22\n").unwrap();
        f.measure(&[], false, b"42\n");
        fs::write(&dep, "export a := 10\nexport b := 11\n").unwrap();
        f.measure(&[], true, b"21\n");
    }

    #[test]
    fn import_resolution_and_effects_are_live() {
        let f = Fixture::new("from payload import item\nprint(item())\n");
        let dep = f.root.path().join("payload.kujo");
        fs::write(&dep, "export func item() { return 23 }\n").unwrap();
        f.measure(&[], false, b"23\n");
        fs::write(&dep, "export func item() { return 24 }\n").unwrap();
        f.measure(&[], true, b"24\n");
        fs::remove_file(dep).unwrap();
        assert!(!f.cmd().arg(&f.script).output().unwrap().status.success());
        fs::write(&f.script, "print(read_file(\"text\"))\n").unwrap();
        fs::write(f.root.path().join("text"), "first").unwrap();
        f.measure(&[], false, b"first\n");
        fs::write(f.root.path().join("text"), "next").unwrap();
        f.measure(&[], true, b"next\n");
        let denied = f.cmd().arg("--untrusted").arg(&f.script).output().unwrap();
        assert_eq!(denied.status.code(), Some(4));
        assert!(String::from_utf8_lossy(&denied.stderr).contains("Capability denied"));
    }

    #[test]
    fn concurrent_publication_and_bounded_slots() {
        let f = Fixture::new("print(42)\n");
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| success(f.cmd().arg(&f.script).output().unwrap(), b"42\n"));
            }
        });
        f.measure(&[], true, b"42\n");
        for i in 100..170 {
            fs::write(&f.script, format!("print({i})\n")).unwrap();
            f.measure(&[], false, format!("{i}\n").as_bytes());
        }
        assert!(f.entries().len() <= 64);
    }

    #[test]
    fn closures_use_live_arguments_and_fresh_captures() {
        let f = Fixture::new(
        "func outer(x) {\n func inner(y) { return x + y }\n return inner(3)\n}\nprint(outer(parse_int(args()[0])))\n",
    );
        for (arg, expected, hit) in [("1", b"4\n", false), ("2", b"5\n", true)] {
            let report = f.root.path().join(arg);
            let out = f
                .cmd()
                .arg("--measurements")
                .arg(&report)
                .arg(&f.script)
                .arg(arg)
                .output()
                .unwrap();
            success(out, expected);
            let data: serde_json::Value =
                serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
            assert_eq!(data["counters"]["bytecode_compile_wall_ns"] == 0, hit);
        }
    }

    #[test]
    fn cached_runtime_errors_preserve_diagnostics_and_run_effects_once() {
        let f = Fixture::new("print(123)\nprint(missing_name)\n");
        for flags in [&[][..], &["--json-runtime-diagnostics"][..]] {
            let plain = f
                .cmd()
                .env_remove("KUJO_BYTECODE_CACHE")
                .args(flags)
                .arg(&f.script)
                .output()
                .unwrap();
            assert_eq!(plain.status.code(), Some(4));
            for _ in 0..2 {
                let output = f.cmd().args(flags).arg(&f.script).output().unwrap();
                assert_eq!(output, plain);
            }
            assert_eq!(f.entries().len(), 1);
        }
    }
}

#[cfg(debug_assertions)]
#[test]
fn debug_runs_skip_cache_and_keep_captured_stderr_clean() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let cache = root.path().join("cache");
    std::fs::create_dir(&cache).unwrap();
    std::fs::set_permissions(&cache, std::fs::Permissions::from_mode(0o700)).unwrap();
    let script = root.path().join("debug.kujo");
    std::fs::write(&script, "func twice(x) { return x * 2 }\nprint(twice(21))\n").unwrap();
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_kujo"));
    cmd.env_remove("KUJO_BYTECODE_CACHE").arg("run").arg(script);
    let expected = cmd.output().unwrap();
    assert!(expected.status.success());
    assert_eq!(expected.stdout, b"42\n");
    assert!(expected.stderr.is_empty());
    cmd.env("KUJO_BYTECODE_CACHE", &cache);
    assert_eq!(cmd.output().unwrap(), expected);
    assert_eq!(cmd.output().unwrap(), expected);
    assert_eq!(std::fs::read_dir(cache).unwrap().count(), 0);
}
