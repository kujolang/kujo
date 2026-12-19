use kujo::builtins;
use kujo::interpreter::{DictMap, Value};
use std::sync::Arc;

fn nested_json_array(depth: usize) -> String {
    let mut json = String::new();
    for _ in 0..depth {
        json.push('[');
    }
    json.push('0');
    for _ in 0..depth {
        json.push(']');
    }
    json
}

#[test]
fn parse_json_supports_all_json_root_value_kinds() {
    assert!(matches!(builtins::parse_json("null").expect("null root should parse"), Value::Null));
    assert!(matches!(
        builtins::parse_json("true").expect("bool root should parse"),
        Value::Bool(true)
    ));
    assert!(matches!(
        builtins::parse_json("42").expect("number root should parse"),
        Value::Int(42)
    ));
    assert!(matches!(
        builtins::parse_json("\"kujo\"").expect("string root should parse"),
        Value::Str(text) if text.as_ref() == "kujo"
    ));
    assert!(matches!(
        builtins::parse_json("[1,2,3]").expect("array root should parse"),
        Value::Array(values) if values.len() == 3
    ));

    let object =
        builtins::parse_json("{\"name\":\"kujo\",\"ok\":true}").expect("object root should parse");
    match object {
        Value::Dict(map) => {
            assert!(matches!(
                map.get("name"),
                Some(Value::Str(name)) if name.as_ref() == "kujo"
            ));
            assert!(matches!(map.get("ok"), Some(Value::Bool(true))));
        }
        other => panic!("expected parsed object to produce Value::Dict, got {other:?}"),
    }
}

#[test]
fn parse_json_invalid_input_reports_location() {
    let error = builtins::parse_json("{\"name\": }").expect_err("invalid json should fail");
    assert!(error.contains("line"), "expected line information, got: {error}");
    assert!(error.contains("column"), "expected column information, got: {error}");
}

#[test]
fn parse_json_rejects_excessive_input_size() {
    let within_file_io_limit = format!("\"{}\"", "x".repeat(2 * 1024 * 1024));
    assert!(
        builtins::parse_json(&within_file_io_limit).is_ok(),
        "JSON accepted by read_file should remain parseable"
    );

    let oversized = format!("\"{}\"", "x".repeat(kujo::runtime_limits::MAX_FILE_IO_BYTES));
    let error = builtins::parse_json(&oversized).expect_err("oversized json should fail");
    assert!(error.contains("maximum input size"), "expected size-limit error, got: {error}");
}

#[test]
fn parse_json_rejects_excessive_nesting_depth() {
    let too_deep = nested_json_array(80);
    let error = builtins::parse_json(&too_deep).expect_err("deep json should fail");
    assert!(error.contains("maximum nesting depth"), "expected depth-limit error, got: {error}");
}

#[test]
fn parse_json_validates_the_final_tree_at_the_exact_depth_limit() {
    assert!(builtins::parse_json(&nested_json_array(64)).is_ok());

    for (leaf, fits) in [("{}", true), ("[]", true), ("{\"x\":0}", false), ("[0]", false)] {
        let input = format!("{}{leaf}{}", "[".repeat(64), "]".repeat(64));
        if fits {
            assert!(builtins::parse_json(&input).is_ok(), "{leaf}");
        } else {
            assert_eq!(
                builtins::parse_json(&input).unwrap_err(),
                "JSON input exceeds maximum nesting depth of 64"
            );
        }
    }

    let deep = nested_json_array(64);
    let overwritten = format!("{{\"key\":{deep},\"key\":7}}");
    assert_eq!(
        builtins::to_json(&builtins::parse_json(&overwritten).unwrap()).unwrap(),
        r#"{"key":7}"#
    );
    let malformed = format!("{deep} [");
    assert!(builtins::parse_json(&malformed).unwrap_err().starts_with("JSON parse error:"));
}

