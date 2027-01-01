use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
fn cat(o: &Opt, w: &mut dyn Write) -> Result<()> {
    let (mut line, mut start, mut blank) = (0u64, true, false);
    let number_nonblank = o.has('b');
    let number = o.has('n');
    let squeeze = o.has('s');
    let ends = o.flags.contains(['A', 'e', 'E']);
    let tabs = o.flags.contains(['A', 't', 'T']);
    let visible = o.flags.contains(['A', 'e', 't', 'v']);
    for path in o.files() {
        let mut r = o.input(&path)?;
        if !number_nonblank && !number && !squeeze && !ends && !tabs && !visible {
            io::copy(&mut r, w)?;
            continue;
        }
        let mut b = [0; 65536];
        loop {
            let n = r.read(&mut b)?;
            if n == 0 {
                break;
            }
            let mut rest = &b[..n];
            while !rest.is_empty() {
                let len = memchr::memchr(b'\n', rest).unwrap_or(rest.len());
                let (text, tail) = rest.split_at(len);
                let terminated = !tail.is_empty();
                rest = tail.get(1..).unwrap_or_default();
                let empty = start && text.is_empty();
                if squeeze && blank && empty {
                    continue;
                }
                if start && if number_nonblank { !empty } else { number } {
                    line += 1;
                    write!(w, "{line:6}\t")?;
                }
                blank = empty;
                start = terminated;
                if !visible && !tabs {
                    w.write_all(text)?;
                } else {
                    let mut from = 0;
                    for (idx, &c) in text.iter().enumerate() {
                        if c == b'\t' && !tabs || c != b'\t' && (!visible || (32..127).contains(&c))
                        {
                            continue;
                        }
                        w.write_all(&text[from..idx])?;
                        from = idx + 1;
                        if c >= 128 {
                            w.write_all(b"M-")?;
                        }
                        match c & 127 {
                            127 => w.write_all(b"^?")?,
                            b @ 0..=31 => w.write_all(&[94, b + 64])?,
                            b => w.write_all(&[b])?,
                        }
                    }
                    w.write_all(&text[from..])?;
                }
                if terminated {
                    w.write_all(if ends { b"$\n" } else { b"\n" })?;
                }
            }
        }
    }
    Ok(())
}
fn wc(o: &Opt, w: &mut dyn Write) -> Result<()> {
    let flags = if o.flags.is_empty() { "lwc" } else { &o.flags };
    let lines = flags.contains('l');
    let words = flags.contains('w');
    let columns = flags.contains('L');
    let byte_only = !words && !columns && !flags.contains('m');
    let mut rows = vec![];
    let mut total = [0u64; 5];
    let mut width = 1;
    for p in o.files() {
        let mut r = o.input(&p)?;
        let mut t = [0u64; 5];
        let mut col = 0;
        let mut word = false;
        let mut pending = Vec::new();
        let mut buf = [0; 65536];
        loop {
            let n = r.read(&mut buf)?;
            if n == 0 {
                break;
            }
            t[3] += n as u64;
            let chunk = &buf[..n];
            if byte_only || !columns && pending.is_empty() && chunk.is_ascii() {
                if lines {
                    t[0] += memchr::memchr_iter(b'\n', chunk).count() as u64;
                }
                if !byte_only {
                    t[2] += n as u64;
                    if words {
                        for &c in chunk {
                            // Unicode whitespace includes ASCII vertical tab.
                            let next = !matches!(c, 9..=13 | 32);
                            t[1] += u64::from(!word && next);
                            word = next;
                        }
                    }
                }
                continue;
            }
            pending.extend_from_slice(chunk);
            let mut offset = 0;
            while offset < pending.len() {
                let s = &pending[offset..];
                let (valid, skip) = match std::str::from_utf8(s) {
                    Ok(s) => (s, Some(0)),
                    Err(e) => (std::str::from_utf8(&s[..e.valid_up_to()]).unwrap(), e.error_len()),
                };
                for c in valid.chars() {
                    t[2] += 1;
                    if c == '\n' {
                        t[0] += 1
                    }
                    if !word && !c.is_whitespace() {
                        t[1] += 1
                    }
                    word = !c.is_whitespace();
                    match c {
                        '\n' | '\r' | '\x0c' => col = 0,
                        '\t' => col += 8 - col % 8,
                        c if !c.is_control() => col += 1,
                        _ => {}
                    }
                    t[4] = t[4].max(col);
                }
                offset += valid.len();
                if let Some(k) = skip {
                    offset += k
                } else {
                    break;
                }
            }
            pending.drain(..offset);
        }
        for i in 0..4 {
            total[i] += t[i]
        }
        total[4] = total[4].max(t[4]);
        rows.push((p, t))
    }
    let mode = o.total.as_deref().unwrap_or("auto");
    if mode == "only" {
        rows.clear()
    }
    if matches!(mode, "always" | "only") || mode == "auto" && rows.len() > 1 {
        rows.push(("total".into(), total))
    }
    if mode != "only" && (flags.len() > 1 || rows.len() > 1) {
        width = if rows.iter().any(|r| r.0 == "-") { 7 } else { total[3].to_string().len() }
    }
    for (p, t) in rows {
        let fields = "lwmcL"
            .chars()
            .zip(t)
            .filter(|(c, _)| flags.contains(*c))
            .map(|(_, v)| format!("{v:width$}"))
            .collect::<Vec<_>>();
        write!(w, "{}", fields.join(" "))?;
        if mode != "only" && (!o.args.is_empty() || p == "total") {
            write!(w, " {p}")?
        }
        writeln!(w)?
    }
    Ok(())
}
fn b64(o: &Opt, w: &mut dyn Write) -> Result<()> {
    if o.args.len() > 1 {
        return Err(bad("expected one input"));
    }
    let mut r = o.input(&o.files()[0])?;
    let wrap = o.num('w', 76)?;
    let mut col = 0;
    let mut buf = [0; 49152];
    let mut rem = Vec::with_capacity(buf.len() + 3);
    let decode = o.has('d');
    let ignore = o.has('i');
    let mut output = Vec::new();
    let mut padded = false;
    loop {
        let n = r.read(&mut buf)?;
        if decode {
            let chunk = &buf[..n];
            if !ignore && !chunk.contains(&10) {
                rem.extend_from_slice(chunk);
            } else {
                rem.extend(chunk.iter().copied().filter(|b| {
                    *b != 10 && (!ignore || b.is_ascii_alphanumeric() || b"+/=".contains(b))
                }));
            }
            if padded && !rem.is_empty() {
                return Err(io::Error::other("invalid input"));
            }
            let size = rem.len() / 4 * 4;
            if size > 0 {
                output.clear();
                STANDARD
                    .decode_vec(&rem[..size], &mut output)
                    .map_err(|_| io::Error::other("invalid input"))?;
                w.write_all(&output)?;
                padded = rem[size - 1] == b'=';
                rem.drain(..size);
            }
            if n == 0 && !rem.is_empty() {
                return Err(io::Error::other("invalid input"));
            }
        } else {
            rem.extend_from_slice(&buf[..n]);
            let size = if n == 0 { rem.len() } else { rem.len() / 3 * 3 };
            let encoded = STANDARD.encode(&rem[..size]);
            rem.drain(..size);
            let mut bytes = encoded.as_bytes();
            while !bytes.is_empty() {
                let take = if wrap == 0 { bytes.len() } else { bytes.len().min(wrap - col) };
                w.write_all(&bytes[..take])?;
                bytes = &bytes[take..];
                col += take;
                if col == wrap {
                    writeln!(w)?;
                    col = 0
                }
            }
        }
        if n == 0 {
            break;
        }
    }
    if wrap != 0 && col != 0 {
        writeln!(w)?
    }
    Ok(())
}
fn hex_pair(byte: u8) -> [u8; 2] {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    [DIGITS[(byte >> 4) as usize], DIGITS[(byte & 15) as usize]]
}

