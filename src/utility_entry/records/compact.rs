//! Borrow canonical scalars from compact JSON objects. Each object occupies
//! one contiguous range of slots, including all its descendants. Anything
//! outside this small grammar retries the entire input through serde_json.
use super::Json;

struct Slot<'a> {
    name: &'a [u8],
    scalar: Option<&'a [u8]>,
    end: usize,
}

fn string(input: &mut &[u8]) -> Option<()> {
    let bytes = input.strip_prefix(b"\"")?;
    for (i, &byte) in bytes.iter().enumerate() {
        match byte {
            b'"' => {
                *input = &bytes[i + 1..];
                return Some(());
            }
            b'\\' | 0..=31 | 128..=255 => return None,
            _ => {}
        }
    }
    None
}

fn scalar(input: &mut &[u8]) -> Option<()> {
    *input = match input.first()? {
        b'"' => return string(input),
        b't' => input.strip_prefix(b"true")?,
        b'f' => input.strip_prefix(b"false")?,
        b'n' => input.strip_prefix(b"null")?,
        b'0' => &input[1..],
        _ => {
            // Exclude negative zero, leading zeros and values requiring
            // float or wide integer conversion. The caller checks delimiters.
            let digits = input.strip_prefix(b"-").unwrap_or(input);
            if !matches!(digits.first()?, b'1'..=b'9') {
                return None;
            }
            let n = digits.iter().take_while(|b| b.is_ascii_digit()).count();
            if n > 18 {
                return None;
            }
            &digits[n..]
        }
    };
    Some(())
}

fn object<'a>(input: &mut &'a [u8], slots: &mut Vec<Slot<'a>>, depth: usize) -> Option<()> {
    if depth > 40 {
        return None;
    }
    *input = input.strip_prefix(b"{")?;
    if let Some(rest) = input.strip_prefix(b"}") {
        *input = rest;
        return Some(());
    }
    loop {
        let start = *input;
        string(input)?;
        let name = &start[1..start.len() - input.len() - 1];
        *input = input.strip_prefix(b":")?;
        let index = slots.len();
        if index >= 256 {
            return None;
        }
        if input.first() == Some(&b'{') {
            slots.push(Slot { name, scalar: None, end: 0 });
            object(input, slots, depth + 1)?;
            slots[index].end = slots.len();
        } else {
            let start = *input;
            scalar(input)?;
            let value = &start[..start.len() - input.len()];
            slots.push(Slot { name, scalar: Some(value), end: index + 1 });
        }
        match input.split_first()? {
            (b'}', rest) => {
                *input = rest;
                return Some(());
            }
            (b',', rest) => *input = rest,
            _ => return None,
        }
    }
}

fn project<'a>(slots: &[Slot<'a>], path: &[&str]) -> Option<&'a [u8]> {
    let mut range = 0..slots.len();
    for (level, key) in path.iter().enumerate() {
        let mut found = None;
        // Keep the last occurrence of a duplicate key, like serde_json.
        while range.start < range.end {
            let i = range.start;
            let field = &slots[i];
            if field.name == key.as_bytes() {
                found = Some((i, field));
            }
            range.start = field.end;
        }
        let Some((i, field)) = found else { return Some(b"null") };
        if level + 1 == path.len() {
            return field.scalar;
        }
        if let Some(value) = field.scalar {
            return (value == b"null").then_some(b"null");
        }
        range = i + 1..field.end;
    }
    None
}

pub(super) fn execute(plan: &Json, mut input: &[u8], out: &mut Vec<u8>) -> Option<()> {
    let mut slots = Vec::with_capacity(8);
    loop {
        while matches!(input.first(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            input = &input[1..];
        }
        if input.is_empty() {
            return Some(());
        }
        slots.clear();
        object(&mut input, &mut slots, 0)?;
        plan.emit(out, |path, out| {
            out.extend_from_slice(project(&slots, path)?);
            Some(())
        })?;
    }
}
