//! Execution test for the wasm32 library build, run by `scripts/wasm-smoke.mjs`.
//! Every failed check panics, which stops the module and fails the script.
#![forbid(unsafe_code)]

use kujo::{
    compiler::Compiler,
    interpreter::{Interpreter, TestRunner, Value},
    lexer::tokenize_with_file,
    parser::Parser,
    type_checker::TypeChecker,
    vm::{VmExecutionResult, VM},
};

type Engine = fn(&str) -> Result<(), String>;
const ENGINES: [(&str, Engine); 2] = [("VM", run_vm), ("interpreter", run_interpreter)];

const PROGRAM: &str = r#"
func fib(n) {
    if n < 2 { return n }
    return fib(n - 1) + fib(n - 2)
}
struct Point { x, y }
p := Point { x: 3, y: 4 }
squares := map([1, 2, 3], func(n) { return n * n })
text := to_json({"fib": fib(15), "squares": squares, "sum": p.x + p.y})
if text != "{\"fib\":610,\"squares\":[1,4,9],\"sum\":7}" { throw("wrong result: " + text) }
if sha256("kujo") != sha256("ku" + "jo") { throw("wrong digest") }
set_random_seed(7)
first := [random(), random_int(1, 1000), random_choice([1, 2, 3]), random_id(8)]
set_random_seed(7)
if first != [random(), random_int(1, 1000), random_choice([1, 2, 3]), random_id(8)] {
    throw("seeded draws differ")
}
clear_random_seed()
if env("KUJO_SMOKE") != "" { throw("found an environment variable") }
if format_date(0, "YYYY-MM-DD") != "1970-01-01" { throw("wrong date") }
"#;

/// One call for every operation that needs something wasm32 does not have.
const UNSUPPORTED: &[&str] = &[
    "now()",
    "now_utc()",
    "now_unix()",
    "current_timestamp()",
    "performance_now()",
    "time_us()",
    "time_ns()",
    "random()",
    "random_int(1, 9)",
    "random_choice([1, 2])",
    "random_id(8)",
    "uuid_v4()",
    "secure_random_token(32)",
    "aes_encrypt(\"text\", \"key\")",
    "env_set(\"NAME\", \"value\")",
    "env_list()",
    "sleep(1)",
    "exit(0)",
    "read_file(\"input.txt\")",
    "write_file(\"output.txt\", \"text\")",
    "spawn_process([\"true\"])",
    "http_get(\"https://example.com\")",
    "db_connect(\"sqlite\", \"data.db\")",
    "parallel_map([1, 2], func(n) { return n })",
    "channel().receive()",
    "c := channel()\nfor i in range(100000) { c.send(1) }",
    "await nap()",
    "spawn { x := 1 }",
];

/// Arguments for calling every builtin. Most calls fail, none may panic.
const ARGUMENTS: &[&str] = &[
    "",
    "0",
    "-1",
    "1.5",
    "\"text\"",
    "[1, 2, 3]",
    "{\"a\": 1}",
    "null",
    "1, 2",
    "\"a\", \"b\"",
    "[1, 2], 1",
    "{\"a\": 1}, \"a\"",
    "[1, 2], func(x) { return x }",
    "1, 2, 3",
    "\"a\", \"b\", \"c\"",
    "\"a\", \"b\", {}",
];

fn parse(source: &str) -> Vec<kujo::ast::Stmt> {
    let tokens = tokenize_with_file(source, Some("smoke.kujo"))
        .unwrap_or_else(|errors| panic!("{}\n{source}", errors[0].message));
    let parsed = Parser::new(tokens).parse_with_diagnostics();
    if let Some(error) = parsed.diagnostics.first() {
        panic!("{}\n{source}", error.message);
    }
    parsed.stmts
}

fn run_vm(source: &str) -> Result<(), String> {
    let chunk = Compiler::new().compile(&parse(source))?;
    match VM::new_for_script().execute_until_suspend(chunk)? {
        VmExecutionResult::Completed => Ok(()),
        VmExecutionResult::Suspended { .. } => Err("the program was suspended".into()),
    }
}

