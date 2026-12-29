//! Decode directly into runtime values. Keep the historical DOM path for
//! diagnostics and for deep values that may be shadowed by duplicate keys.
use super::{DictMap, Value, MAX_JSON_NESTING_DEPTH};
use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use std::{
    fmt,
    hash::{Hash, Hasher},
    sync::{Arc, Weak},
};

// Accept only the common compact decimal subset. Escalate all ambiguous
// syntax, negative zero, long integers and other whitespace to serde_json.
pub(crate) fn short_integers(input: &[u8]) -> Option<Vec<i64>> {
    let mut rest = input.strip_prefix(b"[")?.strip_suffix(b"]")?;
    let mut out = Vec::with_capacity((input.len() / 4).min(131072));
    loop {
        let negative = rest.first() == Some(&b'-');
        rest = &rest[usize::from(negative)..];
        let first = rest.first()?.wrapping_sub(b'0');
        if first > 9 || (first == 0 && negative) {
            return None;
        }
        let mut n = i64::from(first);
        let mut i = 1;
        if first != 0 {
            while let Some(&b) = rest.get(i) {
                let d = b.wrapping_sub(b'0');
                if d > 9 {
                    break;
                }
                if i == 18 {
                    return None;
                }
                n = n * 10 + i64::from(d);
                i += 1;
            }
        }
        out.push(if negative { -n } else { n });
        rest = &rest[i..];
        if rest.is_empty() {
            return Some(out);
        }
        rest = rest.strip_prefix(b",")?;
        rest = rest.strip_prefix(b" ").unwrap_or(rest);
    }
}

pub(super) fn decode(text: &str) -> Option<Value> {
    // Materialize exactly once for ordinary array users. Limit scratch
    // space on large or mostly-integer heterogeneous documents.
    if (1024..=1048576).contains(&text.len()) {
        if let Some(values) = short_integers(text.as_bytes()) {
            return Some(Value::Array(Arc::new(values.into_iter().map(Value::Int).collect())));
        }
    }
    let mut input = serde_json::Deserializer::from_str(text);
    let value = Node(0, &mut Document::default()).deserialize(&mut input).ok()?;
    input.end().ok()?;
    Some(value)
}

// Keep only a small per-document vocabulary. Arbitrary user keys must not
// accumulate across requests. Collisions cost a miss, never a wrong key.
#[derive(Default)]
struct Keys([[Option<Arc<str>>; 32]; 4]);

struct Key<'a>(&'a mut Keys);

impl<'de> DeserializeSeed<'de> for Key<'_> {
    type Value = Arc<str>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for Key<'_> {
    type Value = Arc<str>;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON object key")
    }
    fn visit_str<E>(self, key: &str) -> Result<Self::Value, E> {
        if key.is_empty() || key.len() > 96 {
            return Ok(Arc::from(key));
        }
        let bytes = key.as_bytes();
        let index = (key.len() * 7 + bytes[0] as usize + bytes[key.len() - 1] as usize) % 32;
        let slot = &mut self.0 .0[(bytes[key.len() / 2] as usize) % 4][index];
        if let Some(hit) = slot.as_ref().filter(|s| s.as_ref() == key) {
            return Ok(hit.clone());
        }
        let value: Arc<str> = Arc::from(key);
        *slot = Some(value.clone());
        Ok(value)
    }
}

// Repeated small immutable records can share their backing allocation. The
// table belongs to a single parse and weak references never retain children
// discarded by duplicate keys. All runtime dictionary writes use copy-on-write.
#[derive(Default)]
struct Document {
    keys: Keys,
    // Bounded to this document. Collisions replace a slot after full comparison.
    strings: [Option<Arc<String>>; 32],
    empty: Option<Arc<DictMap>>,
    records: Vec<(u64, Weak<DictMap>)>,
    // Reuse one field buffer per active level for short multi-field objects.
    scratch: Vec<Vec<Field>>,
}

type Field = (Arc<str>, Value);

impl Document {
    fn small_record(
        &mut self,
        depth: usize,
        fields: impl AsRef<[Field]> + IntoIterator<Item = Field>,
    ) -> Value {
        // The root is the last object built. It cannot share an allocation
        // with a proper descendant and no subsequent row can reuse it.
        // In particular, single JSON log records need no 256-slot table.
        let slot = if depth == 0 { None } else { self.slot(fields.as_ref()) };
        if let Some((index, hash)) = slot {
            // Avoid upgrading and inspecting an unrelated dictionary on a slot collision.
            let (tag, weak) = &self.records[index];
            if let Some(hit) = (*tag == hash).then(|| weak.upgrade()).flatten() {
                if hit.len() == fields.as_ref().len()
                    && fields.as_ref().iter().all(|(key, v)| match (hit.get(key.as_ref()), v) {
                        (Some(Value::Dict(a)), Value::Dict(b)) => Arc::ptr_eq(a, b),
                        (Some(Value::Int(a)), Value::Int(b)) => a == b,
                        (Some(Value::Str(a)), Value::Str(b)) => a == b,
                        (Some(Value::Bool(a)), Value::Bool(b)) => a == b,
                        (Some(Value::Null), Value::Null) => true,
                        _ => false,
                    })
                {
                    return Value::Dict(hit);
                }
            }
        }
        let mut dict = DictMap::default();
        for (key, value) in fields {
            dict.insert(key, value);
        }
        let dict = Arc::new(dict);
        if let Some((index, hash)) = slot {
            self.records[index] = (hash, Arc::downgrade(&dict));
        }
        Value::Dict(dict)
    }

