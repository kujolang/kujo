use super::*;
fn ranges(s: &str) -> Result<Vec<(usize, usize)>> {
    let mut v = Vec::new();
    for token in s.split([',', ' ', '\t']) {
        let (lo, hi) = token.split_once('-').unwrap_or((token, token));
        if lo.is_empty() && hi.is_empty() {
            return Err(bad("empty range"));
        }
        let a = if lo.is_empty() { 1 } else { number(lo)? };
        let b = if hi.is_empty() { usize::MAX } else { number(hi)? };
        if a == 0 || a > b {
            return Err(bad("invalid range"));
        }
        v.push((a, b));
    }
    v.sort_unstable();
    let mut out: Vec<(usize, usize)> = vec![];
    for (a, b) in v {
        if let Some(last) = out.last_mut() {
            if a <= last.1 {
                last.1 = last.1.max(b);
                continue;
            }
        }
        out.push((a, b))
    }
    Ok(out)
}
// Ranges are sorted and disjoint. Keep adjacent ranges separate for --output-delimiter.
fn cut_bytes(
    w: &mut dyn Write,
    row: &[u8],
    ranges: &[(usize, usize)],
    complement: bool,
    join: &[u8],
) -> Result<()> {
    let mut seen = false;
    let mut emit = |part: &[u8]| -> Result<()> {
        if !part.is_empty() {
            if seen {
                w.write_all(join)?;
            }
            seen = true;
            w.write_all(part)?;
        }
        Ok(())
    };
    let mut cursor = 0;
    for &(lo, hi) in ranges {
        let start = (lo - 1).min(row.len());
        let end = hi.min(row.len());
        if complement {
            emit(&row[cursor..start])?;
        } else {
            emit(&row[start..end])?;
        }
        cursor = end;
        if cursor == row.len() {
            break;
        }
    }
    if complement {
        emit(&row[cursor..])?;
    }
    Ok(())
}

