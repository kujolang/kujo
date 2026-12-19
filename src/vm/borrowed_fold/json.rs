//! Stream flat JSON object arrays through a private fold. Only borrowed
//! strings and signed integers are accepted. Escapes, large numbers, nesting,
//! and errors retry the normal parser with the entire original input.
use super::{eval_with, Atom, Term};
use serde::de::{Deserialize, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use std::fmt;

struct Scalar<'a>(Atom<'a>);

impl<'de> Deserialize<'de> for Scalar<'de> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Scalar<'de>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a borrowed string or integer")
            }
            fn visit_borrowed_str<E>(self, value: &'de str) -> Result<Self::Value, E> {
                Ok(Scalar(Atom::Str(value)))
            }
            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
                Ok(Scalar(Atom::Num(value)))
            }
            fn visit_u64<E: Error>(self, value: u64) -> Result<Self::Value, E> {
                self.visit_i64(i64::try_from(value).map_err(E::custom)?)
            }
        }
        d.deserialize_any(Read)
    }
}

struct Record<'a> {
    fields: [(&'a str, Atom<'a>); 8],
    used: usize,
}

impl<'de> Deserialize<'de> for Record<'de> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Record<'de>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a flat object")
            }
            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut row = Record { fields: [("", Atom::Num(0)); 8], used: 0 };
                while let Some((key, Scalar(value))) = map.next_entry::<&'de str, Scalar<'de>>()? {
                    let slot =
                        row.fields.get_mut(row.used).ok_or_else(|| Error::custom("wide row"))?;
                    *slot = (key, value);
                    row.used += 1;
                }
                Ok(row)
            }
        }
        d.deserialize_map(Read)
    }
}

struct Fold<'a> {
    acc: i64,
    condition: Option<&'a [Term<'a>]>,
    update: &'a [Term<'a>],
}

impl<'de> Visitor<'de> for Fold<'_> {
    type Value = i64;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("an array")
    }
    fn visit_seq<S: SeqAccess<'de>>(mut self, mut seq: S) -> Result<i64, S::Error> {
        while let Some(row) = seq.next_element::<Record<'de>>()? {
            // Last key wins, as in the normal decoder.
            fn evaluate<'a>(row: &Record<'a>, terms: &[Term<'a>], acc: i64) -> Option<i64> {
                eval_with(terms, None, &[], acc, 0, 0, |key| {
                    row.fields[..row.used]
                        .iter()
                        .rev()
                        .find(|(name, _)| *name == key)
                        .map(|(_, atom)| *atom)
                })
            }
            let run = |terms: &[Term]| {
                evaluate(&row, terms, self.acc)
                    .ok_or_else(|| S::Error::custom("unsupported expression"))
            };
            if let Some(condition) = self.condition {
                if run(condition)? == 0 {
                    continue;
                }
            }
            self.acc = run(self.update)?;
        }
        Ok(self.acc)
    }
}

pub(super) fn run(
    text: &str,
    acc: i64,
    condition: Option<&[Term]>,
    update: &[Term],
) -> Option<i64> {
    if text.len() > crate::builtins::MAX_JSON_INPUT_BYTES {
        return None;
    }
    let mut d = serde_json::Deserializer::from_str(text);
    let result = d.deserialize_seq(Fold { acc, condition, update }).ok()?;
    d.end().ok()?;
    Some(result)
}
