//! Terminal integer array operations. Never allocate a histogram proportional
//! to an untrusted numeric range, and preserve every duplicate.
fn histogram(values: &[i64]) -> Option<(i64, Vec<u32>)> {
    if values.len() >= 256 {
        let (mut lo, mut hi) = (i64::MAX, i64::MIN);
        for &x in values.iter() {
            lo = lo.min(x);
            hi = hi.max(x);
        }
        let span = hi.abs_diff(lo);
        // Limit counters to 1 MiB and no more space than the values.
        if span < 262144
            && span < (values.len() as u64).saturating_mul(2)
            && values.len() <= u32::MAX as usize
        {
            let mut counts = vec![0u32; span as usize + 1];
            for &v in values.iter() {
                counts[(v - lo) as usize] += 1;
            }
            return Some((lo, counts));
        }
    }
    None
}

// Accept only the common compact decimal subset. Escalate all ambiguous
// syntax, negative zero, long integers and other whitespace to serde_json.
fn short_integers(input: &[u8]) -> Option<Vec<i64>> {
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

pub(super) fn encode(text: &str) -> Option<String> {
    let mut values =
        short_integers(text.as_bytes()).or_else(|| serde_json::from_str::<Vec<i64>>(text).ok())?;
    let Some((lo, counts)) = histogram(&values) else {
        values.sort_unstable();
        return serde_json::to_string(&values).ok();
    };
    // Emit ascending runs straight into the output. Repeated values need
    // one decimal conversion, and the unsorted input can be dropped early.
    drop(values);
    let mut out = String::with_capacity(text.len().min(8 << 20));
    out.push('[');
    let mut digits = itoa::Buffer::new();
    for (offset, count) in counts.into_iter().enumerate() {
        if count == 0 {
            continue;
        }
        let repr = digits.format(lo + offset as i64);
        for _ in 0..count {
            out.push_str(repr);
            out.push(',');
        }
    }
    // Only nonempty arrays qualify for a histogram.
    out.pop();
    out.push(']');
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_integer_sort_dense_sparse_and_repeated() {
        for base in [i64::MIN, -250, 0, i64::MAX - 511] {
            for stride in [1, 7, 64, 511] {
                let values: Vec<_> = (0..1024).map(|i| base + (i * stride) % 512).collect();
                let mut expected = values.clone();
                expected.sort_unstable();
                assert!(histogram(&values).is_some());
                assert_eq!(
                    encode(&serde_json::to_string(&values).unwrap()).unwrap(),
                    serde_json::to_string(&expected).unwrap()
                );
            }
        }
        let extremes = [i64::MAX, 0, i64::MIN, -1].repeat(100);
        let mut expected = extremes.clone();
        expected.sort_unstable();
        assert!(histogram(&extremes).is_none());
        assert_eq!(
            encode(&serde_json::to_string(&extremes).unwrap()).unwrap(),
            serde_json::to_string(&expected).unwrap()
        );
    }

    #[test]
    fn packed_integer_sort_decimal_subset_matches_serde() {
        for a in [
            "",
            "1",
            "-1",
            "0",
            "-0",
            "01",
            "-02",
            "+3",
            " 4",
            "1.",
            "5e2",
            "null",
            "true",
            "10,",
            "999999999999999999",
            "9223372036854775808",
            "-9223372036854775808",
        ] {
            for sep in [",", ", ", ",  ", ",\n", " ", ",,", "."] {
                let input = format!("[{a}{sep}0, -5]");
                let expected = serde_json::from_str::<Vec<i64>>(&input).ok().map(|mut v| {
                    v.sort_unstable();
                    serde_json::to_string(&v).unwrap()
                });
                assert_eq!(encode(&input), expected, "{input}");
            }
        }
        assert_eq!(short_integers(b"[4, 0,-7]"), Some(vec![4, 0, -7]));
    }
}
