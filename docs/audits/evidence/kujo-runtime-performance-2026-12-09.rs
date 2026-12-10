use kujo::formatter::{format_source, FormatterOptions};
use kujo::interpreter::{DictMap, Interpreter, Value};
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::{
    atomic::{AtomicUsize, Ordering::Relaxed},
    Arc,
};
use std::time::Instant;

struct Count;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        BYTES.fetch_add(size, Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static ALLOCATOR: Count = Count;

fn measure<T>(work: impl FnOnce() -> T, digest: impl FnOnce(T) -> String) {
    let before = (ALLOCATIONS.load(Relaxed), BYTES.load(Relaxed));
    let start = Instant::now();
    let result = work();
    let elapsed = start.elapsed().as_secs_f64() * 1_000.0;
    let allocations = ALLOCATIONS.load(Relaxed) - before.0;
    let bytes = BYTES.load(Relaxed) - before.1;
    let mut hasher = DefaultHasher::new();
    digest(result).hash(&mut hasher);
    println!("{elapsed:.3},{allocations},{bytes},{:016x}", hasher.finish());
}

fn main() {
    let workload = std::env::args().nth(1).expect("provide a workload");
    let mut runtime = Interpreter::new();
    match workload.as_str() {
        "format-document" | "format-wide" => {
            let document = workload == "format-document";
            let input = if document {
                "if true {\r\nprint(\"é#}\",a+b,\"🙂\\\"//{\",c??d) # }\r\n}\r\n".repeat(2_000)
            } else {
                let args =
                    (0..1500).map(|i| format!("\"café #{i} }}\",a+b*{i}")).collect::<Vec<_>>();
                format!("print({})\n", args.join(","))
            };
            let options = FormatterOptions::default();
            format_source("print(\"x\",a+b,c??d) # comment", &options);
            measure(
                || format_source(&input, &options),
                |output| {
                    assert_eq!(output.lines().count(), if document { 6_000 } else { 1 });
                    assert_eq!(output.matches(" + ").count(), if document { 2_000 } else { 1500 });
                    output
                },
            );
        }
        "schema-array" => {
            let row =
                kujo::builtins::parse_json(r#"{"name":"Kujo","count":42,"ready":true}"#).unwrap();
            let data = Value::Array(Arc::new(vec![row; 15_000]));
            let schema = kujo::builtins::parse_json(
                r#"{
                "type":"array","items":{"type":"object","required":["name","count","ready"],
                "properties":{"name":{"type":"string","minLength":2},"count":{"type":"integer",
                "minimum":0},"ready":{"type":"boolean"}}}
            }"#,
            )
            .unwrap();
            measure(
                || runtime.call_native_function_impl("json_schema_validate", &[data, schema]),
                |result| {
                    let json = kujo::builtins::to_json(&result).unwrap();
                    assert_eq!(json, r#"{"errors":[],"valid":true}"#);
                    json
                },
            );
        }
        "messages" => {
            let message = kujo::builtins::parse_json(
                r#"{"role":"assistant","content":"Café Kujo 🙂","name":"worker"}"#,
            )
            .unwrap();
            let history = Value::Array(Arc::new(vec![message; 80_000]));
            measure(
                || runtime.call_native_function_impl("ai_count_tokens", &[history]),
                |value| {
                    assert!(matches!(value, Value::Int(1_040_000)));
                    format!("{value:?}")
                },
            );
        }
        "dictionary" | "dictionary-fixed" | "schema-const-fixed" => {
            let pairs: Vec<_> = (0..8_000)
                .map(|index| (Arc::<str>::from(format!("key_{index}")), Value::Int(index)))
                .collect();
            let left = Value::dict(pairs.iter().cloned().collect::<DictMap>());
            let right = if workload == "dictionary" {
                Value::dict(pairs.into_iter().rev().collect())
            } else {
                let (keys, values) = pairs.into_iter().rev().unzip();
                Value::FixedDict { keys: Arc::new(keys), values: Arc::new(values) }
            };
            if workload == "schema-const-fixed" {
                let schema = Value::dict([(Arc::from("const"), right)].into_iter().collect());
                measure(
                    || runtime.call_native_function_impl("json_schema_validate", &[left, schema]),
                    |result| {
                        let json = kujo::builtins::to_json(&result).unwrap();
                        assert_eq!(json, r#"{"errors":[],"valid":true}"#);
                        json
                    },
                );
            } else {
                measure(
                    || Value::equals(&left, &right),
                    |equal| {
                        assert!(equal);
                        equal.to_string()
                    },
                );
            }
        }
        "unicode-cold" => {
            let texts: Vec<_> =
                (0..64).map(|_| Value::Str(Arc::new("aé🙂漢\u{301}".repeat(8_000)))).collect();
            measure(
                || {
                    let mut output = String::new();
                    for text in texts {
                        let result = runtime
                            .call_native_function_impl("char_at", &[text, Value::Int(31_002)]);
                        let Value::Str(value) = result else { panic!("expected string") };
                        output.push_str(&value);
                    }
                    output
                },
                |output| {
                    assert_eq!(output, "🙂".repeat(64));
                    output
                },
            );
        }
        "unicode" | "ascii" => {
            let segment = if workload == "ascii" { "abcde" } else { "aé🙂漢\u{301}" };
            let text = Value::Str(Arc::new(segment.repeat(8_000)));
            let count = 8_000;
            let indices = (0..count).map(|i| 25_000 + i * 97 % 14_990);
            measure(
                || {
                    let mut output = String::with_capacity(count as usize * 32);
                    for index in indices {
                        let character = runtime.call_native_function_impl(
                            "char_at",
                            &[text.clone(), Value::Int(index)],
                        );
                        let substring = runtime.call_native_function_impl(
                            "substring",
                            &[text.clone(), Value::Int(index), Value::Int(index + 5)],
                        );
                        let (Value::Str(character), Value::Str(substring)) = (character, substring)
                        else {
                            panic!("expected strings")
                        };
                        output.push_str(&character);
                        output.push_str(&substring);
                    }
                    output
                },
                |output| {
                    assert_eq!(output.chars().count(), count as usize * 6);
                    output
                },
            );
        }
        _ => panic!("unknown workload {workload}"),
    }
}