    fn slot(&mut self, fields: &[Field]) -> Option<(usize, u64)> {
        // Never recurse through user data for hashing or equality. A nested
        // object matches only by the identity of an already decoded child.
        if fields.len() > 8 || fields.windows(2).any(|w| w[0].0 == w[1].0) {
            return None;
        }
        let mut hash = ahash::AHasher::default();
        for (key, value) in fields {
            if key.len() > 96 {
                return None;
            }
            // Interned keys are stable while a cached object is alive.
            // A missed intern only loses a hit. Equality is checked in full.
            std::ptr::hash(Arc::as_ptr(key), &mut hash);
            match value {
                Value::Dict(child) => std::ptr::hash(Arc::as_ptr(child), &mut hash),
                Value::Int(n) => n.hash(&mut hash),
                Value::Str(text) if text.len() <= 96 => text.hash(&mut hash),
                Value::Bool(b) => b.hash(&mut hash),
                Value::Null => 0u8.hash(&mut hash),
                _ => return None,
            }
        }
        if self.records.is_empty() {
            self.records.resize_with(256, || (0, Weak::new()));
        }
        let tag = hash.finish();
        Some(((tag as usize) & 255, tag))
    }
}

struct Node<'a>(usize, &'a mut Document);

impl<'de> DeserializeSeed<'de> for Node<'_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        if self.0 > MAX_JSON_NESTING_DEPTH {
            return Err(D::Error::custom("JSON depth limit"));
        }
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Node<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E>(self, b: bool) -> Result<Value, E> {
        Ok(Value::Bool(b))
    }

    fn visit_i64<E>(self, n: i64) -> Result<Value, E> {
        Ok(Value::Int(n))
    }

    fn visit_u64<E>(self, n: u64) -> Result<Value, E> {
        Ok(i64::try_from(n).map(Value::Int).unwrap_or_else(|_| Value::Float(n as f64)))
    }

    fn visit_f64<E>(self, n: f64) -> Result<Value, E> {
        Ok(Value::Float(n))
    }

    fn visit_str<E>(self, s: &str) -> Result<Value, E> {
        if s.is_empty() || s.len() > 32 {
            return Ok(Value::Str(Arc::new(s.to_owned())));
        }
        let bytes = s.as_bytes();
        let index = (s.len() * 7 + bytes[0] as usize + bytes[s.len() - 1] as usize) % 32;
        let slot = &mut self.1.strings[index];
        if let Some(hit) = slot.as_ref().filter(|v| v.as_str() == s) {
            return Ok(Value::Str(hit.clone()));
        }
        let value = Arc::new(s.to_owned());
        *slot = Some(value.clone());
        Ok(Value::Str(value))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = items.next_element_seed(Node(self.0 + 1, &mut *self.1))? {
            values.push(value);
        }
        Ok(Value::Array(Arc::new(values)))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Value, A::Error> {
        // Preserve serde_json's sorted insertion order and last-key-wins
        // semantics, including for escaped spellings of the same key.
        let Some(first) = entries.next_key_seed(Key(&mut self.1.keys))? else {
            return Ok(Value::Dict(
                self.1.empty.get_or_insert_with(|| Arc::new(DictMap::default())).clone(),
            ));
        };
        let value = entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?;
        let Some(second) = entries.next_key_seed(Key(&mut self.1.keys))? else {
            return Ok(self.1.small_record(self.0, [(first, value)]));
        };
        let mut pair =
            [(first, value), (second, entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?)];
        let Some(third) = entries.next_key_seed(Key(&mut self.1.keys))? else {
            if pair[0].0 > pair[1].0 {
                pair.swap(0, 1);
            }
            return Ok(self.1.small_record(self.0, pair));
        };
        let mut fields = self.1.scratch.pop().unwrap_or_else(|| Vec::with_capacity(8));
        fields.extend(pair);
        fields.push((third, entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?));
        while let Some(key) = entries.next_key_seed(Key(&mut self.1.keys))? {
            // Bound temporary storage even for a wide object with many
            // repeated names. BTreeMap collapses duplicates as they arrive.
            if fields.len() == 16 {
                let mut ordered = std::collections::BTreeMap::new();
                for (name, value) in fields {
                    ordered.insert(name, value);
                }
                ordered.insert(key, entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?);
                while let Some(name) = entries.next_key_seed(Key(&mut self.1.keys))? {
                    ordered.insert(name, entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?);
                }

                let mut dict = DictMap::default();
                for (name, value) in ordered {
                    dict.insert(name, value);
                }
                return Ok(Value::Dict(Arc::new(dict)));
            }
            fields.push((key, entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?));
        }
        if !fields.windows(2).all(|pair| pair[0].0 <= pair[1].0) {
            fields.sort_by(|a, b| a.0.cmp(&b.0));
        }
        let result = self.1.small_record(self.0, fields.drain(..));
        self.1.scratch.push(fields);
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{json_to_kujo_value, parse_json, to_json, validate_json_nesting_depth};

    #[test]
    fn flat_root_objects_need_no_record_cache() {
        use super::{Document, Node};
        use serde::de::DeserializeSeed;
        for text in [
            r#"{"k":"v"}"#,
            r#"{"b":2,"a":1}"#,
            r#"{"user":"猫","level":"debug","id":42}"#,
            r#"{"a":1,"b":2,"\u0061":3}"#,
        ] {
            let mut document = Document::default();
            let mut input = serde_json::Deserializer::from_str(text);
            let value = Node(0, &mut document).deserialize(&mut input).unwrap();
            input.end().unwrap();
            assert_eq!(document.records.capacity(), 0);
            let expected = json_to_kujo_value(serde_json::from_str(text).unwrap());
            assert_eq!(to_json(&value), to_json(&expected));
        }
    }

    #[test]
    fn direct_decode_shared_records_detach_and_preserve_types() {
        use super::{Arc, Value};
        let text = r#"[{"x":1,"y":"v"},{"y":"v","x":1},{"x":true,"y":"v"},{"x":1,"x":2},{"x":-0.0},{"x":0.0}]"#;
        let Value::Array(rows) = super::decode(text).unwrap() else { panic!() };
        let (Value::Dict(a), Value::Dict(b)) = (&rows[0], &rows[1]) else { panic!() };
        assert!(Arc::ptr_eq(a, b));
        let mut edited = a.clone();
        Arc::make_mut(&mut edited).insert("x".into(), Value::Int(42));
        assert!(matches!(b.get("x"), Some(Value::Int(1))));
        let expected = serde_json::from_str(text).unwrap();
        assert_eq!(to_json(&Value::Array(rows)), to_json(&json_to_kujo_value(expected)));
    }

    #[test]
    fn direct_decode_short_strings_compare_content_and_detach() {
        use super::{Arc, Value};
        let Value::Array(rows) = super::decode(r#"["cat","c\u0061t","cot","","猫"]"#).unwrap()
        else {
            panic!()
        };
        let (Value::Str(a), Value::Str(b)) = (&rows[0], &rows[1]) else { panic!() };
        assert!(Arc::ptr_eq(a, b));
        let mut copy = a.clone();
        Arc::make_mut(&mut copy).push('!');
        assert_eq!(to_json(&Value::Array(rows)).unwrap(), r#"["cat","cat","cot","","猫"]"#);
    }

    #[test]
    fn direct_decode_reused_buffers_keep_nested_order_and_duplicate_semantics() {
        let row = r#"{"c":{},"a":{},"b":{"y":1,"x":2,"y":3},"a":4}"#;
        let text = format!("[{}]", vec![row; 100].join(","));
        let expected = json_to_kujo_value(serde_json::from_str(&text).unwrap());
        assert_eq!(to_json(&super::decode(&text).unwrap()), to_json(&expected));
    }

    #[test]
    fn direct_decode_matches_reference() {
        let deep = format!("{}0{}", "[".repeat(65), "]".repeat(65));
        let wide = (0..50).map(|i| format!(r#""k{}":{i}"#, i % 19)).collect::<Vec<_>>().join(",");
        for text in [
            &format!("{{{wide}}}")[..],
            r#"[true,null,false,-0.0,3.25,9223372036854775808,18446744073709551616]"#,
            r#"{"z":0,"a":"日本語","\u007a":2,"arr":[{},[],{"s":"a\nb"}]}"#,
            r#"[{"ab":1},{"ba":2},{"\u0061b":3},{"":{}},{"ba":4,"ab":5,"ba":6}]"#,
            "[] true",
            "[1,]",
            "1e999",
            "[",
            &deep,
            &format!(r#"{{"x":{deep},"x":0}}"#),
        ] {
            let expected = serde_json::from_str(text)
                .map_err(|e| format!("JSON parse error: {e}"))
                .and_then(|v| {
                    validate_json_nesting_depth(&v)?;
                    to_json(&json_to_kujo_value(v))
                });
            assert_eq!(parse_json(text).and_then(|v| to_json(&v)), expected, "{text}");
        }
    }
}
