//! Resolve split field conversions once. A plan holds no guest references.
//! Unknown terms keep the general expression evaluator.
use super::{Term, Value};
use std::sync::{Arc, Mutex, Weak};

#[derive(Clone, Copy, PartialEq, Eq)]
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

// A single weakly keyed view per VM. Hold no guest strings or fold results.
// At most 8192 * 12 = 96 KiB of signed primitive input columns.
#[derive(Default)]
pub(in crate::vm) struct Columns {
    source: Weak<Vec<Value>>,
    shape: Option<(u8, [Op; 3])>,
    values: Vec<[i32; 3]>,
    rejected: bool,
}

impl Plan {
    pub(super) fn repeated(
        &self,
        cache: &Mutex<Columns>,
        rows: &Arc<Vec<Value>>,
        delimiter: &str,
        needed: usize,
        mut acc: i64,
    ) -> Option<i64> {
        if !(512..=8192).contains(&rows.len()) || !(1..=16).contains(&needed) {
            return None;
        }
        let [byte] = *delimiter.as_bytes() else { return None };
        let [Op::Acc, a, b, first, c, second, combine] = self.0.as_slice() else {
            return None;
        };
        let fields = [*a, *b, *c];
        if !fields.iter().all(|op| matches!(op, Op::Int(_) | Op::Bytes(_) | Op::Chars(_))) {
            return None;
        }
        let mut columns = cache.try_lock().ok()?;
        let shape = Some((byte, fields));
        // Weak owns the allocation identity. A write through Arc::make_mut
        // detaches shared storage or invalidates this weak reference. A new
        // allocation cannot reuse the original address while Weak exists.
        if columns.source.as_ptr() != Arc::as_ptr(rows) || columns.shape != shape {
            *columns = Columns { source: Arc::downgrade(rows), shape, ..Columns::default() };
            return None;
        }
        if columns.rejected {
            return None;
        }
        if columns.values.is_empty() {
            columns.rejected = true;
            let mut packed = Vec::new();
            packed.try_reserve_exact(rows.len()).ok()?;
            let mut buf = [""; 16];
            for row in rows.iter() {
                let Value::Str(line) = row else { return None };
                let n = project(line, delimiter, &mut buf[..needed]);
                let parts = &buf[..n];
                packed.push([
                    i32::try_from(a.project(parts)?).ok()?,
                    i32::try_from(b.project(parts)?).ok()?,
                    i32::try_from(c.project(parts)?).ok()?,
                ]);
            }
            columns.values = packed;
            columns.rejected = false;
        }
        // Each operation is still checked in original order. Different
        // operators or initial values can reuse only the input projections.
        for &[x, y, z] in &columns.values {
            let term = first.apply(i64::from(x), i64::from(y))?;
            acc = combine.apply(acc, second.apply(term, i64::from(z))?)?;
        }
        Some(acc)
    }
}

impl Op {
    #[inline]
    fn project(&self, parts: &[&str]) -> Option<i64> {
        match self {
            Op::Literal(n) => Some(*n),
            Op::Chars(k) => Some(parts.get(*k)?.chars().count() as i64),
            Op::Bytes(k) => Some(parts.get(*k)?.len() as i64),
            Op::Int(k) => decimal(parts.get(*k)?),
            _ => None,
        }
    }

