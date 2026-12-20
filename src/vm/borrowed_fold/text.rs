//! Resolve split field conversions once. A plan holds no guest references.
//! Unknown terms keep the general expression evaluator.
use super::Term;

enum Op {
    Acc,
    Literal(i64),
    Chars(usize),
    Bytes(usize),
    Int(usize),
    Add,
    Sub,
    Mul,
    Rem,
}

pub(super) struct Plan(Vec<Op>);

impl Plan {
    // Scope::expression has already checked stack arity and maximum depth.
    // Each fused projection replaces a push followed by a unary operation.
    pub fn lower(mut terms: &[Term]) -> Option<Self> {
        let mut ops = Vec::with_capacity(terms.len());
        while let Some((op, tail)) = terms.split_first() {
            terms = tail;
            ops.push(match *op {
                Term::Part(k) => {
                    let (convert, tail) = terms.split_first()?;
                    terms = tail;
                    match convert {
                        Term::Len => Op::Chars(k),
                        Term::Bytes => Op::Bytes(k),
                        Term::Int => Op::Int(k),
                        _ => return None,
                    }
                }
                Term::Number(n) => Op::Literal(n),
                Term::Acc => Op::Acc,
                Term::Plus => Op::Add,
                Term::Minus => Op::Sub,
                Term::Times => Op::Mul,
                Term::Remainder => Op::Rem,
                _ => return None,
            });
        }
        Some(Self(ops))
    }

    pub fn run(&self, parts: &[&str], acc: i64) -> Option<i64> {
        // Two-column arithmetic folds have no intermediate stack. Keep
        // the same conversion order and checked intermediate operations.
        if let [Op::Acc, Op::Int(a), Op::Int(b), op, combine @ (Op::Add | Op::Sub)] = &self.0[..] {
            let x = decimal(parts.get(*a)?)?;
            let y = decimal(parts.get(*b)?)?;
            let term = match op {
                Op::Add => x.checked_add(y),
                Op::Sub => x.checked_sub(y),
                Op::Mul => x.checked_mul(y),
                Op::Rem => x.checked_rem(y),
                _ => return None,
            }?;
            return if matches!(combine, Op::Add) {
                acc.checked_add(term)
            } else {
                acc.checked_sub(term)
            };
        }
        let mut stack = [0i64; 16];
        let mut top = 0;
        for op in &self.0 {
            let n = match *op {
                Op::Acc => acc,
                Op::Literal(n) => n,
                Op::Chars(k) => parts.get(k)?.chars().count() as i64,
                Op::Bytes(k) => parts.get(k)?.len() as i64,
                Op::Int(k) => decimal(parts.get(k)?)?,
                _ => {
                    top -= 2;
                    let (a, b) = (stack[top], stack[top + 1]);
                    match op {
                        Op::Add => a.checked_add(b),
                        Op::Sub => a.checked_sub(b),
                        Op::Mul => a.checked_mul(b),
                        Op::Rem => a.checked_rem(b),
                        _ => return None,
                    }?
                }
            };
            stack[top] = n;
            top += 1;
        }
        Some(stack[0])
    }
}

fn decimal(field: &str) -> Option<i64> {
    if matches!(field.as_bytes(), [b'0'..=b'9', .., b'0'..=b'9']) {
        field.parse().ok()
    } else {
        field.trim().parse().ok()
    }
}

// An ASCII delimiter cannot occur inside a UTF-8 code point. Split just
// the referenced prefix, preserving a trailing empty field and reporting
// exactly how many projected fields exist for conditional consumers.
pub(super) fn project<'a>(mut line: &'a str, delimiter: &str, buf: &mut [&'a str]) -> usize {
    if let [byte] = delimiter.as_bytes() {
        // Short fields favor a direct byte scan. Use the standard
        // substring searcher on large records and non-ASCII separators.
        if line.len() <= 256 {
            for (idx, slot) in buf.iter_mut().enumerate() {
                let Some(n) = line.as_bytes().iter().position(|b| b == byte) else {
                    *slot = line;
                    return idx + 1;
                };
                *slot = &line[..n];
                line = &line[n + 1..];
            }
            return buf.len();
        }
    }
    let mut count = 0;
    for (slot, part) in buf.iter_mut().zip(line.split(delimiter)) {
        *slot = part;
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefixes_match_unicode_split_and_never_return_stale_values() {
        let long = "α |x||".repeat(100);
        let mut buf = ["stale"; 16];
        for row in ["", "|", "|α|", "a||b", "β☃\0▼→x|a|", &long] {
            for sep in ["", "|", "→", "☃", "||", "\0", "x", " "] {
                for limit in 0..=buf.len() {
                    let count = project(row, sep, &mut buf[..limit]);
                    let reference: Vec<_> = row.split(sep).take(limit).collect();
                    assert_eq!(&buf[..count], reference);
                }
            }
        }
    }
    #[test]
    fn checked_pair_folds_preserve_order_and_decline_bad_fields() {
        for (op, result) in [(Op::Add, 8), (Op::Sub, 4), (Op::Mul, 21), (Op::Rem, 10)] {
            let p = Plan(vec![Op::Acc, Op::Int(2), Op::Int(0), op, Op::Sub]);
            assert_eq!(p.run(&["-2", "", " 5 "], 11), Some(result));
            assert_eq!(p.run(&["0"], 11), None);
            assert_eq!(p.run(&["a", "", "1"], 11), None);
        }
        let p = Plan(vec![Op::Acc, Op::Int(0), Op::Int(1), Op::Mul, Op::Add]);
        assert_eq!(p.run(&["9223372036854775807", "2"], -2), None);
        assert_eq!(p.run(&["1", "2"], i64::MAX), None);
    }

    #[test]
    fn decimal_conversions_agree_with_trim_parse() {
        for s in [
            "",
            "  ",
            "-9223372036854775808",
            "-0",
            "0",
            "+99",
            "00",
            "1234567890123456789",
            "9223372036854775807",
            "9223372036854775808",
            "2\u{2003}4",
            "1.1",
            "3_4",
            "４２",
            "\u{2003}99\u{2003}",
            "3\n",
            "999999999999999999999999999999999",
        ] {
            assert_eq!(decimal(s), s.trim().parse::<i64>().ok());
        }
    }
}
