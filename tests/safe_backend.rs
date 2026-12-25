#![forbid(unsafe_code)]

use kujo::{compiler::Compiler, lexer, parser::Parser, vm::VM};
use std::process::Command;

#[test]
fn safe_backend_is_explicit_and_switching_clears_its_cache() {
    let tokens=lexer::tokenize_with_file(
        "func branch(n) { if n < 2 { return n } return branch(n - 2) + branch(n - 1) } assert_equal(branch(10), 55)",
        None,
    ).unwrap();
    let source = Parser::new(tokens).parse_with_diagnostics();
    assert!(source.diagnostics.is_empty());
    let chunk = Compiler::new().compile(&source.stmts).unwrap();
    let mut vm = VM::new_for_script();
    assert_eq!(vm.safe_backend_calls(), 0);
    vm.enable_safe_backend();
    assert!(!vm.jit_enabled());
    vm.execute(chunk).unwrap();
    assert_eq!(vm.safe_backend_calls(), 1);
    vm.set_jit_enabled(false);
    assert_eq!(vm.safe_backend_calls(), 0);
    #[cfg(feature = "runtime-jit")]
    {
        vm.set_jit_enabled(true);
        assert!(vm.jit_enabled());
        vm.enable_safe_backend();
        assert!(!vm.jit_enabled());
    }
}

#[test]
fn safe_cli_preserves_capability_denial_and_excludes_other_runtime_flags() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("policy.kujo");
    std::fs::write(&path, "print(time_ns())").unwrap();
    for flag in ["--jit", "--vm", "--auto-jit", "--interpreter", "--untrusted"] {
        let out = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", "--safe-backend", flag])
            .arg(&path)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(if flag == "--untrusted" { 4 } else { 2 }), "{out:?}");
    }
}
