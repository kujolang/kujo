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
    let mut previous = None;
    for env in [&interpreter.env, &*globals.lock().unwrap()] {
        let get = |key| match env.get(key).unwrap() {
            Value::Bytes(b) => b,
            other => panic!("{other:?}"),
        };
        let sample = get("sample");
        assert_eq!(sample.len(), 73);
        assert_eq!(sample, get("repeated"));
        assert_ne!(sample, get("other"));
        assert!(get("empty").is_empty());
        assert_eq!(get("maximum").len(), 8_388_608);
        if let Some(expected) = previous {
            assert_eq!(sample, expected);
        }
        previous = Some(sample);
    }
}

#[test]
fn isolated_replay_and_length_boundaries() {
    check(
        r#"
        let seed := utf8_encode("0123456789abcdef0123456789abcdef")
        let empty := seeded_random_bytes(seed, 0)
        let sample := seeded_random_bytes(seed, 73)
        let other := seeded_random_bytes(utf8_encode("0123456789abcdef0123456789abcde0"), 73)
        set_random_seed(17)
        let repeated := seeded_random_bytes(seed, 73)
        clear_random_seed()
        let maximum := seeded_random_bytes(seed, 8388608)
        "#,
        true,
        None,
    );
}

#[test]
fn rejects_denied_calls_and_invalid_inputs() {
    let seed = r#"utf8_encode("0123456789abcdef0123456789abcdef")"#;
    check(&format!("seeded_random_bytes({seed}, 1)"), false, Some("--allow-random"));
    for length in ["-1", "8388609", "1.5"] {
        check(&format!("seeded_random_bytes({seed}, {length})"), true, Some("seeded_random_bytes"));
    }
    for bad in [
        r#""0123456789abcdef0123456789abcdef""#,
        r#"utf8_encode("0123456789abcdef0123456789abcde")"#,
        r#"utf8_encode("0123456789abcdef0123456789abcdef0")"#,
    ] {
        check(&format!("seeded_random_bytes({bad}, 0)"), true, Some("seeded_random_bytes"));
    }
}
