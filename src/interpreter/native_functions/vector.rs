// File: src/interpreter/native_functions/vector.rs
//
// Native vector math helpers for numeric Kujo arrays.

use crate::interpreter::{DictMap, Value};
use rayon::prelude::*;
use std::fmt::Display;
use std::sync::Arc;

const MAX_VECTOR_DIMENSIONS: usize = 100_000;
const MAX_MATRIX_ROWS: usize = 100_000;
const MAX_MATRIX_CELLS: usize = 5_000_000;
const VEC_TOP_K_PARALLEL_THRESHOLD: usize = 1024;

pub fn handle(name: &str, arg_values: &[Value]) -> Option<Value> {
    let result = match name {
        "vec_dot_int" => integer_dot(arg_values).unwrap_or_else(|e| e),
        "vec_dot" => handle_vec_dot(arg_values),
        "vec_norm" => handle_vec_norm(arg_values),
        "vec_normalize" => handle_vec_normalize(arg_values),
        "vec_cosine" => handle_vec_cosine(arg_values),
        "vec_top_k" => handle_vec_top_k(arg_values),
        _ => return None,
    };

    Some(result)
}

// Keep validation order and the float result contract. Validate first so a
// malformed component still takes precedence over a dimension error.
fn handle_vec_dot(args: &[Value]) -> Value {
    let [a, b] = args else {
        return Value::Error(format!("vec_dot() expects 2 arguments, got {}", args.len()));
    };
    fn checked<'a>(label: &str, v: &'a Value) -> Result<&'a [Value], Value> {
        let items = vector_values("vec_dot", label, v)?;
        for (i, item) in items.iter().enumerate() {
            finite_number("vec_dot", label, i, item)?;
        }
        Ok(items)
    }
    let left = match checked("a", a) {
        Ok(x) => x,
        Err(e) => return e,
    };
    let right = match checked("b", b) {
        Ok(x) => x,
        Err(e) => return e,
    };
    if left.len() != right.len() {
        return Value::Error(format!(
            "vec_dot() dimension mismatch: left has {} dimensions but right has {}",
            left.len(),
            right.len()
        ));
    }
    let scalar = |v: &Value| match v {
        Value::Int(n) => *n as f64,
        Value::Float(n) => *n,
        _ => unreachable!(),
    };
    let dot = left.iter().zip(right).map(|(a, b)| scalar(a) * scalar(b)).sum();
    ensure_finite("vec_dot", dot).map(Value::Float).unwrap_or_else(|e| e)
}

fn integer_dot(args: &[Value]) -> Result<Value, Value> {
    let [a, b] = args else {
        return Err(Value::Error(format!("vec_dot_int() expects 2 arguments, got {}", args.len())));
    };
    let left = vector_values("vec_dot_int", "a", a)?;
    let right = vector_values("vec_dot_int", "b", b)?;
    if left.len() != right.len() {
        return Err(Value::Error("vec_dot_int() dimension mismatch".into()));
    }
    let overflow = || Value::Error("vec_dot_int() integer overflow".into());
    let mut total = 0i128;
    for (i, (x, y)) in left.iter().zip(right).enumerate() {
        let (Value::Int(x), Value::Int(y)) = (x, y) else {
            return Err(Value::Error(format!(
                "vec_dot_int() expects integer components at index {i}"
            )));
        };
        total = total.checked_add(i128::from(*x) * i128::from(*y)).ok_or_else(overflow)?;
    }
    Ok(Value::Int(i64::try_from(total).map_err(|_| overflow())?))
}

fn handle_vec_norm(arg_values: &[Value]) -> Value {
    if arg_values.len() != 1 {
        return Value::Error(format!("vec_norm() expects 1 argument, got {}", arg_values.len()));
    }

    let vector = match numeric_vector("vec_norm", "a", &arg_values[0]) {
        Ok(vector) => vector,
        Err(error) => return error,
    };

    match norm_checked("vec_norm", &vector) {
        Ok(result) => Value::Float(result),
        Err(error) => error,
    }
}