fn run_interpreter(source: &str) -> Result<(), String> {
    let mut interpreter = Interpreter::new();
    interpreter.eval_stmts(&parse(source));
    match interpreter.return_value.take() {
        Some(Value::Error(message) | Value::ErrorObject { message, .. }) => Err(message),
        _ => Ok(()),
    }
}

fn expect_error(engine: &str, run: Engine, source: &str, expected: &str) {
    match run(source) {
        Err(message) if message.contains(expected) => {}
        result => panic!("{engine}: expected \"{expected}\", got {result:?}\n{source}"),
    }
}

fn main() {
    if !cfg!(target_family = "wasm") {
        eprintln!("kujo-wasm-smoke only runs on wasm32, see scripts/wasm-smoke.mjs");
        std::process::exit(2);
    }
    // The module imports nothing, so it cannot print. The script finds the
    // reason of a failure in memory, where this leaves it behind a marker.
    std::panic::set_hook(Box::new(|info| {
        let reason = info.to_string();
        std::mem::forget(["kujo-smoke-failure: ", &reason, "\0"].concat());
    }));

    if let Err(errors) = TypeChecker::new().check(&parse(PROGRAM)) {
        panic!("type checker: {}", errors[0].message);
    }

    let mut tests = TestRunner::new();
    tests.collect_tests(&parse("test \"adds\" { assert(1 + 1 == 2) }\n"));
    let report = tests.run_all(&Interpreter::new());
    assert_eq!((report.passed, report.total), (1, 1), "test runner");

    let recursion = "func down(n) { return down(n + 1) }\ndown(0)\n";
    expect_error("interpreter", run_interpreter, recursion, "depth of 32");
    // The VM makes a list of the numbers first, the interpreter counts.
    expect_error("VM", run_vm, "for i in 9223372036854775807 { break }\n", "unavailable on wasm32");

    for (engine, run) in ENGINES {
        // Recursion has to stop at a limit, before the host's call stack is full.
        // This goes first: code that already ran often needs less of that stack.
        for body in [
            "return down(n + 1) + 1",
            "for i in [1] { if n >= 0 { try { return [down(n + 1)] } except e { throw(e) } } }",
            "return map([n], func(x) { return down(x + 1) })",
        ] {
            let program = format!("func down(n) {{ {body} }}\ndown(0)\n");
            expect_error(engine, run, &program, "depth");
        }
        // Literals have a nesting limit too, because values print, compare and drop
        // recursively.
        for value in ["[v]", "{\"v\": v}"] {
            let program = format!("v := []\nfor i in range(9000) {{ v = {value} }}\n");
            expect_error(engine, run, &program, "nesting depth");
        }
        let nested = "v := []\nw := []\nfor i in range(500) { v = [v]\nw = [w] }\n\
                      if v != w || to_string(v) != to_string(w) { throw(\"different\") }\n";
        run(nested).unwrap_or_else(|error| panic!("{engine}: {error}"));

        // A long but ordinary expression still fits.
        let sum = format!("if {} != 200 {{ throw(\"wrong sum\") }}\n", ["1"; 200].join(" + "));
        run(&sum).unwrap_or_else(|error| panic!("{engine}: {error}"));

        run(PROGRAM).unwrap_or_else(|error| panic!("{engine}: {error}"));

        for call in UNSUPPORTED {
            let program = format!("async func nap() {{ return 1 }}\n{call}\n");
            expect_error(engine, run, &program, "unavailable on wasm32");
            let caught = format!(
                "async func nap() {{ return 1 }}\ncaught := false\n\
                 try {{ {call} }} except error {{ caught = true }}\n\
                 if !caught {{ throw(\"not caught\") }}\n"
            );
            run(&caught).unwrap_or_else(|error| panic!("{engine}: {call}: {error}"));
        }

        // Names with a dot, such as Promise.all, are not plain calls.
        for name in Interpreter::get_builtin_names().iter().filter(|name| !name.contains('.')) {
            let calls: String = ARGUMENTS
                .iter()
                .map(|arguments| format!("try {{ {name}({arguments}) }} except error {{ }}\n"))
                .collect();
            run(&calls).unwrap_or_else(|error| panic!("{engine}: {name}: {error}"));
        }
    }
}
