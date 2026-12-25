//! Serialize borrowed runtime values without constructing a second owned DOM.
use super::{kujo_value_to_json, MAX_JSON_NESTING_DEPTH};
use crate::interpreter::Value;
use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};
use std::collections::BTreeMap;

pub(super) fn encode(value: &Value, pretty: bool) -> Result<String, String> {
    if !pretty {
        if let Some(encoded) = flat_records(value).or_else(|| nested_records(value)) {
            return Ok(encoded);
        }
    }
    // Valid input needs only the sort performed by the serializer. On failure,
    // revisit values in the historical order to select a deterministic error.
    if validate::<false>(value, 0).is_err() {
        validate::<true>(value, 0).map_err(InvalidValue::message)?;
    }
    let view = JsonView(value);
    let result =
        if pretty { serde_json::to_string_pretty(&view) } else { serde_json::to_string(&view) };
    result.map_err(|error| format!("JSON serialization error: {error}"))
}

// Nested arrays of compiled records have a shared key vector. Prepare
// JSON prefixes once and check actual key identity and scalar types on every
// item. Mixed shapes, duplicate keys and unsupported values use JsonView.
fn nested_records(value: &Value) -> Option<String> {
    let Value::Array(groups) = value else { return None };
    if groups.len() < 32 {
        return None;
    }
    let Value::Array(first) = groups.first()? else { return None };
    let Value::FixedDict { keys, .. } = first.first()? else { return None };
    if keys.is_empty() || keys.len() > 16 || !keys.windows(2).all(|p| p[0] < p[1]) {
        return None;
    }
    let mut prefixes = Vec::new();
    for (i, key) in keys.iter().enumerate() {
        let mut buf = vec![if i == 0 { b'{' } else { b',' }];
        serde_json::to_writer(&mut buf, key.as_ref()).ok()?;
        buf.push(b':');
        prefixes.push(buf);
    }
    let mut out = Vec::with_capacity(groups.len().min(16384) * first.len().min(8) * 48);
    out.push(b'[');
    for (g, group) in groups.iter().enumerate() {
        let Value::Array(items) = group else { return None };
        if g != 0 {
            out.push(b',');
        }
        out.push(b'[');
        for (i, item) in items.iter().enumerate() {
            let Value::FixedDict { keys: actual, values } = item else { return None };
            if !std::sync::Arc::ptr_eq(keys, actual) || values.len() != keys.len() {
                return None;
            }
            if i != 0 {
                out.push(b',');
            }
            for (prefix, v) in prefixes.iter().zip(values.iter()) {
                out.extend_from_slice(prefix);
                match v {
                    Value::Str(s) => serde_json::to_writer(&mut out, s.as_str()).ok()?,
                    Value::Int(n) => serde_json::to_writer(&mut out, n).ok()?,
                    Value::Bool(b) => serde_json::to_writer(&mut out, b).ok()?,
                    _ => return None,
                }
            }
            out.push(b'}');
        }
        out.push(b']');
    }
    out.push(b']');
    String::from_utf8(out).ok()
}

