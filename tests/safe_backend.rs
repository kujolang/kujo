#![forbid(unsafe_code)]

use kujo::{compiler::Compiler, lexer, parser::Parser, vm::VM};
use std::process::Command;

#[test]
fn safe_backend_is_default_and_switching_clears_its_cache() {
    let tokens=lexer::tokenize_with_file(
        "func branch(n) { if n < 2 { return n } return branch(n - 2) + branch(n - 1) } assert_equal(branch(10), 55)",
        None,
    ).unwrap();
    let source = Parser::new(tokens).parse_with_diagnostics();
    assert!(source.diagnostics.is_empty());
    let chunk = Compiler::new().compile(&source.stmts).unwrap();
    let mut vm = VM::new_for_script();
    assert_eq!(vm.safe_backend_calls(), 0);
    assert!(!vm.jit_enabled());
    vm.execute(chunk.clone()).unwrap();
    assert_eq!(vm.safe_backend_calls(), 1);
    vm.set_jit_enabled(false);
    assert_eq!(vm.safe_backend_calls(), 0);
    vm.enable_safe_backend();
    vm.execute(chunk).unwrap();
    assert_eq!(vm.safe_backend_calls(), 1);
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

#[test]
fn direct_index_sum_checks_the_runtime_input_before_fusing() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("indexed.kujo");
    std::fs::write(
        &path,
        r#"
        func fold(items, n) {
            mut i := 0
            mut sum := 0
            while i < n { sum += items[i] i += 1 }
            return sum
        }
        assert_equal(fold([5,8,9], 3), 22)
        assert_equal(fold([1.25,2.5], 2), 3.75)
        assert_equal(fold([], -1), 0)
        mut map := {}
        map[0] := 9
        map[1] := 3
        assert_equal(fold(map, 2), 12)
        mut caught := 0
        try { fold([4], 2) } except e { caught += 1 }
        try { fold([9223372036854775807, 1], 2) } except e { caught += 1 }
        assert_equal(caught, 2)
        assert_equal(fold([3,4], 2), 7)
        print("PASS")
    "#,
    )
    .unwrap();
    for mode in ["--vm", "--safe-backend", "--jit", "--interpreter"] {
        let out = Command::new(env!("CARGO_BIN_EXE_kujo"))
            .args(["run", mode])
            .arg(&path)
            .output()
            .unwrap();
        assert!(out.status.success(), "{mode}: {out:?}");
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "PASS");
    }
}

#[test]
fn detached_direct_calls_deny_host_effects_and_clear_old_results() {
    use kujo::interpreter::Value;
    use kujo::jit::{JitCompiler, VMContext};
    let text = "func probe(x) { if x > 0 { return time_ns() } return x } return probe";
    let mut parser = Parser::new(lexer::tokenize(text).unwrap());
    let chunk = Compiler::new().compile(&parser.parse()).unwrap();
    let Value::BytecodeFunction { chunk, .. } = VM::new().execute(chunk).unwrap() else {
        panic!("expected a bytecode function")
    };
    let mut backend = JitCompiler::new().unwrap();
    let entry = backend.compile_function_with_direct_arg(&chunk, "probe").unwrap();
    let mut ctx = VMContext::new(None, None, None);
    assert_eq!(backend.invoke_compiled_fn_with_arg(entry, &mut ctx, -1), -1);
    assert!(ctx.has_return_value);
    backend.invoke_compiled_fn_with_arg(entry, &mut ctx, 1);
    assert!(!ctx.has_return_value);
    assert!(ctx.runtime_error.is_some());
    assert_eq!(backend.invoke_compiled_fn_with_arg(entry, &mut ctx, -3), -3);
    assert!(ctx.runtime_error.is_none());
}
