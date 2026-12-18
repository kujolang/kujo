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

// Uniform unsigned decimal columns can be counted as they are read. A
// power-of-two ring avoids a separate min/max pass. Its indices are unique
// within the observed interval only when max - min < capacity. Never emit
// anything until the entire interval and every separator have been checked.
fn fixed_width(text: &[u8]) -> Option<String> {
    if text.len() < 4096 {
        return None;
    }
    let body = text.strip_prefix(b"[")?.strip_suffix(b"]")?;
    let width = body.get(..9)?.iter().position(|&b| b == b',')?;
    macro_rules! scan {
        ($w:literal) => {
            if body[width + 1] == b' ' {
                count_column::<$w, { $w + 2 }>(body)
            } else {
                count_column::<$w, { $w + 1 }>(body)
            }
        };
    }
    match width {
        3 => scan!(3),
        4 => scan!(4),
        5 => scan!(5),
        6 => scan!(6),
        7 => scan!(7),
        8 => scan!(8),
        _ => None,
    }
}

fn count_column<const W: usize, const STRIDE: usize>(body: &[u8]) -> Option<String> {
    let chunks = body.chunks_exact(STRIDE);
    let last = chunks.remainder();
    if last.len() != W {
        return None;
    }
    let n = chunks.len() + 1;
    // At most 256 KiB. Saturated counters and sparse intervals retry
    // through the full signed-integer path, which also handles duplicates.
    let cap = n.next_power_of_two().min(1 << 18);
    let mask = cap - 1;
    let mut counts = vec![0u8; cap];
    let mut lo = usize::MAX;
    let mut hi = 0;
    for chunk in chunks.chain(std::iter::once(last)) {
        if chunk.len() == STRIDE && (chunk[W] != b',' || (STRIDE == W + 2 && chunk[W + 1] != b' '))
        {
            return None;
        }
        let digits = chunk.get(..W)?;
        if digits[0] == b'0' {
            return None;
        }
        let mut value = 0usize;
        let mut invalid = false;
        for &byte in digits {
            let digit = byte.wrapping_sub(b'0');
            invalid |= digit > 9;
            value = value * 10 + digit as usize;
        }
        if invalid {
            return None;
        }
        lo = lo.min(value);
        hi = hi.max(value);
        let slot = &mut counts[value & mask];
        *slot = slot.checked_add(1)?;
    }
    if hi - lo >= cap {
        return None;
    }
    let mut out = Vec::with_capacity(n * (W + 1) + 1);
    out.push(b'[');
    let mut token = [b','; 9];
    token[..W].copy_from_slice(itoa::Buffer::new().format(lo).as_bytes());
    for value in lo..=hi {
        for _ in 0..counts[value & mask] {
            out.extend_from_slice(&token[..W + 1]);
        }
        // Consecutive table entries differ by one, even across empty slots.
        for digit in token[..W].iter_mut().rev() {
            if *digit < b'9' {
                *digit += 1;
                break;
            }
            *digit = b'0';
        }
    }
    *out.last_mut()? = b']';
    crate::runtime_limits::validated_text(out)
}

pub(super) fn encode(text: &str) -> Option<String> {
    if let Some(sorted) = fixed_width(text.as_bytes()) {
        return Some(sorted);
    }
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
    fn packed_integer_sort_ring_checks_width_wrap_and_fallback() {
        for width in 3..=8 {
            let base = 10usize.pow(width - 1);
            for sep in [",", ", "] {
                let mut nums: Vec<_> =
                    (0..1500).map(|i| base + i * 37 % 875.min(base * 8)).collect();
                let raw = format!(
                    "[{}]",
                    nums.iter().map(usize::to_string).collect::<Vec<_>>().join(sep)
                );
                nums.sort_unstable();
                assert_eq!(
                    fixed_width(raw.as_bytes()).unwrap(),
                    serde_json::to_string(&nums).unwrap()
                );
                for pos in [1, raw.len() - 2, 1 + width as usize] {
                    let mut bad = raw.clone().into_bytes();
                    bad[pos] = b'x';
                    assert!(fixed_width(&bad).is_none());
                }
            }
        }
        let raw = format!(
            "[{}]",
            (10000..11024).rev().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
        );
        for wrong in ["00001", "-1000", "1e002", "11024"] {
            let s = raw.replacen("11023", wrong, 1);
            assert!(fixed_width(s.as_bytes()).is_none());
        }
        let repeats = format!("[{}]", vec!["3333"; 1200].join(","));
        assert!(fixed_width(repeats.as_bytes()).is_none());
        assert_eq!(encode(&repeats).unwrap(), repeats);
    }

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