    #[inline]
    fn apply(&self, a: i64, b: i64) -> Option<i64> {
        match self {
            Op::Add => a.checked_add(b),
            Op::Sub => a.checked_sub(b),
            Op::Mul => a.checked_mul(b),
            Op::Rem => a.checked_rem(b),
            _ => None,
        }
    }
}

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
        // A left-associated projection has no intermediate stack. Only
        // consume a proven postfix shape. Nested accumulator reads stay generic.
        if let [Op::Acc, a, b, ab @ (Op::Add | Op::Sub | Op::Mul | Op::Rem), c, abc @ (Op::Add | Op::Sub | Op::Mul | Op::Rem), combine] =
            self.0.as_slice()
        {
            if !matches!(a, Op::Acc) && !matches!(b, Op::Acc) && !matches!(c, Op::Acc) {
                let pair = ab.apply(a.project(parts)?, b.project(parts)?)?;
                return combine.apply(acc, abc.apply(pair, c.project(parts)?)?);
            }
        }
        self.run_stack(parts, acc)
    }

    fn run_stack(&self, parts: &[&str], acc: i64) -> Option<i64> {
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
                    op.apply(a, b)?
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
    fn overflow_during_population_does_not_poison_projections() {
        let cache = Mutex::new(Columns::default());
        let plan =
            Plan(vec![Op::Acc, Op::Int(0), Op::Int(1), Op::Mul, Op::Int(2), Op::Add, Op::Add]);
        let rows = Arc::new(vec![Value::Str(Arc::new("2|3|4".into())); 512]);
        let run = |seed| plan.repeated(&cache, &rows, "|", 3, seed);
        assert_eq!(run(0), None);
        assert_eq!(run(i64::MAX), None);
        assert_eq!(run(0), Some(5120));
    }

    #[test]
    fn repeated_columns_depend_on_source_separator_and_projection_only() {
        let cache = Mutex::new(Columns::default());
        let plan =
            Plan(vec![Op::Acc, Op::Int(1), Op::Chars(0), Op::Mul, Op::Int(2), Op::Sub, Op::Add]);
        let mut rows = Arc::new(vec![Value::Str(Arc::new("é|8|3".into())); 512]);
        let run = |r: &Arc<Vec<Value>>, seed| plan.repeated(&cache, r, "|", 3, seed);
        assert_eq!(run(&rows, 0), None);
        assert_eq!(run(&rows, 2), Some(2562));
        assert_eq!(run(&rows, i64::MAX), None);
        assert_eq!(run(&rows, -1), Some(2559));
        let other =
            Plan(vec![Op::Acc, Op::Int(1), Op::Chars(0), Op::Sub, Op::Int(2), Op::Mul, Op::Sub]);
        assert_eq!(other.repeated(&cache, &rows, "|", 3, 0), Some(-10752));
        let bytes =
            Plan(vec![Op::Acc, Op::Int(1), Op::Bytes(0), Op::Mul, Op::Int(2), Op::Sub, Op::Add]);
        assert_eq!(bytes.repeated(&cache, &rows, "|", 3, 0), None);
        assert_eq!(bytes.repeated(&cache, &rows, "|", 3, 0), Some(6656));
        assert_eq!(bytes.repeated(&cache, &rows, ":", 3, 0), None);
        assert_eq!(bytes.repeated(&cache, &rows, ":", 3, 0), None);
        assert_eq!(run(&rows, 0), None);
        assert_eq!(run(&rows, 0), Some(2560));
        let old = Arc::clone(&rows);
        Arc::make_mut(&mut rows)[0] = Value::Str(Arc::new("é|-2|3".into()));
        assert_eq!(run(&rows, 0), None);
        assert_eq!(run(&rows, 0), Some(2550));
        assert_eq!(run(&old, 0), None);
        assert_eq!(run(&old, 0), Some(2560));
        for field in ["bad", "é|9999999999|3", "é|2|bad"] {
            Arc::make_mut(&mut rows)[1] = Value::Str(Arc::new(field.into()));
            assert_eq!(run(&rows, 0), None);
            assert_eq!(run(&rows, 0), None);
            assert!(cache.lock().unwrap().values.is_empty());
        }
        assert_eq!(plan.repeated(&cache, &rows, "é", 3, 0), None);
        assert_eq!(plan.repeated(&cache, &Arc::new(vec![Value::Int(1); 8193]), "|", 3, 0), None);
    }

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
    fn scalar_projections_preserve_stack_order_and_refusals() {
        for parts in [
            &[" 5 ", "日é", "-3"][..],
            &["9223372036854775807", "xy", "2"],
            &["x", "abc", "1"],
            &["2", "", "0"],
            &["8", "abc"],
        ] {
            for op in [Op::Add, Op::Sub, Op::Mul, Op::Rem] {
                let p =
                    Plan(vec![Op::Acc, Op::Int(0), Op::Bytes(1), op, Op::Int(2), Op::Sub, Op::Add]);
                assert_eq!(p.run(parts, 13), p.run_stack(parts, 13));
            }
        }
        let p = Plan(vec![
            Op::Acc,
            Op::Chars(0),
            Op::Literal(3),
            Op::Mul,
            Op::Int(1),
            Op::Rem,
            Op::Sub,
        ]);
        assert_eq!(p.run(&["日é", "4"], 10), Some(8));
        assert_eq!(p.run(&["日é", "0"], 10), None);
        let regrouped =
            Plan(vec![Op::Acc, Op::Int(0), Op::Int(1), Op::Mul, Op::Add, Op::Int(2), Op::Sub]);
        assert_eq!(regrouped.run(&["2", "3", "4"], 10), Some(12));
        let nested =
            Plan(vec![Op::Acc, Op::Int(0), Op::Acc, Op::Add, Op::Int(1), Op::Mul, Op::Sub]);
        assert_eq!(nested.run(&["2", "3"], 5), Some(-16));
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
