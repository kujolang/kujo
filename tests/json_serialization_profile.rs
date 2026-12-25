//! Opt-in allocation accounting for JSON serialization; no wall-clock assertions.
use kujo::interpreter::{DictMap, Value};
use std::sync::Arc;

#[path = "support/allocation.rs"]
mod allocation;

fn object(entries: Vec<(&str, Value)>) -> Value {
    let values: DictMap = entries.into_iter().map(|(key, value)| (key.into(), value)).collect();
    Value::Dict(Arc::new(values))
}

fn measure(rows: usize) -> (usize, usize, usize) {
    let coordinates = Value::Array(Arc::new(
        (0..rows)
            .map(|index| {
                object(vec![
                    ("x", Value::Float(0.12345678)),
                    ("y", Value::Float(0.23456789)),
                    ("z", Value::Float(0.34567891)),
                    ("name", Value::Str(Arc::new(format!("row {index}")))),
                    (
                        "opts",
                        object(vec![(
                            "1",
                            Value::Array(Arc::new(vec![Value::Int(1), Value::Bool(true)])),
                        )]),
                    ),
                ])
            })
            .collect(),
    ));
    let input = object(vec![
        ("coordinates", coordinates),
        ("info", Value::Str(Arc::new("some info".into()))),
    ]);

    // Initialize TLS before enabling accounting; exclude fixture creation,
    // assertions, parsing, printing and destruction of the result buffer.
    let snapshot = allocation::Snapshot::start();
    let result = kujo::builtins::to_json(&input);
    let measured = snapshot.finish();
    let (allocations, bytes) = measured;
    let text = result.unwrap();
    let decoded: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(decoded["coordinates"].as_array().unwrap().len(), rows);
    assert_eq!(decoded["coordinates"][rows - 1]["name"], format!("row {}", rows - 1));
    (allocations, bytes, text.len())
}

#[test]
fn serialization_allocation_budget_excludes_duplicate_map_ordering() {
    let rows = 1000;
    let (allocations, _, _) = measure(rows);
    // Each row contains two maps. Allow buffer growth and allocator overhead,
    // while rejecting a second ordering pass that allocates for each map.
    assert!(allocations < rows * 3 + 64, "serialization allocated {allocations} times");
}

#[test]
fn serialization_reports_the_first_invalid_dictionary_value_in_conversion_order() {
    let values = object(vec![
        ("z", Value::Array(Arc::new(vec![Value::Bytes(Arc::new(vec![1]))]))),
        ("a", Value::Float(f64::NAN)),
    ]);
    let numeric = Value::IntDict(Arc::new(
        [(10, Value::Float(f64::INFINITY)), (2, Value::Float(f64::NEG_INFINITY))]
            .into_iter()
            .collect(),
    ));
    for encode in [kujo::builtins::to_json, kujo::builtins::to_json_pretty] {
        assert_eq!(encode(&values).unwrap_err(), "Cannot convert non-finite float NaN to JSON");
        assert_eq!(encode(&numeric).unwrap_err(), "Cannot convert non-finite float -inf to JSON");
    }
}

#[test]
fn serialization_accepts_an_empty_array_at_the_depth_limit() {
    let mut empty = Value::array(vec![]);
    let mut populated = Value::array(vec![Value::Int(1)]);
    for _ in 0..64 {
        empty = Value::array(vec![empty]);
        populated = Value::array(vec![populated]);
    }
    assert!(kujo::builtins::to_json(&empty).is_ok());
    assert_eq!(
        kujo::builtins::to_json(&populated).unwrap_err(),
        "JSON value exceeds maximum nesting depth of 64"
    );
}

#[test]
#[ignore = "allocation diagnostic; run explicitly with --ignored --nocapture"]
fn profile_json_serialization_allocations() {
    for rows in [1, 100, 1000] {
        for repeat in 0..3 {
            let (allocations, bytes, output) = measure(rows);
            println!("rows={rows} repeat={repeat} allocations={allocations} requested_bytes={bytes} output_bytes={output}");
        }
    }
}
