//! Stream flat JSON object arrays through a private fold. The decoder owns
//! at most eight escaped values in reusable record slots. Nested input and
//! unsupported field uses retry the full parser with the original input.
use super::{eval_with, Atom, Term};
use serde::de::{Deserialize, DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use std::fmt;

enum Scalar<'a> {
    Read(Atom<'a>),
    Decoded(String),
    // A scalar outside the fold language may occur in an unused column.
    // Retain its position so a duplicate key still has last-write semantics.
    Other,
}

impl Scalar<'_> {
    fn read(&self) -> Option<Atom<'_>> {
        match self {
            Self::Read(v) => Some(*v),
            Self::Decoded(s) => Some(Atom::Str(s)),
            Self::Other => None,
        }
    }
}

impl<'de> Deserialize<'de> for Scalar<'de> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Scalar<'de>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a scalar")
            }
            fn visit_borrowed_str<E>(self, value: &'de str) -> Result<Self::Value, E> {
                Ok(Scalar::Read(Atom::Str(value)))
            }
            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
                Ok(Scalar::Decoded(value.to_owned()))
            }
            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(Scalar::Other)
            }
            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(Scalar::Other)
            }
            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(Scalar::Other)
            }
            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
                Ok(Scalar::Read(Atom::Num(value)))
            }
            fn visit_u64<E: Error>(self, value: u64) -> Result<Self::Value, E> {
                self.visit_i64(i64::try_from(value).map_err(E::custom)?)
            }
        }
        d.deserialize_any(Read)
    }
}

struct Record<'a> {
    fields: [(&'a str, Scalar<'a>); 8],
    used: usize,
}

impl<'de> DeserializeSeed<'de> for &mut Record<'de> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for &mut Record<'de> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a flat object")
    }
    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<(), M::Error> {
        self.used = 0;
        while let Some((key, value)) = map.next_entry::<&'de str, Scalar<'de>>()? {
            let slot = self.fields.get_mut(self.used).ok_or_else(|| Error::custom("wide row"))?;
            *slot = (key, value);
            self.used += 1;
        }
        Ok(())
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
        let mut row = Record { fields: [const { ("", Scalar::Other) }; 8], used: 0 };
        while seq.next_element_seed(&mut row)?.is_some() {
            // Last key wins, as in the normal decoder.
            fn evaluate<'a>(row: &'a Record<'_>, terms: &[Term<'a>], acc: i64) -> Option<i64> {
                eval_with(terms, None, &[], acc, 0, 0, |key| {
                    row.fields[..row.used]
                        .iter()
                        .rev()
                        .find(|(name, _)| *name == key)
                        .and_then(|(_, scalar)| scalar.read())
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
    if text.len() > crate::runtime_limits::MAX_FILE_IO_BYTES {
        return None;
    }
    let mut d = serde_json::Deserializer::from_str(text);
    let result = d.deserialize_seq(Fold { acc, condition, update }).ok()?;
    d.end().ok()?;
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::{run, Term::*};
    #[test]
    fn record_reuse_handles_duplicate_fields_missing_values_and_unsupported_content() {
        let update = [Acc, Field("n"), Plus];
        let condition = [Field("s"), Text("β"), EndsWith];
        let read = |s: &str| run(s, 0, Some(&condition), &update);
        assert_eq!(
            read(r#"[{"s":"a\u03b2","n":false,"n":4,"extra":1.5},{"s":"","n":null}]"#),
            Some(4)
        );
        for input in [
            r#"[{"s":"β","n":4,"n":true}]"#,
            r#"[{"s":"β","n":4},{"s":"β"}]"#,
            r#"[{"s":"β","n":4,"extra":{}}]"#,
            r#"[{"s":"β","n":4,"extra":"\uD800"}]"#,
            r#"[{"s":"β","n":4}] garbage"#,
            r#"[{"s":"β","n":4,"a":1,"b":1,"c":1,"d":1,"e":1,"f":1,"g":1}]"#,
        ] {
            assert_eq!(read(input), None, "{input}");
        }
    }
}