fn handle_vec_normalize(arg_values: &[Value]) -> Value {
    if arg_values.len() != 1 {
        return Value::Error(format!(
            "vec_normalize() expects 1 argument, got {}",
            arg_values.len()
        ));
    }

    let vector = match numeric_vector("vec_normalize", "a", &arg_values[0]) {
        Ok(vector) => vector,
        Err(error) => return error,
    };

    let norm = ScaledNorm::new(&vector);
    if let Err(error) = ensure_finite("vec_normalize", norm.magnitude()) {
        return error;
    }
    if norm.scale == 0.0 {
        return Value::Array(Arc::new(vector.into_iter().map(|_| Value::Float(0.0)).collect()));
    }
    let normalized: Vec<Value> =
        vector.into_iter().map(|value| Value::Float((value / norm.scale) / norm.length)).collect();
    Value::Array(Arc::new(normalized))
}

fn handle_vec_cosine(arg_values: &[Value]) -> Value {
    if arg_values.len() != 2 {
        return Value::Error(format!("vec_cosine() expects 2 arguments, got {}", arg_values.len()));
    }

    let left = match numeric_vector("vec_cosine", "a", &arg_values[0]) {
        Ok(vector) => vector,
        Err(error) => return error,
    };
    let right = match numeric_vector("vec_cosine", "b", &arg_values[1]) {
        Ok(vector) => vector,
        Err(error) => return error,
    };

    match cosine_checked("vec_cosine", &left, &right) {
        Ok(result) => Value::Float(result),
        Err(error) => error,
    }
}

fn handle_vec_top_k(arg_values: &[Value]) -> Value {
    if arg_values.len() != 3 {
        return Value::Error(format!("vec_top_k() expects 3 arguments, got {}", arg_values.len()));
    }

    let query = match numeric_vector("vec_top_k", "query", &arg_values[0]) {
        Ok(vector) => vector,
        Err(error) => return error,
    };
    let k = non_negative_usize("vec_top_k", "k", &arg_values[2]);
    let score_rows = k.as_ref().is_ok_and(|k| *k > 0) && query.iter().any(|value| *value != 0.0);
    let (cells, row_count) = match numeric_matrix(&arg_values[1], query.len(), score_rows) {
        Ok(matrix) => matrix,
        Err(error) => return error,
    };
    let k = match k {
        Ok(k) => k,
        Err(error) => return error,
    };
    let limit = k.min(row_count);
    if limit == 0 {
        return Value::Array(Arc::new(Vec::new()));
    }
    let scored = if score_rows {
        let mut scored = top_k_scores(query, &cells);
        if scored.iter().any(|(_, score)| !score.is_finite()) {
            return Value::Error(
                "vec_top_k() score is not finite; reduce input magnitude".to_string(),
            );
        }
        let score_order = |left: &(usize, f64), right: &(usize, f64)| {
            right.1.total_cmp(&left.1).then_with(|| left.0.cmp(&right.0))
        };
        if limit < scored.len() {
            scored.select_nth_unstable_by(limit, score_order);
            scored.truncate(limit);
        }
        scored.sort_unstable_by(score_order);
        scored
    } else {
        (0..limit).map(|index| (index, 0.0)).collect()
    };

    let index_key = Arc::<str>::from("index");
    let score_key = Arc::<str>::from("score");
    let entries = scored
        .into_iter()
        .map(|(index, score)| {
            let mut map = DictMap::default();
            map.insert(Arc::clone(&index_key), Value::Int(index as i64));
            map.insert(Arc::clone(&score_key), Value::Float(score));
            Value::Dict(Arc::new(map))
        })
        .collect();
    Value::Array(Arc::new(entries))
}