fn cut(o: &Opt, w: &mut dyn Write) -> Result<()> {
    let fields = o.has('f');
    if o.flags.matches(['b', 'c', 'f']).count() != 1 || !fields && (o.has('s') || o.has('d')) {
        return Err(bad("choose one of -b, -c, -f"));
    }
    let a = ranges(o.val('f').or(o.val('b')).or(o.val('c')).unwrap())?;
    let delim = match o.val('d').unwrap_or("\t").as_bytes() {
        [] => 0,
        [b] => *b,
        _ => return Err(bad("expected one delimiter byte")),
    };
    let default = [delim];
    let join = match o.val('o') {
        Some("") => &[0][..],
        Some(v) => v.as_bytes(),
        None if fields => &default,
        None => &[],
    };
    let mut v = Vec::new();
    let sep = o.sep();
    let complement = o.has('!');
    for p in o.files() {
        let mut r = o.input(&p)?;
        while read_record(&mut *r, sep, &mut v)? {
            if v.last() == Some(&sep) {
                v.pop();
            }
            if !fields {
                cut_bytes(w, &v, &a, complement, join)?;
            } else if !v.contains(&delim) {
                if o.has('s') {
                    continue;
                }
                w.write_all(&v)?
            } else {
                let mut next = 0;
                let mut seen = false;
                for (i, part) in v.split(|&c| c == delim).enumerate() {
                    let idx = i + 1;
                    while next < a.len() && a[next].1 < idx {
                        next += 1
                    }
                    if (next < a.len() && a[next].0 <= idx) != complement {
                        if seen {
                            w.write_all(join)?;
                        }
                        seen = true;
                        w.write_all(part)?
                    }
                }
            }
            w.write_all(&[sep])?
        }
    }
    Ok(())
}
pub(super) fn escape(s: &[u8]) -> (u8, usize) {
    if s.len() < 2 || s[0] != 92 {
        return (s[0], 1);
    }
    let b = match s[1] {
        b'a' => 7,
        b'b' => 8,
        b'f' => 12,
        b'n' => 10,
        b'r' => 13,
        b't' => 9,
        b'v' => 11,
        b'e' | b'E' => 27,
        b'0'..=b'7' => {
            let mut v = 0u8;
            let mut i = 1;
            while i < s.len() && i <= 3 && matches!(s[i], b'0'..=b'7') {
                v = v.wrapping_mul(8).wrapping_add(s[i] - 48);
                i += 1
            }
            return (v, i);
        }
        c => c,
    };
    (b, 2)
}
fn set(mut s: &[u8], target: usize) -> Result<Vec<u8>> {
    let mut out = vec![];
    while !s.is_empty() {
        if s.starts_with(b"[:") {
            let i = s
                .windows(2)
                .position(|w| w == b":]")
                .filter(|&i| i >= 2)
                .ok_or_else(|| bad("bad class"))?;
            let class = &s[2..i];
            for b in 0..=255u8 {
                if match class {
                    b"lower" => b.is_ascii_lowercase(),
                    b"upper" => b.is_ascii_uppercase(),
                    b"digit" => b.is_ascii_digit(),
                    b"alnum" => b.is_ascii_alphanumeric(),
                    b"alpha" => b.is_ascii_alphabetic(),
                    b"space" => b.is_ascii_whitespace() || b == 11,
                    b"blank" => b == 9 || b == 32,
                    b"print" => b == 32 || b.is_ascii_graphic(),
                    b"punct" => b.is_ascii_punctuation(),
                    b"cntrl" => b.is_ascii_control(),
                    b"xdigit" => b.is_ascii_hexdigit(),
                    b"graph" => b.is_ascii_graphic(),
                    _ => return Err(bad("unknown class")),
                } {
                    out.push(b)
                }
            }
            s = &s[i + 2..];
            continue;
        }
        if s.len() >= 4 && s[0] == 91 && s[2] == 42 {
            let end = s.iter().position(|&c| c == 93).ok_or_else(|| bad("bad repetition"))?;
            let count = if end == 3 {
                target.saturating_sub(out.len())
            } else {
                number(std::str::from_utf8(&s[3..end]).map_err(|_| bad("bad count"))?)?
            };
            if count > MAX - out.len() {
                return Err(bad("set too large"));
            }
            out.resize(out.len() + count, s[1]);
            s = &s[end + 1..];
            continue;
        }
        let (a, n) = escape(s);
        s = &s[n..];
        if s.len() >= 2 && s[0] == 45 {
            let (b, n) = escape(&s[1..]);
            if a > b {
                return Err(bad("reversed range"));
            }
            out.extend(a..=b);
            s = &s[n + 1..]
        } else {
            out.push(a)
        }
        if out.len() > MAX {
            return Err(bad("set too large"));
        }
    }
    Ok(out)
}
fn tr(o: &Opt, w: &mut dyn Write) -> Result<()> {
    let del = o.has('d');
    let sq = o.has('s');
    let two = o.args.len() == 2;
    if !(1..=2).contains(&o.args.len()) || del && sq != two || !del && !sq && !two {
        return Err(bad("invalid sets"));
    }
    let mut first = set(o.args[0].as_bytes(), 0)?;
    if o.has('c') || o.has('C') {
        first = (0..=255).filter(|c| !first.contains(c)).collect()
    }
    let second = if two { set(o.args[1].as_bytes(), first.len())? } else { first.clone() };
    let mut map: [Option<u8>; 256] = std::array::from_fn(|i| Some(i as u8));
    let mut squeeze = [false; 256];
    for &c in &second {
        squeeze[c as usize] = sq
    }
    for (i, &c) in first.iter().enumerate() {
        if del {
            map[c as usize] = None
        } else if let Some(&v) = second.get(i) {
            map[c as usize] = Some(v)
        } else if !o.has('t') {
            map[c as usize] = Some(*second.last().ok_or_else(|| bad("empty set"))?)
        }
    }
    let mut prev = None;
    let mut r = io::stdin().lock();
    let mut bytes = [0; 32768];
    loop {
        let n = r.read(&mut bytes)?;
        if n == 0 {
            break;
        }
        let mut used = 0;
        for j in 0..n {
            if let Some(c) = map[bytes[j] as usize] {
                if !squeeze[c as usize] || prev != Some(c) {
                    bytes[used] = c;
                    used += 1;
                    prev = Some(c)
                }
            }
        }
        w.write_all(&bytes[..used])?
    }
    Ok(())
}
pub(super) fn run(t: &str, o: &Opt, w: &mut dyn Write) -> Result<u8> {
    if t == "tr" {
        tr(o, w)?
    } else {
        cut(o, w)?
    }
    Ok(0)
}