// Format one block after its offset. Canonical rows have two groups of
// eight padded byte columns followed by the printable characters.
fn hex_row(w: &mut dyn Write, row: &[u8], canonical: bool) -> Result<()> {
    const COLUMNS: usize = 2 * (1 + 8 * 3);
    let mut out = [b' '; COLUMNS + 3 + 16 + 2];
    let mut pos = 0;
    if canonical {
        out[COLUMNS + 2] = b'|';
        for (i, &byte) in row.iter().enumerate() {
            if i % 8 == 0 {
                pos += 1;
            }
            out[pos + 1..pos + 3].copy_from_slice(&hex_pair(byte));
            pos += 3;
            out[COLUMNS + 3 + i] = if (32..127).contains(&byte) { byte } else { b'.' };
        }
        pos = COLUMNS + 3 + row.len();
        out[pos] = b'|';
        pos += 1;
    } else {
        for pair in row.chunks(2) {
            out[pos + 1..pos + 3].copy_from_slice(&hex_pair(pair.get(1).copied().unwrap_or(0)));
            out[pos + 3..pos + 5].copy_from_slice(&hex_pair(pair[0]));
            pos += 5;
        }
    }
    out[pos] = b'\n';
    w.write_all(&out[..=pos])
}

fn hex(o: &Opt, w: &mut dyn Write) -> Result<()> {
    let mut skip = o.num('s', 0)?;
    let mut left = o.num('n', usize::MAX)?;
    let mut offset = 0;
    let mut block = [0u8; 16];
    let mut used = 0;
    let mut prev = None;
    let verbose = o.has('v');
    let mut repeated = false;
    let canonical = o.has('C');
    let width = if canonical { 8 } else { 7 };
    for path in o.files().into_iter().map(Some).chain([None]) {
        let mut r = match &path {
            Some(p) => o.input(p)?,
            None => Box::new(io::empty()) as Box<dyn BufRead>,
        };
        let skipped = io::copy(&mut r.by_ref().take(skip as u64), &mut io::sink())? as usize;
        skip -= skipped;
        offset += skipped;
        loop {
            while used < block.len() && left > 0 {
                let take = left.min(block.len() - used);
                match r.read(&mut block[used..used + take]) {
                    Ok(0) => break,
                    Ok(n) => {
                        used += n;
                        left -= n;
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e),
                }
            }
            if used == 0 || used < 16 && path.is_some() {
                break;
            }
            let row = &block[..used];
            if !verbose && used == 16 && prev == Some(block) {
                if !repeated {
                    writeln!(w, "*")?
                }
                repeated = true
            } else {
                repeated = false;
                write!(w, "{offset:0width$x}")?;
                hex_row(w, row, canonical)?;
            }
            offset += row.len();
            prev = Some(block);
            used = 0;
        }
    }
    if offset > 0 {
        writeln!(w, "{offset:0width$x}")?
    }
    Ok(())
}
pub(super) fn run(t: &str, o: &Opt, w: &mut dyn Write) -> Result<u8> {
    match t {
        "cat" => cat(o, w)?,
        "wc" => wc(o, w)?,
        "base64" => b64(o, w)?,
        _ => hex(o, w)?,
    }
    Ok(0)
}
