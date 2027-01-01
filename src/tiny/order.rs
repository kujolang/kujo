use super::*;
use std::{cmp::Ordering as Cmp, io::Seek};
fn line(r: &mut dyn BufRead, d: u8) -> Result<Option<Vec<u8>>> {
    Ok(record(r, d)?.map(|mut v| {
        if v.last() == Some(&d) {
            v.pop();
        }
        v
    }))
}
fn emit(w: &mut dyn Write, s: &[u8], sep: u8) -> Result<()> {
    w.write_all(s)?;
    w.write_all(&[sep])
}
fn uniq(o: &Opt, w: &mut dyn Write) -> Result<()> {
    if o.args.len() > 2 || o.has('D') && o.has('c') {
        return Err(bad("invalid uniq arguments"));
    }
    let fields = o.num('f', 0)?;
    let skip = o.num('s', 0)?;
    let width = o.num('w', usize::MAX)?;
    let mut r = o.input(&o.files()[0])?;
    let mut prev = Vec::new();
    let mut v = Vec::new();
    let mut key_range = 0..0;
    let sep = o.sep();
    let mut count = 0;
    let flush = |w: &mut dyn Write, v: &[u8], n: usize| -> Result<()> {
        if o.has('D') || n > 1 && o.has('u') || n == 1 && o.has('d') {
            return Ok(());
        }
        if o.has('c') {
            write!(w, "{n:7} ")?
        }
        emit(w, v, o.sep())
    };
    while read_record(&mut *r, sep, &mut v)? {
        if v.last() == Some(&sep) {
            v.pop();
        }
        let mut s = v.as_slice();
        for _ in 0..fields {
            if s.is_empty() {
                break;
            }
            while s.first().is_some_and(u8::is_ascii_whitespace) {
                s = &s[1..]
            }
            s = &s[s.iter().position(u8::is_ascii_whitespace).unwrap_or(s.len())..]
        }
        s = &s[s.len().min(skip)..];
        let start = v.len() - s.len();
        s = &s[..s.len().min(width)];
        if count != 0 {
            let key = &prev[key_range.clone()];
            if if o.has('i') { s.eq_ignore_ascii_case(key) } else { s == key } {
                if o.has('D') {
                    if count == 1 {
                        emit(w, &prev, sep)?
                    }
                    emit(w, &v, o.sep())?
                }
                count += 1;
                continue;
            }
            flush(w, &prev, count)?
        }
        key_range = start..start + s.len();
        std::mem::swap(&mut prev, &mut v);
        count = 1;
    }
    if count != 0 {
        flush(w, &prev, count)?
    }
    Ok(())
}
fn natural(mut a: &[u8], mut b: &[u8]) -> Cmp {
    while !a.is_empty() && !b.is_empty() {
        if a[0].is_ascii_digit() && b[0].is_ascii_digit() {
            let i = a.iter().take_while(|c| c.is_ascii_digit()).count();
            let j = b.iter().take_while(|c| c.is_ascii_digit()).count();
            let c = i.cmp(&j).then_with(|| a[..i].cmp(&b[..j]));
            if c != Cmp::Equal {
                return c;
            }
            a = &a[i..];
            b = &b[j..]
        } else {
            if a[0] != b[0] {
                return a[0].cmp(&b[0]);
            }
            a = &a[1..];
            b = &b[1..]
        }
    }
    a.len().cmp(&b.len())
}
fn numeric(s: &[u8], human: bool) -> f64 {
    let s = s.trim_ascii_start();
    let i = s.iter().take_while(|&&c| c.is_ascii_digit() || b"+-.eE".contains(&c)).count();
    let n = std::str::from_utf8(&s[..i]).unwrap().parse::<f64>().unwrap_or(0.);
    if human {
        if let Some(idx) =
            s.get(i).and_then(|c| b"KMGTPEZY".iter().position(|v| *v == c.to_ascii_uppercase()))
        {
            return n * 1024f64.powi(idx as i32 + 1);
        }
    }
    n
}
// Canonical decimal magnitude orders by digit count, whole digits, then fraction.
// Trimming trailing fractional zeros makes a shorter prefix sort first.
fn decimal(s: &[u8]) -> (bool, usize, &[u8], &[u8]) {
    let s = s.trim_ascii_start();
    let negative = s.starts_with(b"-");
    let digits = s.strip_prefix(b"-").or_else(|| s.strip_prefix(b"+")).unwrap_or(s);
    let end = digits.iter().take_while(|c| c.is_ascii_digit()).count();
    let whole = &digits[..end];
    let whole = &whole[whole.iter().take_while(|&&c| c == b'0').count()..];
    let tail = digits[end..].strip_prefix(b".").unwrap_or_default();
    let fraction = &tail[..tail.iter().take_while(|c| c.is_ascii_digit()).count()];
    let fraction = &fraction[..fraction.iter().rposition(|&c| c != b'0').map_or(0, |i| i + 1)];
    (negative && !(whole.is_empty() && fraction.is_empty()), whole.len(), whole, fraction)
}
fn decimal_cmp(a: &[u8], b: &[u8]) -> Cmp {
    let (na, la, wa, fa) = decimal(a);
    let (nb, lb, wb, fb) = decimal(b);
    nb.cmp(&na).then_with(|| {
        let magnitude = (la, wa, fa).cmp(&(lb, wb, fb));
        if na {
            magnitude.reverse()
        } else {
            magnitude
        }
    })
}
fn normalized(s: &[u8], dict: bool, printable: bool, fold: bool) -> impl Iterator<Item = u8> + '_ {
    s.iter()
        .copied()
        .filter(move |c| {
            (!dict || c.is_ascii_alphanumeric() || c.is_ascii_whitespace())
                && (!printable || matches!(c, 32..=126))
        })
        .map(move |c| if fold { c.to_ascii_uppercase() } else { c })
}
#[derive(Clone, Copy)]
enum Mode {
    Bytes,
    Decimal,
    Float { human: bool },
    Version,
    Month,
    Text { dict: bool, printable: bool, fold: bool },
}
#[derive(Clone, Copy)]
struct OrderingOptions {
    mode: Mode,
    trim: bool,
    reverse: bool,
}
impl OrderingOptions {
    fn parse(f: &str) -> Self {
        let mode = if f.contains('n') {
            Mode::Decimal
        } else if f.contains(['g', 'h']) {
            Mode::Float { human: f.contains('h') }
        } else if f.contains('V') {
            Mode::Version
        } else if f.contains('M') {
            Mode::Month
        } else if f.contains(['d', 'i', 'f']) {
            Mode::Text { dict: f.contains('d'), printable: f.contains('i'), fold: f.contains('f') }
        } else {
            Mode::Bytes
        };
        Self { mode, trim: f.contains('b'), reverse: f.contains('r') }
    }
    fn compare(self, a: &[u8], b: &[u8]) -> Cmp {
        let (a, b) = if self.reverse { (b, a) } else { (a, b) };
        let (a, b) = if self.trim { (a.trim_ascii_start(), b.trim_ascii_start()) } else { (a, b) };
        match self.mode {
            Mode::Bytes => a.cmp(b),
            Mode::Decimal => decimal_cmp(a, b),
            Mode::Float { human } => numeric(a, human).total_cmp(&numeric(b, human)),
            Mode::Version => natural(a, b),
            Mode::Month => {
                let month = |s: &[u8]| {
                    let name = s.trim_ascii_start().get(..3)?;
                    b"JANFEBMARAPRMAYJUNJULAUGSEPOCTNOVDEC"
                        .chunks(3)
                        .position(|m| name.eq_ignore_ascii_case(m))
                };
                month(a).cmp(&month(b))
            }
            Mode::Text { dict, printable, fold } => {
                normalized(a, dict, printable, fold).cmp(normalized(b, dict, printable, fold))
            }
        }
    }
}
struct Key {
    first: usize,
    last: usize,
    order: OrderingOptions,
}
fn key<'a>(s: &'a [u8], k: &Key, delimiter: Option<u8>) -> &'a [u8] {
    if let Some(d) = delimiter {
        let mut boundaries = memchr::memchr_iter(d, s);
        let start = if k.first == 1 {
            0
        } else {
            let Some(pos) = boundaries.nth(k.first - 2) else {
                return &[];
            };
            pos + 1
        };
        let end = if k.last == usize::MAX {
            s.len()
        } else {
            boundaries.nth(k.last - k.first).unwrap_or(s.len())
        };
        return &s[start..end];
    }
    let mut start = None;
    let mut count = 1;
    if k.first == 1 {
        start = Some(0)
    }
    for (i, &b) in s.iter().enumerate() {
        if b.is_ascii_whitespace() && i > 0 && !s[i - 1].is_ascii_whitespace() {
            if count == k.last {
                return &s[start.unwrap_or(i)..i];
            }
            count += 1;
            if count == k.first {
                start = Some(i)
            }
        }
    }
    &s[start.unwrap_or(s.len())..]
}
type Compare<'a> = dyn Fn(&[u8], &[u8]) -> Cmp + 'a;
fn temp(o: &Opt) -> Result<File> {
    o.writable()?;
    if let Some(dir) = o.val('T') {
        tempfile::tempfile_in(dir)
    } else {
        tempfile::tempfile()
    }
}
fn merge(o: &Opt, mut a: File, mut b: File, compare: &Compare) -> Result<File> {
    a.rewind()?;
    b.rewind()?;
    let mut a = BufReader::with_capacity(65536, a);
    let mut b = BufReader::with_capacity(65536, b);
    let mut w = BufWriter::with_capacity(65536, temp(o)?);
    let d = o.sep();
    let (mut x, mut y) = (Vec::new(), Vec::new());
    let mut have_left = read_record(&mut a, d, &mut x)?;
    let mut have_right = read_record(&mut b, d, &mut y)?;
    // Both runs are internal and every record includes its separator.
    while have_left && have_right {
        if compare(&x[..x.len() - 1], &y[..y.len() - 1]) != Cmp::Greater {
            w.write_all(&x)?;
            have_left = read_record(&mut a, d, &mut x)?;
        } else {
            w.write_all(&y)?;
            have_right = read_record(&mut b, d, &mut y)?;
        }
    }
    w.write_all(&x)?;
    w.write_all(&y)?;
    io::copy(&mut a, &mut w)?;
    io::copy(&mut b, &mut w)?;
    w.into_inner().map_err(|e| e.into_error())
}
fn sort(o: &Opt, w: &mut dyn Write) -> Result<u8> {
    let limit = o.num('S', 16 * 1024 * 1024)?.clamp(1024, 64 * 1024 * 1024);
    let delim = match o.val('t').map(str::as_bytes) {
        None => None,
        Some([c]) => Some(*c),
        _ => return Err(bad("expected single separator")),
    };
    let order = OrderingOptions::parse(&o.flags);
    let unique = o.has('u');
    let tie_break = !unique && !o.has('s');
    let sep = o.sep();
    let mut keys = vec![];
    for token in o.values.get(&'k').into_iter().flatten() {
        let (l, r) = token.split_once(',').unwrap_or((token, ""));
        let flags: String = token.chars().filter(char::is_ascii_alphabetic).collect();
        let first = number(l.trim_end_matches(char::is_alphabetic))?;
        let last = if r.is_empty() {
            usize::MAX
        } else {
            number(r.trim_end_matches(char::is_alphabetic))?
        };
        if first == 0 || last < first || flags.chars().any(|c| !"bdfghiMnrV".contains(c)) {
            return Err(bad("invalid sort key"));
        }
        keys.push(Key {
            first,
            last,
            order: if flags.is_empty() { order } else { OrderingOptions::parse(&flags) },
        })
    }
    let seed = o.has('R').then(std::collections::hash_map::RandomState::new);
    let compare = |a: &[u8], b: &[u8]| {
        use std::hash::BuildHasher;
        if let Some(seed) = &seed {
            return seed.hash_one(a).cmp(&seed.hash_one(b)).then_with(|| a.cmp(b));
        }
        let mut c = Cmp::Equal;
        if keys.is_empty() {
            c = order.compare(a, b)
        } else {
            for k in &keys {
                c = k.order.compare(key(a, k, delim), key(b, k, delim));
                if c != Cmp::Equal {
                    break;
                }
            }
        }
        if c == Cmp::Equal && tie_break {
            if order.reverse {
                b.cmp(a)
            } else {
                a.cmp(b)
            }
        } else {
            c
        }
    };
    let checking = o.has('c') || o.has('C');
    let mut prev: Option<Vec<u8>> = None;
    let mut rows: Vec<Vec<u8>> = vec![];
    let mut bytes = 0;
    let mut runs: Vec<(usize, File)> = vec![];
    for path in o.files() {
        let mut r = o.input(&path)?;
        while let Some(v) = line(&mut *r, sep)? {
            if checking {
                if let Some(ref p) = prev {
                    let c = compare(p, &v);
                    if c == Cmp::Greater || unique && c == Cmp::Equal {
                        if !o.has('C') {
                            eprintln!("kujo sort: disorder")
                        }
                        return Ok(1);
                    }
                }
                prev = Some(v);
                continue;
            }
            bytes += v.capacity() + 32;
            rows.push(v);
            if bytes >= limit {
                rows.sort_by(|a, b| compare(a, b));
                let mut writer = BufWriter::with_capacity(65536, temp(o)?);
                for row in rows.drain(..) {
                    emit(&mut writer, &row, sep)?
                }
                let mut file = writer.into_inner().map_err(|e| e.into_error())?;
                let mut level = 0;
                while runs.last().is_some_and(|(k, _)| *k == level) {
                    file = merge(o, runs.pop().unwrap().1, file, &compare)?;
                    level += 1
                }
                runs.push((level, file));
                bytes = 0
            }
        }
    }
    let mut output = |v: Vec<u8>| -> Result<()> {
        if !unique || prev.as_ref().is_none_or(|p| compare(p, &v) != Cmp::Equal) {
            emit(w, &v, sep)?;
            prev = Some(v)
        }
        Ok(())
    };
    rows.sort_by(|a, b| compare(a, b));
    if runs.is_empty() {
        for v in rows {
            output(v)?
        }
    } else {
        let mut file = if rows.is_empty() {
            runs.pop().unwrap().1
        } else {
            let mut writer = BufWriter::with_capacity(65536, temp(o)?);
            for v in rows {
                emit(&mut writer, &v, sep)?
            }
            writer.into_inner().map_err(|e| e.into_error())?
        };
        while let Some((_, older)) = runs.pop() {
            file = merge(o, older, file, &compare)?
        }
        file.rewind()?;
        if unique {
            let mut r = BufReader::new(file);
            while let Some(v) = line(&mut r, sep)? {
                output(v)?
            }
        } else {
            io::copy(&mut file, w)?;
        }
    }
    Ok(0)
}
pub(super) fn run(t: &str, o: &Opt, w: &mut dyn Write) -> Result<u8> {
    let dest = if t == "uniq" { o.args.get(1).map(String::as_str) } else { o.val('o') };
    let do_run = |w: &mut dyn Write| if t == "uniq" { uniq(o, w).map(|_| 0) } else { sort(o, w) };
    if let Some(path) = dest.filter(|p| *p != "-") {
        if o.flags.contains(['c', 'C']) && t == "sort" {
            return Err(bad("cannot combine check with output"));
        }
        let mut writer = BufWriter::with_capacity(65536, temp(o)?);
        let status = do_run(&mut writer)?;
        let mut f = writer.into_inner().map_err(|e| e.into_error())?;
        f.rewind()?;
        io::copy(&mut f, &mut File::create(path)?)?;
        Ok(status)
    } else {
        do_run(w)
    }
}
