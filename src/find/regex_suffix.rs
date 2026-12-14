//! Bounded backwards matching for fixed-width, end-anchored regexes.

use regex_syntax::{
    hir::{Class, ClassUnicode, HirKind, Look},
    ParserBuilder,
};

pub(super) struct Suffix {
    reversed: Vec<Atom>,
    anchored: bool,
}

enum Atom {
    Literal(Box<[u8]>),
    Scalar { ascii: u128, class: ClassUnicode },
}

impl Suffix {
    pub(super) fn compile(source: &str, sensitive: bool) -> Option<Self> {
        // Keep the extra parsing work bounded when an expression falls back
        // to the general regex engine. Only lower shapes whose matching
        // cost is linear in the length of the short suffix.
        if source.len() > 128 || !(source.ends_with('$') || source.ends_with(r"\z")) {
            return None;
        }
        let hir = ParserBuilder::new()
            .utf8(false)
            .dot_matches_new_line(true)
            .case_insensitive(!sensitive)
            .build()
            .parse(source)
            .ok()?;
        let HirKind::Concat(mut parts) = hir.into_kind() else { return None };
        if !matches!(parts.pop()?.kind(), HirKind::Look(Look::End)) {
            return None;
        }
        let mut reversed = Vec::with_capacity(parts.len());
        let mut anchored = false;
        let mut parts = parts.into_iter().rev().peekable();
        while let Some(part) = parts.next() {
            let atom = match part.into_kind() {
                HirKind::Literal(literal) => Atom::Literal(literal.0),
                HirKind::Class(Class::Unicode(class)) if class.ranges().len() <= 16 => {
                    // ASCII has a single-byte encoding, including after a
                    // malformed UTF-8 prefix. Retain the full Unicode class
                    // for suffixes that end in a multibyte scalar.
                    let ascii = class.ranges().iter().fold(0, |mask, range| {
                        let start = range.start() as u32;
                        let end = (range.end() as u32).min(127);
                        (start..=end).fold(mask, |mask, byte| mask | (1u128 << byte))
                    });
                    Atom::Scalar { ascii, class }
                }
                HirKind::Look(Look::Start) if parts.peek().is_none() => {
                    anchored = true;
                    break;
                }
                _ => return None,
            };
            reversed.push(atom);
        }
        Some(Self { reversed, anchored })
    }

    pub(super) fn matches(&self, mut name: &[u8]) -> bool {
        for atom in &self.reversed {
            match atom {
                Atom::Literal(literal) => {
                    let Some(prefix) = name.strip_suffix(literal.as_ref()) else { return false };
                    name = prefix;
                }
                Atom::Scalar { ascii, class } => {
                    let Some(&last) = name.last() else { return false };
                    if last.is_ascii() {
                        if ascii & (1u128 << last) == 0 {
                            return false;
                        }
                        name = &name[..name.len() - 1];
                    } else {
                        let (Some(scalar), bytes) = bstr::decode_last_utf8(name) else {
                            return false;
                        };
                        if !class
                            .ranges()
                            .iter()
                            .any(|range| range.start() <= scalar && scalar <= range.end())
                        {
                            return false;
                        }
                        name = &name[..name.len() - bytes];
                    }
                }
            }
        }
        !self.anchored || name.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use regex::bytes::RegexBuilder;

    #[test]
    fn lowered_suffixes_match_the_general_engine() {
        for (source, sensitive) in [(r"[05]\.rs$", false), (r"^é.rs\z", true), (r"\.[kś]$", false)]
        {
            let suffix = Suffix::compile(source, sensitive).unwrap();
            let regex = RegexBuilder::new(source)
                .case_insensitive(!sensitive)
                .dot_matches_new_line(true)
                .build()
                .unwrap();
            for name in [
                &b""[..],
                b"5.rs",
                b"1.rs",
                b"x0.RS",
                b"x\xff0.RS",
                b"5.rs\n",
                "0.rſ".as_bytes(),
                "é\nrs".as_bytes(),
                "x.K".as_bytes(),
                "x.Ś".as_bytes(),
            ] {
                assert_eq!(suffix.matches(name), regex.is_match(name), "{source} on {name:?}");
            }
        }
        for source in [r"foo.*$", r"(?m)foo$", r"[[:alpha:]]", r"\bfoo$"] {
            assert!(Suffix::compile(source, true).is_none(), "{source}");
        }
    }

    #[test]
    fn ascii_class_membership_preserves_unicode_and_malformed_boundaries() {
        for source in [r"[05]\.rs$", r"\.[kś]$", r"^[^x]$"] {
            for sensitive in [false, true] {
                let suffix = Suffix::compile(source, sensitive).unwrap();
                let regex = RegexBuilder::new(source)
                    .case_insensitive(!sensitive)
                    .dot_matches_new_line(true)
                    .build()
                    .unwrap();
                for head in [0, b'0', b'k', b'x', 0xC2, 0xFF] {
                    for tail in 0..=255 {
                        for name in [
                            &[tail][..],
                            &[head, tail],
                            &[head, b'.', b'r', tail],
                            &[head, b'.', tail],
                        ] {
                            assert_eq!(
                                suffix.matches(name),
                                regex.is_match(name),
                                "{source} on {name:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}