fn top_k_scores(mut query: Vec<f64>, cells: &[f64]) -> Vec<(usize, f64)> {
    // Scale the query once. Each row still accumulates products in input order.
    let query_norm = ScaledNorm::new(&query);
    for value in &mut query {
        *value /= query_norm.scale;
    }
    let score = |(index, row): (usize, &[f64])| {
        let row_norm = ScaledNorm::new(row);
        if row_norm.scale == 0.0 {
            return (index, 0.0);
        }
        let scaled_dot: f64 = query.iter().zip(row).map(|(a, b)| a * (b / row_norm.scale)).sum();
        let cosine = (scaled_dot / (query_norm.length * row_norm.length)).clamp(-1.0, 1.0);
        (index, cosine)
    };
    let dimensions = query.len();
    if cells.len() / dimensions >= VEC_TOP_K_PARALLEL_THRESHOLD {
        cells.par_chunks_exact(dimensions).enumerate().map(score).collect()
    } else {
        cells.chunks_exact(dimensions).enumerate().map(score).collect()
    }
}

fn numeric_vector(
    function: &str,
    arg_name: impl Display + Copy,
    value: &Value,
) -> Result<Vec<f64>, Value> {
    vector_values(function, arg_name, value)?
        .iter()
        .enumerate()
        .map(|(index, value)| finite_number(function, arg_name, index, value))
        .collect()
}

fn vector_values<'a>(
    function: &str,
    arg_name: impl Display,
    value: &'a Value,
) -> Result<&'a [Value], Value> {
    let Value::Array(values) = value else {
        return Err(Value::Error(format!(
            "{function}() expects '{arg_name}' to be an array of finite numbers"
        )));
    };

    if values.len() > MAX_VECTOR_DIMENSIONS {
        return Err(Value::Error(format!(
            "{function}() '{arg_name}' exceeds vector dimension limit ({MAX_VECTOR_DIMENSIONS})"
        )));
    }

    Ok(values)
}

fn numeric_matrix(
    value: &Value,
    expected_dimensions: usize,
    score_rows: bool,
) -> Result<(Vec<f64>, usize), Value> {
    let function = "vec_top_k";
    let arg_name = "matrix";
    let Value::Array(rows) = value else {
        return Err(Value::Error(format!(
            "{function}() expects '{arg_name}' to be an array of numeric arrays"
        )));
    };

    if rows.len() > MAX_MATRIX_ROWS {
        return Err(Value::Error(format!(
            "{function}() '{arg_name}' exceeds matrix row limit ({MAX_MATRIX_ROWS})"
        )));
    }
    if expected_dimensions > 0 && rows.len().saturating_mul(expected_dimensions) > MAX_MATRIX_CELLS
    {
        return Err(Value::Error(format!(
            "{function}() '{arg_name}' exceeds matrix cell limit ({MAX_MATRIX_CELLS})"
        )));
    }

    let total_cells = rows.len() * expected_dimensions;
    let mut cells = Vec::new();
    for (row_index, row) in rows.iter().enumerate() {
        let values = vector_values(function, format_args!("{arg_name}[{row_index}]"), row)?;
        let dimensions_match = values.len() == expected_dimensions;
        let numbers = values.iter().enumerate().map(|(index, value)| {
            finite_number(function, format_args!("{arg_name}[{row_index}]"), index, value)
        });
        if score_rows && dimensions_match {
            let required = cells.len() + expected_dimensions;
            if cells.capacity() < required {
                let capacity = cells.capacity().saturating_mul(2).max(required).min(total_cells);
                cells.reserve_exact(capacity - cells.len());
            }
            for number in numbers {
                cells.push(number?);
            }
        } else {
            for number in numbers {
                number?;
            }
        }
        if !dimensions_match {
            return Err(Value::Error(format!(
                "{function}() dimension mismatch: query has {expected_dimensions} dimensions but matrix row {row_index} has {}",
                values.len()
            )));
        }
    }
    Ok((cells, rows.len()))
}

fn finite_number(
    function: &str,
    vector_name: impl Display,
    index: usize,
    value: &Value,
) -> Result<f64, Value> {
    let number = match value {
        Value::Int(n) => *n as f64,
        Value::Float(n) => *n,
        _ => {
            return Err(Value::Error(format!(
                "{function}() expects {vector_name}[{index}] to be a finite number"
            )))
        }
    };

    if !number.is_finite() {
        return Err(Value::Error(format!(
            "{function}() expects {vector_name}[{index}] to be finite"
        )));
    }

    Ok(number)
}