// For uniform batches, order and escape the keys once. Validate every row's
// actual iteration order before using the permutation. A shape or type miss
// discards private output and leaves the ordinary error path in charge.
fn flat_records(value: &Value) -> Option<String> {
    let Value::Array(rows) = value else { return None };
    if rows.len() < 32 {
        return None;
    }
    let Value::Dict(first) = rows.first()? else { return None };
    if first.is_empty() || first.len() > 8 {
        return None;
    }
    let keys: Vec<_> = first.keys().collect();
    let mut order: Vec<_> = (0..keys.len()).collect();
    order.sort_unstable_by_key(|&i| keys[i]);
    let mut columns = Vec::with_capacity(order.len());
    for i in order {
        let mut prefix = serde_json::to_string(keys[i].as_ref()).ok()?;
        prefix.push(':');
        let literal = match first.get(keys[i])? {
            Value::Str(s) if s.len() <= 128 => Some((s, serde_json::to_string(s.as_str()).ok()?)),
            Value::Int(_) | Value::Bool(_) | Value::Null | Value::Str(_) => None,
            _ => return None,
        };
        columns.push((i, prefix, literal));
    }
    let mut out = Vec::with_capacity(rows.len().min(16384) * 96);
    out.push(b'[');
    for (n, row) in rows.iter().enumerate() {
        let Value::Dict(map) = row else { return None };
        if map.len() != keys.len() {
            return None;
        }
        let mut slots = [row; 8];
        for (i, (key, v)) in map.iter().enumerate() {
            if !std::sync::Arc::ptr_eq(key, keys[i]) && key != keys[i] {
                return None;
            }
            slots[i] = v;
        }
        if n != 0 {
            out.push(b',')
        }
        out.push(b'{');
        for (j, (i, prefix, literal)) in columns.iter().enumerate() {
            if j != 0 {
                out.push(b',')
            }
            out.extend_from_slice(prefix.as_bytes());
            match slots[*i] {
                Value::Int(v) => {
                    serde_json::to_writer(&mut out, v).ok()?;
                }
                Value::Bool(v) => out.extend_from_slice(if *v { b"true" } else { b"false" }),
                Value::Null => out.extend_from_slice(b"null"),
                Value::Str(s) => {
                    if let Some((baseline, encoded)) = literal {
                        if std::sync::Arc::ptr_eq(s, baseline) || s == *baseline {
                            out.extend_from_slice(encoded.as_bytes());
                            continue;
                        }
                    }
                    serde_json::to_writer(&mut out, s.as_str()).ok()?;
                }
                _ => return None,
            }
        }
        out.push(b'}');
    }
    out.push(b']');
    String::from_utf8(out).ok()
}

enum InvalidValue<'a> {
    Depth,
    NonFinite(f64),
    Unsupported(&'a Value),
}

impl InvalidValue<'_> {
    fn message(self) -> String {
        match self {
            Self::Depth => {
                format!("JSON value exceeds maximum nesting depth of {MAX_JSON_NESTING_DEPTH}")
            }
            Self::NonFinite(value) => format!("Cannot convert non-finite float {value} to JSON"),
            Self::Unsupported(value) => format!("Cannot convert {value:?} to JSON"),
        }
    }
}

fn check_depth(depth: usize) -> Result<(), InvalidValue<'static>> {
    if depth > MAX_JSON_NESTING_DEPTH {
        Err(InvalidValue::Depth)
    } else {
        Ok(())
    }
}

fn validate<const ORDERED: bool>(value: &Value, depth: usize) -> Result<(), InvalidValue<'_>> {
    check_depth(depth)?;
    match value {
        Value::Null | Value::Int(_) | Value::Str(_) | Value::Secret(_) | Value::Bool(_) => Ok(()),
        Value::Float(value) if value.is_finite() => Ok(()),
        Value::Float(value) => Err(InvalidValue::NonFinite(*value)),
        Value::Array(values) | Value::DenseIntDict(values) => {
            let child_depth = depth + 1;
            if !values.is_empty() {
                check_depth(child_depth)?;
            }
            for value in values.iter() {
                // Scalar elements share the depth check above and need no
                // recursive validation. Other values still use all checks.
                match value {
                    Value::Null
                    | Value::Int(_)
                    | Value::Str(_)
                    | Value::Secret(_)
                    | Value::Bool(_) => {}
                    _ => validate::<ORDERED>(value, child_depth)?,
                }
            }
            Ok(())
        }
        Value::Dict(values) if ORDERED => {
            let mut entries: Vec<_> = values.iter().collect();
            entries.sort_unstable_by(|(left, _), (right, _)| left.as_ref().cmp(right.as_ref()));
            for (_, value) in entries {
                validate::<ORDERED>(value, depth + 1)?;
            }
            Ok(())
        }
        Value::Dict(values) => {
            for value in values.values() {
                validate::<ORDERED>(value, depth + 1)?;
            }
            Ok(())
        }
        Value::FixedDict { keys, values } => {
            for (_, value) in keys.iter().zip(values.iter()) {
                validate::<ORDERED>(value, depth + 1)?;
            }
            Ok(())
        }
        Value::IntDict(values) if ORDERED => {
            let mut entries: Vec<_> = values.iter().collect();
            entries.sort_unstable_by_key(|(key, _)| **key);
            for (_, value) in entries {
                validate::<ORDERED>(value, depth + 1)?;
            }
            Ok(())
        }
        Value::IntDict(values) => {
            for value in values.values() {
                validate::<ORDERED>(value, depth + 1)?;
            }
            Ok(())
        }
        Value::DenseIntDictInt(values) => {
            if !values.is_empty() {
                check_depth(depth + 1)?;
            }
            Ok(())
        }
        Value::DenseIntDictIntFull(values) => {
            if !values.is_empty() {
                check_depth(depth + 1)?;
            }
            Ok(())
        }
        _ => Err(InvalidValue::Unsupported(value)),
    }
}

