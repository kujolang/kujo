#![cfg(unix)]

use kujo::interpreter::{Interpreter, RuntimeCapabilityPolicy, Value};
use std::fs::File;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::sync::Arc;

#[test]
fn private_spool_sync_error_is_distinct_and_never_publishes() {
    let dir = std::env::temp_dir().join(format!("kujo-mail-sync-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("message.eml");
    let mut runtime = Interpreter::new();
    let handle = runtime.call_native_function_impl(
        "io_private_spool_open",
        &[Value::Str(Arc::new(path.display().to_string())), Value::Int(128), Value::Int(384)],
    );
    let Value::PrivateSpool { spool, .. } = &handle else { panic!("expected spool") };
    // A socket cannot be synced. No process-wide fault injection is needed.
    let (socket, _peer) = UnixStream::pair().unwrap();
    let descriptor: OwnedFd = socket.into();
    spool.lock().unwrap().as_mut().unwrap().file = Some(File::from(descriptor));
    let mut denied = Interpreter::with_capability_policy(RuntimeCapabilityPolicy::restricted());
    let name = "io_private_spool_try_finish";
    let result = denied.call_native_function_impl(name, std::slice::from_ref(&handle));
    assert!(matches!(result, Value::Error(s) if s.contains("filesystem-write")));
    let result = runtime.call_native_function_impl(name, &[handle]);
    let Value::Dict(receipt) = result else { panic!("missing failure receipt") };
    assert!(matches!(receipt.get("failure"), Some(Value::Str(s)) if s.as_str() == "file_sync"));
    for field in ["verified", "published"] {
        assert!(matches!(receipt.get(field), Some(Value::Bool(false))));
    }
    assert!(!path.exists());
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn mail_receipts_run_in_vm_and_interpreter() {
    use kujo::compiler::Compiler;
    use kujo::lexer::tokenize;
    use kujo::parser::Parser;
    use kujo::vm::{VmExecutionResult, VM};
    use std::sync::Mutex;

    let source = include_str!("private_spool_receipt_test.kujo");
    let mut parser = Parser::new(tokenize(source).unwrap());
    let program = parser.parse();
    let mut interpreter = Interpreter::new();
    interpreter.eval_stmts(&program);
    assert!(!matches!(interpreter.return_value, Some(Value::Error(_))));
    let mut vm = VM::new();
    vm.set_globals(Arc::new(Mutex::new(Interpreter::new().env)));
    let chunk = Compiler::new().compile(&program).unwrap();
    assert!(matches!(vm.execute_until_suspend(chunk).unwrap(), VmExecutionResult::Completed));
}