fn non_negative_usize(function: &str, arg_name: &str, value: &Value) -> Result<usize, Value> {
    match value {
        // A count beyond the address space still means all available rows.
        Value::Int(n) if *n >= 0 => Ok(usize::try_from(*n).unwrap_or(usize::MAX)),
        _ => {
            let actual = match value {
                Value::Float(n) => format!("float ({n:?})"),
                Value::Int(n) => format!("int ({n})"),
                other => super::super::Interpreter::value_type_name(other).to_owned(),
            };
            Err(Value::Error(format!(
                "{function}() expects '{arg_name}' to be a non-negative integer (argument 3), got {actual}. The count is capped at the number of rows."
            )))
        }
    }
}

fn norm_checked(function: &str, vector: &[f64]) -> Result<f64, Value> {
    ensure_finite(function, ScaledNorm::new(vector).magnitude())
}

fn cosine_checked(function: &str, left: &[f64], right: &[f64]) -> Result<f64, Value> {
    if left.len() != right.len() {
        return Err(Value::Error(format!(
            "{function}() dimension mismatch: left has {} dimensions but right has {}",
            left.len(),
            right.len()
        )));
    }
    ensure_finite(function, cosine_raw(left, right))
}

#[derive(Clone, Copy)]
struct ScaledNorm {
    scale: f64,
    length: f64,
}

impl ScaledNorm {
    fn new(vector: &[f64]) -> Self {
        let scale = vector.iter().fold(0.0_f64, |maximum, value| maximum.max(value.abs()));
        let length = if scale == 0.0 {
            0.0
        } else {
            vector.iter().map(|value| (value / scale).powi(2)).sum::<f64>().sqrt()
        };
        Self { scale, length }
    }

    fn magnitude(self) -> f64 {
        self.scale * self.length
    }
}

fn cosine_raw(left: &[f64], right: &[f64]) -> f64 {
    cosine_with_norms(left, right, ScaledNorm::new(left), ScaledNorm::new(right))
}

fn cosine_with_norms(left: &[f64], right: &[f64], a: ScaledNorm, b: ScaledNorm) -> f64 {
    if a.scale == 0.0 || b.scale == 0.0 {
        return 0.0;
    }
    let scaled_dot: f64 =
        left.iter().zip(right).map(|(left, right)| (left / a.scale) * (right / b.scale)).sum();
    (scaled_dot / (a.length * b.length)).clamp(-1.0, 1.0)
}

fn ensure_finite(function: &str, value: f64) -> Result<f64, Value> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Value::Error(format!("{function}() result is not finite; reduce input magnitude")))
    }
}

#[cfg(test)]
mod tests {
    use super::{cosine_raw, handle, top_k_scores, VEC_TOP_K_PARALLEL_THRESHOLD};
    use crate::interpreter::Value;
    use std::sync::Arc;

    fn arr(values: &[f64]) -> Value {
        Value::Array(Arc::new(values.iter().map(|value| Value::Float(*value)).collect()))
    }

    fn int_arr(values: &[i64]) -> Value {
        Value::Array(Arc::new(values.iter().map(|value| Value::Int(*value)).collect()))
    }

    fn matrix(rows: Vec<Value>) -> Value {
        Value::Array(Arc::new(rows))
    }

