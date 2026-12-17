//! Decode directly into runtime values. Keep the historical DOM path for
//! diagnostics and for deep values that may be shadowed by duplicate keys.
use super::{DictMap, Value, MAX_JSON_NESTING_DEPTH};
use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use std::{fmt, sync::Arc};

pub(super) fn decode(text: &str) -> Option<Value> {
    let mut input = serde_json::Deserializer::from_str(text);
    let value = Node(0, &mut Keys::default()).deserialize(&mut input).ok()?;
    input.end().ok()?;
    Some(value)
}

// Keep only a small per-document vocabulary. Arbitrary user keys must not
// accumulate across requests. Collisions cost a miss, never a wrong key.
#[derive(Default)]
struct Keys([Option<Arc<str>>; 32]);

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
        let slot = &mut self.0 .0[index];
        if let Some(hit) = slot.as_ref().filter(|s| s.as_ref() == key) {
            return Ok(hit.clone());
        }
        let value: Arc<str> = Arc::from(key);
        *slot = Some(value.clone());
        Ok(value)
    }
}

struct Node<'a>(usize, &'a mut Keys);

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
        Ok(Value::Str(Arc::new(s.to_owned())))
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
        let mut dict = DictMap::default();
        let Some(first) = entries.next_key_seed(Key(&mut *self.1))? else {
            return Ok(Value::Dict(Arc::new(dict)));
        };
        let value = entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?;
        let Some(second) = entries.next_key_seed(Key(&mut *self.1))? else {
            dict.insert(first, value);
            return Ok(Value::Dict(Arc::new(dict)));
        };
        let mut fields = vec![
            (first, value),
            (second, entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?),
        ];
        while let Some(key) = entries.next_key_seed(Key(&mut *self.1))? {
            // Bound temporary storage even for a wide object with many
            // repeated names. BTreeMap collapses duplicates as they arrive.
            if fields.len() == 16 {
                let mut ordered = std::collections::BTreeMap::new();
                for (name, value) in fields {
                    ordered.insert(name, value);
                }
                ordered.insert(key, entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?);
                while let Some(name) = entries.next_key_seed(Key(&mut *self.1))? {
                    ordered.insert(name, entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?);
                }

                for (name, value) in ordered {
                    dict.insert(name, value);
                }
                return Ok(Value::Dict(Arc::new(dict)));
            }
            fields.push((key, entries.next_value_seed(Node(self.0 + 1, &mut *self.1))?));
        }
        fields.sort_by(|a, b| a.0.cmp(&b.0));
        for (key, value) in fields {
            dict.insert(key, value);
        }
        Ok(Value::Dict(Arc::new(dict)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{json_to_kujo_value, parse_json, to_json, validate_json_nesting_depth};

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