#[test]
fn to_json_stringifies_primitive_and_nested_values() {
    assert_eq!(
        builtins::to_json(&Value::Bool(true)).expect("bool stringify should succeed"),
        "true"
    );

    let mut nested = DictMap::default();
    nested.insert(Arc::<str>::from("z"), Value::Int(26));
    nested
        .insert(Arc::<str>::from("a"), Value::Array(Arc::new(vec![Value::Int(1), Value::Int(2)])));

    let encoded = builtins::to_json(&Value::Dict(Arc::new(nested)))
        .expect("nested dict stringify should succeed");
    assert_eq!(encoded, "{\"a\":[1,2],\"z\":26}");
}

#[test]
fn to_json_rejects_non_finite_numbers() {
    let nan_error = builtins::to_json(&Value::Float(f64::NAN)).expect_err("NaN should fail");
    assert!(nan_error.contains("non-finite"), "expected non-finite float error, got: {nan_error}");

    let inf_error =
        builtins::to_json(&Value::Float(f64::INFINITY)).expect_err("infinity should fail");
    assert!(inf_error.contains("non-finite"), "expected non-finite float error, got: {inf_error}");
}

#[test]
fn to_json_rejects_unsupported_value_types() {
    let error = builtins::to_json(&Value::NativeFunction("print".to_string()))
        .expect_err("native function should not serialize to json");
    assert!(error.contains("Cannot convert"), "expected unsupported-type error, got: {error}");
}

#[test]
fn parse_json_rounds_decimal_values_correctly() {
    for source in [
        "9007199254740991.0",
        "-9007199254740991.0",
        "9.007199254740991e15",
        "0.1",
        "5e-324",
        "1.7976931348623157e308",
    ] {
        let expected: f64 = source.parse().unwrap();
        match builtins::parse_json(source).unwrap() {
            Value::Float(actual) => assert_eq!(actual.to_bits(), expected.to_bits(), "{source}"),
            other => panic!("expected float for {source}, got {other:?}"),
        }
    }
    for source in ["1e400", "-1e400"] {
        assert!(builtins::parse_json(source).is_err(), "{source}");
    }
    assert!(matches!(
        builtins::parse_json("9007199254740991").unwrap(),
        Value::Int(9007199254740991)
    ));
}

#[test]
fn json_precision_has_vm_interpreter_parity() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("json_precision.kujo");
    std::fs::write(
        &script,
        r#"
        for source in ["9007199254740991.0", "-9007199254740991.0", "9.007199254740991e15"] {
            print(to_int(parse_json(source)))
        }
        print(type(parse_json("9007199254740991")))
    "#,
    )
    .unwrap();
    assert_script_output_in_both_runtimes(
        &script,
        "9007199254740991\n-9007199254740991\n9007199254740991\nint",
    );
}

#[test]
fn jsonl_chunk_preserves_rows_and_resumes_at_the_next_byte() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("jsonl.kujo");
    let records = dir.path().join("records.jsonl");
    let first = "{\"id\":9,\"name\":\"café\",\"id\":1}\n\n";
    let second = "[null,true]";
    let total = first.len() + second.len();
    std::fs::write(&records, format!("{first}{second}")).unwrap();
    let path = serde_json::to_string(records.to_str().unwrap()).unwrap();
    let first_budget = total - 1;
    std::fs::write(
        &script,
        format!(
            "let first := jsonl_read_chunk({path}, 0, 10, {first_budget})\n\
             print(to_json(first))\n\
             print(to_json(jsonl_read_chunk({path}, first[\"offset\"], 10, 1024)))\n"
        ),
    )
    .unwrap();
    assert_script_output_in_both_runtimes(
        &script,
        &format!(
            "{{\"eof\":false,\"offset\":{},\"rows\":[{{\"id\":1,\"name\":\"café\"}}]}}\n\
             {{\"eof\":true,\"offset\":{total},\"rows\":[[null,true]]}}",
            first.len()
        ),
    );
}

fn assert_script_output_in_both_runtimes(script: &std::path::Path, expected: &str) {
    for interpreter in [false, true] {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_kujo"));
        command.arg("run").arg(script);
        if interpreter {
            command.arg("--interpreter");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), expected);
    }
}
