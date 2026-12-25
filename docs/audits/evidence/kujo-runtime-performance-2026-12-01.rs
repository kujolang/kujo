use kujo::docgen::{gaps::build_gaps, model::*};
use kujo::interpreter::{Interpreter, Value};
use std::collections::{hash_map::DefaultHasher, BTreeMap};
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::time::Instant;

// Original process-wide instrumentation and published data are preserved at 8cf4158f.
// This single-threaded driver reports allocation requests on its calling thread.
#[path = "../../../tests/support/allocation.rs"]
mod allocation;

fn measure<T>(work: impl FnOnce() -> T, digest: impl FnOnce(T) -> String) {
    let before = allocation::Snapshot::start();
    let start = Instant::now();
    let result = work();
    let elapsed = start.elapsed().as_secs_f64() * 1_000.0;
    let (allocations, bytes) = before.finish();
    let mut hasher = DefaultHasher::new();
    digest(result).hash(&mut hasher);
    println!("{elapsed:.3},{allocations},{bytes},{:016x}", hasher.finish());
}

fn main() {
    let mut args = std::env::args().skip(1);
    let workload = args.next().expect("provide a workload");
    let large = args.next().as_deref() == Some("--large");
    let mut runtime = Interpreter::new();
    match workload.as_str() {
        "lint" => {
            let count = if large { 8_000 } else { 2_000 };
            let source = "print(read_file(\"build.json\"))\n".repeat(count);
            measure(
                || kujo::linter::lint_source(&source),
                |result| {
                    assert_eq!(result.len(), count);
                    format!("{result:?}")
                },
            );
        }
        "docgen" => {
            let count = if large { 2_400 } else { 600 };
            let source =
                (0..count).map(|i| format!("func handler_{i}() {{ return {i} }}\n\n")).collect();
            let sources = BTreeMap::from([("source.kujo".into(), source)]);
            let mut project = DocProject {
                name: None,
                root: ".".into(),
                languages: vec!["kujo".into()],
                modules: vec![],
                gaps: vec![],
                diagnostics: vec![],
                symbols: (0..count)
                    .map(|i| {
                        let name = format!("handler_{i}");
                        DocSymbol {
                            id: name.clone(),
                            language: "kujo".into(),
                            kind: DocSymbolKind::Function,
                            name: name.clone(),
                            qualified_name: name,
                            signature: None,
                            visibility: DocVisibility::Public,
                            source_path: "source.kujo".into(),
                            line: 2 * i + 1,
                            docs: DocComment::default(),
                            examples: vec![],
                            gaps: vec![DocGapKind::MissingDocs],
                            parent: None,
                        }
                    })
                    .collect(),
            };
            measure(
                || {
                    build_gaps(&mut project, &sources);
                    project.gaps
                },
                |gaps| {
                    assert_eq!(gaps.len(), count);
                    assert!(gaps.iter().all(|gap| !gap.known_call_sites.is_empty()));
                    format!("{gaps:?}")
                },
            );
        }
        "markdown" => {
            let source = ("## Page title\n\nA paragraph with a **bold phrase** and [a link](/guide).\n\nPlain UTF-8 text including café.\n- first\n- second\n\n| A | B |\n| --- | --- |\n| c | d |\n\n").repeat(1500);
            let args = [Value::Str(Arc::new(source))];
            measure(
                || runtime.call_native_function_impl("render_markdown", &args),
                |result| match result {
                    Value::Str(text) => {
                        assert!(text.starts_with("<h2>Page title</h2>\n"));
                        (*text).clone()
                    }
                    error => panic!("{error:?}"),
                },
            );
        }
        "csv-rows" | "csv-records" | "csv-write" => {
            let body = "101,4.25,\"quoted, text\",café\r\n".repeat(18_000);
            let with_header = format!("id,value,description,locale\r\n{body}");
            let result_digest = |result: Result<Value, String>| {
                let output = result.unwrap();
                assert!(matches!(&output, Value::Array(rows) if rows.len() == 18000));
                kujo::builtins::to_json(&output).unwrap()
            };
            match workload.as_str() {
                "csv-rows" => measure(|| kujo::builtins::parse_csv_rows(&body), result_digest),
                "csv-records" => measure(|| kujo::builtins::parse_csv(&with_header), result_digest),
                _ => {
                    let input = kujo::builtins::parse_csv(&with_header).unwrap();
                    measure(
                        || kujo::builtins::to_csv(&input),
                        |result| {
                            let text = result.unwrap();
                            assert!(text.starts_with("description,id,locale,value\n"));
                            text
                        },
                    );
                }
            }
        }
        "vector" | "vector-zero" => {
            let args = [
                Value::Array(Arc::new((1..=16).map(Value::Int).collect())),
                Value::Array(Arc::new(
                    (0..16000)
                        .map(|row| {
                            Value::Array(Arc::new(
                                (1..=16).map(|col| Value::Int((row * col) % 131)).collect(),
                            ))
                        })
                        .collect(),
                )),
                Value::Int(if workload == "vector" { 20 } else { 0 }),
            ];
            measure(
                || runtime.call_native_function_impl("vec_top_k", &args),
                |result| {
                    assert!(
                        matches!(&result, Value::Array(rows) if rows.len() == if workload == "vector" { 20 } else { 0 })
                    );
                    kujo::builtins::to_json(&result).unwrap()
                },
            );
        }
        _ => panic!("unrecognized workload"),
    }
}
