//! Validate a JSON array without retaining its elements. IgnoredAny would
//! skip checks on escapes and numbers. Visit every scalar with the same
//! serde_json decoder as parse_json, and retry ordinary parsing on any miss.
use super::{MAX_JSON_INPUT_BYTES, MAX_JSON_NESTING_DEPTH};
use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};

pub(crate) fn array_len(text: &str) -> Option<i64> {
    if text.len() > MAX_JSON_INPUT_BYTES || !text.trim_start().starts_with('[') {
        return None;
    }
    let mut parser = serde_json::Deserializer::from_str(text);
    let n = (&mut parser).deserialize_seq(Count(0)).ok()?;
    parser.end().ok()?;
    Some(n)
}

#[derive(Clone, Copy)]
struct Count(usize);

impl<'de> DeserializeSeed<'de> for Count {
    type Value = i64;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<i64, D::Error> {
        if self.0 >= MAX_JSON_NESTING_DEPTH {
            return Err(D::Error::custom("retry full depth validation"));
        }
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Count {
    type Value = i64;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_unit<E>(self) -> Result<i64, E> {
        Ok(0)
    }
    fn visit_bool<E>(self, _: bool) -> Result<i64, E> {
        Ok(0)
    }
    fn visit_i64<E>(self, _: i64) -> Result<i64, E> {
        Ok(0)
    }
    fn visit_u64<E>(self, _: u64) -> Result<i64, E> {
        Ok(0)
    }
    fn visit_f64<E>(self, _: f64) -> Result<i64, E> {
        Ok(0)
    }
    fn visit_str<E>(self, _: &str) -> Result<i64, E> {
        Ok(0)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<i64, A::Error> {
        let mut count = 0;
        while items.next_element_seed(Count(self.0 + 1))?.is_some() {
            count += 1;
        }
        Ok(count)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<i64, A::Error> {
        while entries.next_key_seed(self)?.is_some() {
            entries.next_value_seed(Count(self.0 + 1))?;
        }
        Ok(0)
    }
}

#[test]
fn validated_count_or_normal_dispatch() {
    assert_eq!(array_len(r#" [true, null, -2, 0.1, {"a":["b"],"a":2}] "#), Some(5));
    assert_eq!(array_len("[]"), Some(0));
    for bad in ["{}", "[1,]", "[1] []", "[1e9999]", r#"["\uD800"]"#, r#"[{"\z":1}]"#] {
        assert_eq!(array_len(bad), None, "{bad}");
    }
    assert_eq!(array_len(&format!("{}{}", "[".repeat(66), "]".repeat(66))), None);
    assert_eq!(array_len(&format!("[]{}", " ".repeat(MAX_JSON_INPUT_BYTES))), None);
}
