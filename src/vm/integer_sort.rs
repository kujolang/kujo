//! Terminal integer array operations. Never allocate a histogram proportional
//! to an untrusted numeric range, and preserve every duplicate.
use std::sync::Arc;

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
fn fixed_width(source: &mut Arc<String>) -> Option<String> {
    let text = source.as_bytes();
    if text.len() < 4096 {
        return None;
    }
    let body = text.strip_prefix(b"[")?.strip_suffix(b"]")?;
    let width = body.get(..9)?.iter().position(|&b| b == b',')?;
    let spaced = body[width + 1] == b' ';
    macro_rules! scan {
        ($w:literal) => {
            if spaced {
                count_column::<$w, { $w + 2 }>(source)
            } else {
                count_column::<$w, { $w + 1 }>(source)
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

// Pad with ASCII zeroes, check all eight digit lanes and combine adjacent
// pairs, then groups of four. Explicit little-endian loads keep byte order
// independent of the host. Non-ASCII input must fail before lane arithmetic.
#[inline]
fn decimal<const W: usize>(digits: &[u8]) -> Option<usize> {
    if digits[0] == b'0' {
        return None;
    }
    let mut padded = [b'0'; 8];
    padded[8 - W..].copy_from_slice(digits);
    let word = u64::from_le_bytes(padded);
    let d = word.wrapping_sub(0x3030_3030_3030_3030);
    if (word | d | word.wrapping_add(0x4646_4646_4646_4646)) & 0x8080_8080_8080_8080 != 0 {
        return None;
    }
    let pairs = (d * 10 + (d >> 8)) & 0x00ff_00ff_00ff_00ff;
    let quads = (pairs * 100 + (pairs >> 16)) & 0x0000_ffff_0000_ffff;
    Some(((quads as u32) * 10000 + (quads >> 32) as u32) as usize)
}

fn count_column<const W: usize, const STRIDE: usize>(source: &mut Arc<String>) -> Option<String> {
    let body = &source.as_bytes()[1..source.len() - 1];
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
    for chunk in chunks {
        if chunk[W] != b',' || (STRIDE == W + 2 && chunk[W + 1] != b' ') {
            return None;
        }
        let value = decimal::<W>(&chunk[..W])?;
        lo = lo.min(value);
        hi = hi.max(value);
        let slot = &mut counts[value & mask];
        *slot = slot.checked_add(1)?;
    }
    let value = decimal::<W>(last)?;
    lo = lo.min(value);
    hi = hi.max(value);
    let slot = &mut counts[value & mask];
    *slot = slot.checked_add(1)?;
    if hi - lo >= cap {
        return None;
    }
    emit_column::<W>(source, n, &counts, lo, hi)
}

// The output layout depends on the digit width only. Share each emitter
// across compact and space-separated inputs to reduce executable size.
#[inline(never)]
fn emit_column<const W: usize>(
    source: &mut Arc<String>,
    n: usize,
    counts: &[u8],
    lo: usize,
    hi: usize,
) -> Option<String> {
    let mask = counts.len() - 1;
    // Validation is complete. Only consume a uniquely owned terminal
    // argument. Aliased strings and all failed probes remain untouched.
    let mut out = match Arc::get_mut(source) {
        Some(input) => std::mem::take(input).into_bytes(),
        None => Vec::with_capacity(n * (W + 1) + 1),
    };
    out.clear();
    out.push(b'[');
    let mut token = [b','; 9];
    token[..W].copy_from_slice(itoa::Buffer::new().format(lo).as_bytes());
    let mut value = lo;
    while value <= hi {
        let offset = value & mask;
        // In a complete decimal decade only the last digit changes. Test
        // the actual counts before writing, including near the ring wrap.
        let decade = token[W - 1] == b'0'
            && hi - value >= 9
            && counts.get(offset..offset + 10) == Some(&[1u8; 10][..]);
        let carry = if decade {
            // One capacity check for ten validated decimal tokens. The
            // width is constant, so the copies have fixed sizes.
            let mut block = [b','; 90];
            let block = &mut block[..10 * (W + 1)];
            for (i, word) in block.chunks_exact_mut(W + 1).enumerate() {
                word[..W - 1].copy_from_slice(&token[..W - 1]);
                word[W - 1] = b'0' + i as u8;
            }
            out.extend_from_slice(block);
            value += 10;
            W - 1
        } else {
            for _ in 0..counts[offset] {
                out.extend_from_slice(&token[..W + 1]);
            }
            value += 1;
            W
        };
        for digit in token[..carry].iter_mut().rev() {
            if *digit < b'9' {
                *digit += 1;
                break;
            }
            *digit = b'0';
        }
    }
    *out.last_mut()? = b']';
    // Only decimal ASCII, commas and brackets have been appended.
    crate::runtime_limits::validated_text(out)
}

pub(super) fn encode_argument(text: &mut Arc<String>) -> Option<String> {
    if let Some(sorted) = fixed_width(text) {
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

    fn encode(text: &str) -> Option<String> {
        encode_argument(&mut Arc::new(text.to_owned()))
    }

    #[test]
    fn packed_integer_sort_decimal_lanes_and_buffer_ownership() {
        for i in 0..8 {
            for b in 0..=255u8 {
                let mut word = *b"98765432";
                word[i] = b;
                let expected = std::str::from_utf8(&word)
                    .ok()
                    .filter(|s| s.bytes().all(|v| v.is_ascii_digit()) && !s.starts_with('0'))
                    .and_then(|s| s.parse::<usize>().ok());
                assert_eq!(decimal::<8>(&word), expected, "{i} {b}");
            }
        }
        for start in [9901, 10236, 10993, 99991, 100003, 9999981] {
            let mut numbers: Vec<_> = (start..start + 1800).rev().collect();
            numbers[42] = numbers[41];
            let input = serde_json::to_string(&numbers).unwrap();
            numbers.sort_unstable();
            assert_eq!(encode(&input).unwrap(), serde_json::to_string(&numbers).unwrap());
        }
        let mut input = Arc::new(format!(
            "[{}]",
            (100000..102048).rev().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
        ));
        let alias = input.clone();
        let sorted = encode_argument(&mut input).unwrap();
        assert!(Arc::ptr_eq(&alias, &input));
        assert!(alias.starts_with("[102047, "));
        drop(alias);
        let ptr = input.as_ptr();
        let reused = encode_argument(&mut input).unwrap();
        assert_eq!(ptr, reused.as_ptr());
        assert_eq!(reused, sorted);
        let mut malformed = Arc::new(sorted.replace("102047", "10204x"));
        let original = malformed.as_str().to_owned();
        assert!(encode_argument(&mut malformed).is_none());
        assert_eq!(*malformed, original);
    }

    #[test]
    fn packed_integer_sort_spacing_and_wrap_have_identical_output() {
        for first in [16380, 99990, 131069] {
            let mut values: Vec<_> = (first..first + 10000).rev().collect();
            values[99] = values[100];
            let compact = serde_json::to_string(&values).unwrap();
            values.sort_unstable();
            let expected = serde_json::to_string(&values).unwrap();
            for input in [compact.replace(",", ", "), compact] {
                assert_eq!(encode(&input).unwrap(), expected);
            }
        }
    }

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
                    fixed_width(&mut Arc::new(raw.clone())).unwrap(),
                    serde_json::to_string(&nums).unwrap()
                );
                for pos in [1, raw.len() - 2, 1 + width as usize] {
                    let mut bad = raw.clone().into_bytes();
                    bad[pos] = b'x';
                    assert!(fixed_width(&mut Arc::new(String::from_utf8(bad).unwrap())).is_none());
                }
            }
        }
        let raw = format!(
            "[{}]",
            (10000..11024).rev().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
        );
        for wrong in ["00001", "-1000", "1e002", "11024"] {
            let s = raw.replacen("11023", wrong, 1);
            assert!(fixed_width(&mut Arc::new(s)).is_none());
        }
        let repeats = format!("[{}]", vec!["3333"; 1200].join(","));
        assert!(fixed_width(&mut Arc::new(repeats.clone())).is_none());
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