struct JsonView<'a>(&'a Value);
// Dense keys are exactly 0..len. Walk decimal prefixes in lexical order
// (0, 1, 10, 100, 101, ..., 11, ...) without allocating keys or a sort tree.
// serde_json writes integer map keys as quoted decimal strings.
fn serialize_dense<S: Serializer, T: Serialize>(
    serializer: S,
    len: usize,
    value: impl Fn(usize) -> T,
) -> Result<S::Ok, S::Error> {
    let mut map = serializer.serialize_map(Some(len))?;
    if len > 0 {
        map.serialize_entry(&0usize, &value(0))?;
    }
    let mut key = 1;
    for _ in 1..len {
        map.serialize_entry(&key, &value(key))?;
        if key <= (len - 1) / 10 {
            key *= 10;
        } else {
            // Ascend until the next sibling is in range and shares its prefix.
            while key % 10 == 9 || key == len - 1 {
                key /= 10;
            }
            key += 1;
        }
    }
    map.end()
}

impl Serialize for JsonView<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Value::Null => serializer.serialize_none(),
            Value::Bool(value) => serializer.serialize_bool(*value),
            Value::Int(value) => serializer.serialize_i64(*value),
            Value::Float(value) => serializer.serialize_f64(*value),
            Value::Str(value) => serializer.serialize_str(value),
            Value::Secret(_) => serializer.serialize_str("***"),
            Value::Array(values) => {
                let mut sequence = serializer.serialize_seq(Some(values.len()))?;
                for value in values.iter() {
                    sequence.serialize_element(&JsonView(value))?;
                }
                sequence.end()
            }
            // serde_json's existing DOM uses lexicographically ordered object
            // keys. Borrow keys/values where possible and retain duplicate-key
            // last-write behavior for internal fixed dictionaries.
            Value::Dict(values) if values.len() <= 8 => {
                let mut map = serializer.serialize_map(Some(values.len()))?;
                let mut iter = values.iter();
                if let Some(first) = iter.next() {
                    // Keep the common short record's ordering scratch space on the stack.
                    let mut slots = [first; 8];
                    let ordered = &mut slots[..values.len()];
                    for (slot, entry) in ordered[1..].iter_mut().zip(iter) {
                        *slot = entry;
                    }
                    ordered.sort_unstable_by(|a, b| a.0.cmp(b.0));
                    for &(key, value) in ordered.iter() {
                        map.serialize_entry(key.as_ref(), &JsonView(value))?;
                    }
                }
                map.end()
            }
            Value::Dict(values) => {
                let mut ordered: Vec<_> = values.iter().collect();
                ordered.sort_unstable_by(|(left, _), (right, _)| left.as_ref().cmp(right.as_ref()));
                let mut map = serializer.serialize_map(Some(ordered.len()))?;
                for (key, value) in ordered {
                    map.serialize_entry(key.as_ref(), &JsonView(value))?;
                }
                map.end()
            }
            Value::FixedDict { keys, values } if keys.windows(2).all(|pair| pair[0] < pair[1]) => {
                let mut map = serializer.serialize_map(Some(keys.len().min(values.len())))?;
                for (key, value) in keys.iter().zip(values.iter()) {
                    map.serialize_entry(key.as_ref(), &JsonView(value))?;
                }
                map.end()
            }
            Value::FixedDict { keys, values } => {
                let mut ordered = BTreeMap::new();
                for (key, value) in keys.iter().zip(values.iter()) {
                    ordered.insert(key.as_ref(), JsonView(value));
                }
                ordered.serialize(serializer)
            }
            Value::IntDict(values) => values
                .iter()
                .map(|(key, value)| (key.to_string(), JsonView(value)))
                .collect::<BTreeMap<_, _>>()
                .serialize(serializer),
            Value::DenseIntDict(values) => {
                serialize_dense(serializer, values.len(), |i| JsonView(&values[i]))
            }
            Value::DenseIntDictInt(values) => {
                serialize_dense(serializer, values.len(), |i| &values[i])
            }
            Value::DenseIntDictIntFull(values) => {
                serialize_dense(serializer, values.len(), |i| &values[i])
            }
            // Validation rejects these before serialization. Keep a checked
            // fallback for future Value variants rather than inventing output.
            value => {
                kujo_value_to_json(value).map_err(serde::ser::Error::custom)?.serialize(serializer)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interpreter::{DictMap, IntDictMap};
    use std::sync::Arc;

    fn assert_matches_owned(value: &Value) {
        for pretty in [false, true] {
            let expected = kujo_value_to_json(value).and_then(|dom| {
                let encoded = if pretty {
                    serde_json::to_string_pretty(&dom)
                } else {
                    serde_json::to_string(&dom)
                };
                encoded.map_err(|error| format!("JSON serialization error: {error}"))
            });
            assert_eq!(encode(value, pretty), expected, "pretty={pretty}, value={value:?}");
        }
    }

    #[test]
    fn dense_keys_match_sorted_strings_at_decimal_boundaries() {
        for len in [0, 1, 2, 9, 10, 11, 19, 20, 21, 99, 100, 101, 110, 111, 999, 1000, 1001] {
            let ints: Vec<i64> = (0..len).map(|i| i64::MIN + i).collect();
            let nullable = ints.iter().map(|&n| (n % 3 != 0).then_some(n)).collect();
            let mixed = ints.iter().map(|&n| Value::Int(n)).collect();
            assert_matches_owned(&Value::DenseIntDictIntFull(Arc::new(ints)));
            assert_matches_owned(&Value::DenseIntDictInt(Arc::new(nullable)));
            assert_matches_owned(&Value::DenseIntDict(Arc::new(mixed)));
        }
    }

    #[test]
    fn direct_decode_nested_records_validate_every_shape() {
        let item = Value::FixedDict {
            keys: Arc::new(vec!["a\n".into(), "b".into()]),
            values: Arc::new(vec![Value::str("🌱\"".into()), Value::Int(-3)]),
        };
        let mut groups = vec![Value::array(vec![item.clone(), item]); 32];
        groups[2] = Value::array(vec![]);
        let batch = Value::array(groups.clone());
        assert!(nested_records(&batch).is_some());
        assert_matches_owned(&batch);
        groups[31] = Value::array(vec![Value::Null]);
        let mixed = Value::array(groups);
        assert!(nested_records(&mixed).is_none());
        assert_matches_owned(&mixed);
    }

    #[test]
    fn direct_decode_flat_batches_verify_keys_values_and_fallback() {
        let row = crate::builtins::parse_json(
            r#"{"z":"quote\"","a\n":-9223372036854775808,"b":true,"c":null}"#,
        )
        .unwrap();
        let mut rows = vec![row; 40];
        let Value::Dict(last) = &mut rows[39] else { panic!() };
        Arc::make_mut(last).insert("z".into(), Value::Str(Arc::new("猫\n".into())));
        let batch = Value::array(rows.clone());
        assert!(flat_records(&batch).is_some());
        assert_matches_owned(&batch);
        for text in
            [r#"{"d":1,"e":2,"f":3,"g":4}"#, r#"{"z":[],"a\n":1,"b":true,"c":null}"#, "null"]
        {
            rows[39] = crate::builtins::parse_json(text).unwrap();
            let batch = Value::array(rows.clone());
            assert!(flat_records(&batch).is_none());
            assert_matches_owned(&batch);
        }
    }

    #[test]
    fn direct_decode_small_record_order_matches_owned_across_cutoff() {
        for n in 0..=10 {
            let text = (0..n).rev().map(|i| format!(r#""k{i}":{i}"#)).collect::<Vec<_>>().join(",");
            let value = crate::builtins::parse_json(&format!("{{{text}}}")).unwrap();
            assert_matches_owned(&value);
        }
    }

    #[test]
    fn borrowed_json_matches_owned_conversion_for_all_representations() {
        let scalar = vec![
            Value::Null,
            Value::Bool(true),
            Value::Int(i64::MIN),
            Value::Int(i64::MAX),
            Value::Float(-0.0),
            Value::Float(1.0),
            Value::Float(f64::MIN_POSITIVE),
            Value::Float(f64::MAX),
            Value::Str(Arc::new("quote\" newline\n slash\\ café 🦀".into())),
            Value::Secret(Arc::new("must-not-leak".into())),
        ];
        for value in &scalar {
            assert_matches_owned(value);
        }
        let array = Value::Array(Arc::new(scalar));
        assert_matches_owned(&array);
        let dictionary: DictMap =
            [("z".into(), array.clone()), ("a".into(), Value::Int(2))].into_iter().collect();
        assert_matches_owned(&Value::Dict(Arc::new(dictionary)));
        let fixed = Value::FixedDict {
            keys: Arc::new(vec!["z".into(), "a".into(), "z".into()]),
            values: vec![Value::Int(1), array, Value::Int(3)].into(),
        };
        assert_matches_owned(&fixed);
        for keys in [["a", "z"], ["a", "a"], ["z", "a"]] {
            assert_matches_owned(&Value::FixedDict {
                keys: Arc::new(keys.into_iter().map(Arc::from).collect()),
                values: vec![Value::Int(1), Value::Bool(true)].into(),
            });
        }
        let ordered = Value::FixedDict {
            keys: Arc::new(vec!["a".into(), "m".into(), "z".into()]),
            values: vec![Value::Int(1), Value::Int(2)].into(),
        };
        assert_matches_owned(&ordered);
        let integers: IntDictMap =
            [(2, Value::Int(2)), (10, Value::Int(10)), (-1, Value::Null)].into_iter().collect();
        assert_matches_owned(&Value::IntDict(Arc::new(integers)));
        assert_matches_owned(&Value::DenseIntDict(Arc::new((0..12).map(Value::Int).collect())));
        assert_matches_owned(&Value::DenseIntDictInt(Arc::new(vec![Some(1), None, Some(3)])));
        assert_matches_owned(&Value::DenseIntDictIntFull(Arc::new((0..12).collect())));
    }

    #[test]
    fn borrowed_json_preserves_depth_errors_and_first_invalid_value() {
        for value in [
            Value::Float(f64::NAN),
            Value::Float(f64::INFINITY),
            Value::Float(f64::NEG_INFINITY),
            Value::Bytes(Arc::new(vec![255])),
        ] {
            assert_matches_owned(&value);
        }
        let fixed = Value::FixedDict {
            keys: Arc::new(vec!["z".into(), "a".into(), "z".into()]),
            values: vec![Value::Bytes(Arc::new(vec![1])), Value::Float(f64::NAN), Value::Int(3)]
                .into(),
        };
        assert_matches_owned(&fixed);
        for keys in [["a", "z"], ["a", "a"], ["z", "a"]] {
            assert_matches_owned(&Value::FixedDict {
                keys: Arc::new(keys.into_iter().map(Arc::from).collect()),
                values: vec![Value::Int(1), Value::Bool(true)].into(),
            });
        }
        let integers: IntDictMap =
            [(2, Value::Bytes(Arc::new(vec![2]))), (10, Value::Float(f64::NAN))]
                .into_iter()
                .collect();
        assert_matches_owned(&Value::IntDict(Arc::new(integers)));
        for leaf in [
            Value::Int(1),
            Value::DenseIntDictInt(Arc::new(vec![None])),
            Value::DenseIntDictIntFull(Arc::new(vec![1])),
        ] {
            let mut value = leaf;
            for _ in 0..=MAX_JSON_NESTING_DEPTH + 1 {
                assert_matches_owned(&value);
                value = Value::Array(Arc::new(vec![value]));
            }
        }
    }
}
