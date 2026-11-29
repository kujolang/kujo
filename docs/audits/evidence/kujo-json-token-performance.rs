//! Paired timing harness. Link each copy against its revision's libkujo.rlib.
use kujo::builtins::to_json;
use kujo::interpreter::{DictMap, IntDictMap, Interpreter, Value};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::hint::black_box;
use std::sync::Arc;
use std::time::Instant;

fn object(entries: impl IntoIterator<Item = (Arc<str>, Value)>) -> Value {
    Value::Dict(Arc::new(entries.into_iter().collect::<DictMap>()))
}

fn text(value: impl Into<String>) -> Value {
    Value::Str(Arc::new(value.into()))
}

fn array(values: impl IntoIterator<Item = Value>) -> Value {
    Value::Array(Arc::new(values.into_iter().collect()))
}

fn rows() -> Value {
    array((0..1000).map(|index| {
        object([
            ("name".into(), text(format!("item {index}"))),
            ("count".into(), Value::Int(index)),
            ("active".into(), Value::Bool(index % 2 == 0)),
            ("tags".into(), array([text("report"), text("δοκιμή")])),
            ("options".into(), object([("ready".into(), Value::Bool(true))])),
        ])
    }))
}

fn messages() -> Value {
    array((0..2048).map(|index| {
        let role = match index {
            0 => "system",
            index if index % 2 == 0 => "assistant",
            _ => "user",
        };
        object([
            ("role".into(), text(role)),
            ("content".into(), text(format!("Follow-up and evidence for turn {index}."))),
            ("name".into(), text("")),
        ])
    }))
}

fn run_json(value: Value, repeats: usize) -> (u64, u128) {
    let output = to_json(&value).unwrap();
    let mut hasher = DefaultHasher::new();
    output.hash(&mut hasher);
    let start = Instant::now();
    for _ in 0..repeats {
        black_box(to_json(black_box(&value)).unwrap());
    }
    (hasher.finish(), start.elapsed().as_nanos())
}

fn run_tokens(name: &str, args: &[Value], repeats: usize) -> (u64, u128) {
    let mut interpreter = Interpreter::new();
    let output = interpreter.call_native_function_impl(name, args);
    assert!(matches!(output, Value::Int(_) | Value::Dict(_)), "{output:?}");
    let mut hasher = DefaultHasher::new();
    to_json(&output).unwrap().hash(&mut hasher);
    let start = Instant::now();
    for _ in 0..repeats {
        black_box(interpreter.call_native_function_impl(black_box(name), black_box(args)));
    }
    (hasher.finish(), start.elapsed().as_nanos())
}

fn main() {
    let workload = std::env::args().nth(1).expect("expected workload name");
    let (digest, elapsed) = match workload.as_str() {
        "json-rows" => run_json(rows(), 250),
        "json-wide-string" => run_json(
            object(
                (0..4096).rev().map(|index| (format!("column_{index}").into(), Value::Int(index))),
            ),
            400,
        ),
        "json-wide-integer" => run_json(
            Value::IntDict(Arc::new(
                (0..4096)
                    .rev()
                    .map(|index| (index - 2000, Value::Int(index)))
                    .collect::<IntDictMap>(),
            )),
            250,
        ),
        "json-array-control" => run_json(array((0..8192).map(Value::Int)), 500),
        "token-long-ascii" => {
            run_tokens("ai_count_tokens", &[text("abc123 ".repeat(180_000))], 600)
        }
        "token-long-mixed" => {
            run_tokens("ai_count_tokens", &[text("abc123 café 世界 🦀 ".repeat(65_000))], 400)
        }
        "token-short-control" => {
            run_tokens("ai_count_tokens", &[text("Ready for review.")], 400_000)
        }
        "context-keep" => run_tokens("ai_fit_context", &[messages(), Value::Int(i64::MAX)], 220),
        "context-trim" => run_tokens("ai_fit_context", &[messages(), Value::Int(2000)], 350),
        _ => panic!("unrecognized workload {workload}"),
    };
    println!("{workload}\t{digest:016x}\t{elapsed}");
}
