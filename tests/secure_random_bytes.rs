use kujo::compiler::Compiler;
use kujo::interpreter::{Interpreter, RuntimeCapabilityPolicy, Value};
use kujo::lexer::tokenize;
use kujo::parser::Parser;
use kujo::vm::VM;
use std::sync::{Arc, Mutex};

fn check(source: &str, grant: bool, error: Option<&str>) {
    let mut policy = RuntimeCapabilityPolicy::restricted();
    policy.random = grant;
    let parsed = Parser::new(tokenize(source).unwrap()).parse_with_diagnostics();
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let mut interpreter = Interpreter::with_capability_policy(policy.clone());
    let globals = Arc::new(Mutex::new(Interpreter::new().env));
    let mut vm = VM::new();
    vm.set_globals(globals.clone());
    vm.set_capability_policy(policy);
    let result = vm.execute(Compiler::new().compile(&parsed.stmts).unwrap());
    interpreter.eval_stmts(&parsed.stmts);
    if let Some(message) = error {
        assert!(result.unwrap_err().contains(message));
        let diagnostic = format!("{:?}", interpreter.return_value);
        assert!(diagnostic.contains(message), "{diagnostic}");
        return;
    }
    result.unwrap();
    assert!(interpreter.return_value.is_none());
    for env in [&interpreter.env, &*globals.lock().unwrap()] {
        let get = |key| match env.get(key).unwrap() {
            Value::Bytes(b) => b,
            other => panic!("{other:?}"),
        };
        assert!(get("empty").is_empty());
        assert_eq!(get("nonce").len(), 32);
        assert_eq!(get("next").len(), 32);
        assert_ne!(get("nonce"), get("next"));
    }
}

#[test]
fn binary_nonce_is_independent_of_replay_seed() {
    check("let empty := secure_random_bytes(0) set_random_seed(99) let nonce := secure_random_bytes(32) set_random_seed(99) let next := secure_random_bytes(32)", true, None);
}

#[test]
fn disabled_and_invalid_requests_fail() {
    check("secure_random_bytes(32)", false, Some("--allow-random"));
    for arg in ["-1", "8388609", "1.5"] {
        check(&format!("secure_random_bytes({arg})"), true, Some("secure_random_bytes"));
    }
}