    fn expect_float(value: Value) -> f64 {
        match value {
            Value::Float(value) => value,
            other => panic!("expected float, got {other:?}"),
        }
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() <= 1e-9, "expected {expected}, got {actual}");
    }

    #[test]
    fn vector_dot_norm_cosine_and_normalize_are_numerically_correct() {
        let dot = handle("vec_dot", &[int_arr(&[1, 2, 3]), arr(&[4.0, 5.0, 6.0])]).unwrap();
        assert_close(expect_float(dot), 32.0);

        let norm = handle("vec_norm", &[arr(&[3.0, 4.0])]).unwrap();
        assert_close(expect_float(norm), 5.0);

        let cosine = handle("vec_cosine", &[arr(&[1.0, 1.0]), arr(&[1.0, 0.0])]).unwrap();
        assert_close(expect_float(cosine), std::f64::consts::FRAC_1_SQRT_2);

        let normalized = handle("vec_normalize", &[arr(&[3.0, 4.0])]).unwrap();
        match normalized {
            Value::Array(values) => {
                assert_close(expect_float(values[0].clone()), 0.6);
                assert_close(expect_float(values[1].clone()), 0.8);
            }
            other => panic!("expected normalized array, got {other:?}"),
        }
    }

    #[test]
    fn vector_cosine_handles_orthogonal_identical_and_zero_vectors() {
        let orthogonal = handle("vec_cosine", &[arr(&[1.0, 0.0]), arr(&[0.0, 1.0])]).unwrap();
        assert_close(expect_float(orthogonal), 0.0);

        let identical = handle("vec_cosine", &[arr(&[2.0, 2.0]), arr(&[2.0, 2.0])]).unwrap();
        assert_close(expect_float(identical), 1.0);

        let zero = handle("vec_cosine", &[arr(&[0.0, 0.0]), arr(&[2.0, 2.0])]).unwrap();
        assert_close(expect_float(zero), 0.0);

        let normalized_zero = handle("vec_normalize", &[arr(&[0.0, 0.0])]).unwrap();
        match normalized_zero {
            Value::Array(values) => {
                assert!(values.iter().all(|value| matches!(value, Value::Float(0.0))));
            }
            other => panic!("expected normalized zero array, got {other:?}"),
        }
    }

    #[test]
    fn vector_top_k_returns_indices_sorted_by_descending_cosine() {
        let query = arr(&[1.0, 0.0]);
        let rows = matrix(vec![arr(&[0.0, 1.0]), arr(&[1.0, 0.0]), arr(&[0.5, 0.0])]);

        let result = handle("vec_top_k", &[query, rows, Value::Int(2)]).unwrap();
        match result {
            Value::Array(entries) => {
                assert_eq!(entries.len(), 2);
                let first = match &entries[0] {
                    Value::Dict(map) => map,
                    other => panic!("expected dict entry, got {other:?}"),
                };
                let second = match &entries[1] {
                    Value::Dict(map) => map,
                    other => panic!("expected dict entry, got {other:?}"),
                };
                assert!(matches!(first.get("index"), Some(Value::Int(1))));
                assert!(matches!(second.get("index"), Some(Value::Int(2))));
                assert!(
                    matches!(first.get("score"), Some(Value::Float(score)) if score.is_finite())
                );
            }
            other => panic!("expected top_k array, got {other:?}"),
        }
    }

    #[test]
    fn vector_top_k_returns_all_when_k_exceeds_rows_and_parallel_path_matches_contract() {
        let query = arr(&[1.0, 0.0]);
        let mut rows = Vec::new();
        for index in 0..(VEC_TOP_K_PARALLEL_THRESHOLD + 1) {
            rows.push(if index == 7 { arr(&[1.0, 0.0]) } else { arr(&[0.0, 1.0]) });
        }

        let rows = matrix(rows);
        let partial = handle("vec_top_k", &[query.clone(), rows.clone(), Value::Int(3)]).unwrap();
        let result = handle("vec_top_k", &[query, rows, Value::Int(2_000)]).unwrap();
        match result {
            Value::Array(entries) => {
                assert_eq!(entries.len(), VEC_TOP_K_PARALLEL_THRESHOLD + 1);
                let Value::Array(partial) = partial else { panic!("expected partial results") };
                assert_eq!(partial.len(), 3);
                for (results, expected_indices) in
                    [(&entries[..3], [7, 0, 1]), (&partial[..], [7, 0, 1])]
                {
                    for (entry, expected) in results.iter().zip(expected_indices) {
                        let Value::Dict(map) = entry else { panic!("expected dict entry") };
                        assert!(matches!(map.get("index"), Some(Value::Int(i)) if *i == expected));
                    }
                }
            }
            other => panic!("expected top_k array, got {other:?}"),
        }
    }

    #[test]
    fn vector_top_k_preserves_indexed_diagnostics_even_when_k_is_zero() {
        let rows = matrix(vec![arr(&[1.0]), Value::Array(Arc::new(vec![Value::Null]))]);
        let result = handle("vec_top_k", &[arr(&[1.0]), rows, Value::Int(0)]).unwrap();
        assert!(matches!(
            result,
            Value::Error(message) if message == "vec_top_k() expects matrix[1][0] to be a finite number"
        ));
    }

    #[test]
    fn vector_top_k_zero_query_keeps_first_indices_and_matrix_error_precedence() {
        let rows = matrix(vec![arr(&[1.0]), arr(&[-2.0]), arr(&[3.0])]);
        let result = handle("vec_top_k", &[arr(&[-0.0]), rows, Value::Int(2)]).unwrap();
        assert_eq!(
            crate::builtins::to_json(&result).unwrap(),
            r#"[{"index":0,"score":0.0},{"index":1,"score":0.0}]"#
        );

        let rows = matrix(vec![Value::Array(Arc::new(vec![Value::Null]))]);
        let error = handle("vec_top_k", &[arr(&[]), rows, Value::Int(-1)]).unwrap();
        assert!(matches!(error, Value::Error(message) if
            message == "vec_top_k() expects matrix[0][0] to be a finite number"));
    }

    #[test]
    fn vector_top_k_prescaling_matches_scalar_cosine_bits() {
        let rows = [
            vec![0.0, -0.0, 0.0],
            vec![f64::MAX, -f64::MAX, f64::MAX],
            vec![0.5, -0.3, 0.9],
            vec![f64::from_bits(1), f64::from_bits(2), -f64::from_bits(1)],
        ];
        let matrix: Vec<_> =
            rows.iter().cycle().take(VEC_TOP_K_PARALLEL_THRESHOLD).cloned().collect();
        let cells: Vec<_> = matrix.iter().flatten().copied().collect();
        for query in &rows[1..] {
            for (index, score) in top_k_scores(query.clone(), &cells) {
                assert_eq!(score.to_bits(), cosine_raw(query, &matrix[index]).to_bits());
            }
        }
    }

    #[test]
    fn vector_functions_reject_dimension_mismatch_non_numeric_and_non_finite_inputs() {
        let mismatch = handle("vec_dot", &[arr(&[1.0]), arr(&[1.0, 2.0])]).unwrap();
        assert!(
            matches!(mismatch, Value::Error(message) if message.contains("dimension mismatch"))
        );

        let non_numeric = handle(
            "vec_norm",
            &[Value::Array(Arc::new(vec![Value::Str(Arc::new("x".to_string()))]))],
        )
        .unwrap();
        assert!(matches!(non_numeric, Value::Error(message) if message.contains("finite number")));

        let non_finite = handle("vec_norm", &[arr(&[f64::NAN])]).unwrap();
        assert!(matches!(non_finite, Value::Error(message) if message.contains("finite")));

        let non_finite_result = handle("vec_norm", &[arr(&[f64::MAX, f64::MAX])]).unwrap();
        assert!(
            matches!(non_finite_result, Value::Error(message) if message.contains("not finite"))
        );

        let row_mismatch =
            handle("vec_top_k", &[arr(&[1.0, 0.0]), matrix(vec![arr(&[1.0])]), Value::Int(1)])
                .unwrap();
        assert!(
            matches!(row_mismatch, Value::Error(message) if message.contains("dimension mismatch"))
        );

        let top_k_non_finite =
            handle("vec_top_k", &[arr(&[f64::INFINITY]), matrix(vec![arr(&[1.0])]), Value::Int(1)])
                .unwrap();
        assert!(matches!(top_k_non_finite, Value::Error(message) if message.contains("finite")));
    }
}
