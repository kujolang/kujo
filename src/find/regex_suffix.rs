//! Bounded backwards matching for fixed-width, end-anchored regexes.

use regex_syntax::{
    hir::{Class, ClassUnicode, HirKind, Look},
    ParserBuilder,
};

pub(super) struct Suffix {
    reversed: Reversed,
    anchored: bool,
}

enum Reversed {
    Simple { masks: Vec<u128>, sensitive: bool },
    General(Vec<Atom>),
}

enum Atom {
    Literal(Box<[u8]>),
    Scalar { ascii: u128, class: ClassUnicode },
}

impl Suffix {
    // Common filename suffixes need only literal scalars and simple
    // positive classes. Reject anything ambiguous before interpreting it
    // and leave all other syntax and diagnostics to regex-syntax.
    fn simple(source: &str, sensitive: bool) -> Option<Self> {
        let body = source.strip_suffix('$').or_else(|| source.strip_suffix(r"\z"))?;
        let anchored = body.starts_with('^');
        let mut rest = body.strip_prefix('^').unwrap_or(body).as_bytes();
        let mut reversed = Vec::with_capacity(rest.len());
        while let Some((&first, tail)) = rest.split_first() {
            let members = match first {
                b'[' => {
                    let end = tail.iter().position(|&byte| byte == b']')?;
                    let members = &tail[..end];
                    if members.is_empty() || !members.iter().all(u8::is_ascii_alphanumeric) {
                        return None;
                    }
                    rest = &tail[end + 1..];
                    members
                }
                b'\\' if tail.first() == Some(&b'.') => {
                    rest = &tail[1..];
                    b"."
                }
                b'_' | b'-' | b' ' | b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' => {
                    rest = tail;
                    std::slice::from_ref(&first)
                }
                _ => return None,
            };
            let mut ascii = 0u128;
            for &byte in members {
                ascii |= 1u128 << byte;
                if !sensitive && byte.is_ascii_alphabetic() {
                    ascii |= 1u128 << (byte ^ 0x20);
                }
            }
            reversed.push(ascii);
        }
        if reversed.is_empty() {
            return None;
        }
        reversed.reverse();
        Some(Self { reversed: Reversed::Simple { masks: reversed, sensitive }, anchored })
    }

    pub(super) fn compile(source: &str, sensitive: bool) -> Option<Self> {
        // Keep the extra parsing work bounded when an expression falls back
        // to the general regex engine. Only lower shapes whose matching
        // cost is linear in the length of the short suffix.
        if source.len() > 128 || !(source.ends_with('$') || source.ends_with(r"\z")) {
            return None;
        }
        if let Some(suffix) = Self::simple(source, sensitive) {
            return Some(suffix);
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
        Some(Self { reversed: Reversed::General(reversed), anchored })
    }

    pub(super) fn matches(&self, mut name: &[u8]) -> bool {
        let atoms = match &self.reversed {
            Reversed::Simple { masks, sensitive } => {
                for &mask in masks {
                    let Some(&last) = name.last() else { return false };
                    // Only long s and Kelvin sign fold to ASCII letters from
                    // outside ASCII. Consume their full UTF-8 encodings.
                    let (byte, width) = if last.is_ascii() {
                        (last, 1)
                    } else if !sensitive && name.ends_with("ſ".as_bytes()) {
                        (b's', 2)
                    } else if !sensitive && name.ends_with("K".as_bytes()) {
                        (b'k', 3)
                    } else {
                        return false;
                    };
                    if mask & (1u128 << byte) == 0 {
                        return false;
                    }
                    name = &name[..name.len() - width];
                }
                return !self.anchored || name.is_empty();
            }
            Reversed::General(atoms) => atoms,
        };
        for atom in atoms {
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
    fn simple_suffixes_preserve_unicode_folds_and_reject_ambiguous_syntax() {
        for source in [r"^a[Sk]\.txt$", r"[ks]\z", r"file-1\.RS$", r"[aZ07]_$"] {
            for sensitive in [true, false] {
                let suffix = Suffix::simple(source, sensitive).unwrap();
                let regex = RegexBuilder::new(source).case_insensitive(!sensitive).build().unwrap();
                for name in ["aK.txt", "aſ.TXT", "K", "ſ", "K", "file-1.rs", "0_", "xA_", "7_\n"]
                {
                    assert_eq!(suffix.matches(name.as_bytes()), regex.is_match(name.as_bytes()));
                }
            }
        }
        for source in [r"\$", r"\\z", r"[]$", r"[a-z]$", r"[a&&b]$", r"(?i)a$", r".txt$", r"é$"] {
            assert!(Suffix::simple(source, false).is_none(), "{source}");
        }
    }

    #[test]
    fn simple_masks_preserve_case_and_malformed_prefixes() {
        for source in [r"[sS]$", r"^[Kk]$", r"[ks][SK]$", r"^ks$", r"ks$"] {
            for sensitive in [false, true] {
                let suffix = Suffix::simple(source, sensitive).unwrap();
                let regex = RegexBuilder::new(source).case_insensitive(!sensitive).build().unwrap();
                for prefix in [b"".as_slice(), b"\xff", b"\xc5", b"\xe2\x84"] {
                    for tail in ["ſ", "K", "Kſ", "ſK", "Kſ", "ks", "k", "S"] {
                        let name = [prefix, tail.as_bytes()].concat();
                        assert_eq!(
                            suffix.matches(&name),
                            regex.is_match(&name),
                            "{source} {name:?}"
                        );
                    }
                }
            }
        }
    }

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
