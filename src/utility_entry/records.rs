//! Bounded, speculative execution of field and JSON projection plans.
//! At most one ordinary file is read. Unsupported syntax, coercions or values
//! discard the private buffer and let the Kujo module handle the invocation.
use super::{io, output, OsString, LIMIT};
use serde_json::Value;
use std::{collections::HashMap, fs, io::Read, path::Path};

mod compact;

struct Cursor<'a>(&'a str);
impl<'a> Cursor<'a> {
    fn space(&mut self) {
        self.0 = self.0.trim_start_matches([' ', '\t'])
    }
    fn eat(&mut self, s: &str) -> bool {
        self.space();
        if let Some(rest) = self.0.strip_prefix(s) {
            self.0 = rest;
            true
        } else {
            false
        }
    }
    fn need(&mut self, s: &str) -> Option<()> {
        self.eat(s).then_some(())
    }
    fn ident(&mut self) -> Option<&'a str> {
        self.space();
        let n = self.0.bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_').count();
        let (word, rest) = self.0.split_at(n);
        if word.as_bytes().first()?.is_ascii_digit() {
            return None;
        }
        self.0 = rest;
        Some(word)
    }
    fn number(&mut self) -> Option<i64> {
        self.space();
        let n = self.0.bytes().take_while(u8::is_ascii_digit).count();
        let (digits, rest) = self.0.split_at(n);
        self.0 = rest;
        if n > 18 {
            return None;
        }
        digits.parse().ok()
    }
    fn field(&mut self) -> Option<usize> {
        self.need("$")?;
        self.number()?.try_into().ok()
    }
    fn end(&mut self) -> Option<()> {
        self.space();
        self.0.is_empty().then_some(())
    }
    fn path(&mut self) -> Option<Vec<&'a str>> {
        let mut path = Vec::new();
        while self.eat(".") {
            if path.len() >= 40 {
                return None;
            }
            path.push(self.ident()?);
        }
        (!path.is_empty()).then_some(path)
    }
}

enum Json<'a> {
    Get(Vec<&'a str>),
    Build(Vec<(&'a str, Vec<&'a str>)>),
}
impl<'a> Json<'a> {
    fn parse(source: &'a str) -> Option<Self> {
        if source.len() > 512 {
            return None;
        }
        let mut c = Cursor(source);
        let plan = if c.eat("{") {
            let mut fields = Vec::new();
            loop {
                let name = c.ident()?;
                let path = if c.eat(":") { c.path()? } else { vec![name] };
                fields.push((name, path));
                if !c.eat(",") {
                    break;
                }
            }
            c.need("}")?;
            fields.sort_unstable_by_key(|p| p.0);
            if fields.windows(2).any(|f| f[0].0 == f[1].0) {
                return None;
            }
            Self::Build(fields)
        } else {
            Self::Get(c.path()?)
        };
        c.end()?;
        Some(plan)
    }
    fn execute(&self, bytes: &[u8], out: &mut Vec<u8>) -> Option<()> {
        if compact::execute(self, bytes, out).is_some() {
            return Some(());
        }
        out.clear();
        for item in serde_json::Deserializer::from_slice(bytes).into_iter::<Value>() {
            let item = item.ok()?;
            self.emit(out, |path, out| project(&item, path, out))?;
        }
        Some(())
    }
    fn emit(
        &self,
        out: &mut Vec<u8>,
        write: impl Fn(&[&str], &mut Vec<u8>) -> Option<()>,
    ) -> Option<()> {
        match self {
            Self::Get(path) => write(path, out)?,
            Self::Build(fields) => {
                out.push(b'{');
                for (i, (name, path)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push(b',')
                    }
                    out.push(b'"');
                    out.extend_from_slice(name.as_bytes());
                    out.extend_from_slice(b"\":");
                    write(path, out)?;
                    if out.len() >= LIMIT {
                        return None;
                    }
                }
                out.push(b'}');
            }
        }
        out.push(b'\n');
        if out.len() > LIMIT {
            return None;
        }
        Some(())
    }
}
fn project(mut value: &Value, path: &[&str], out: &mut Vec<u8>) -> Option<()> {
    for key in path {
        value = match value {
            Value::Null => break,
            Value::Object(obj) => obj.get(*key).unwrap_or(&Value::Null),
            _ => return None,
        };
    }
    match value {
        // Let the VM perform nested normalization and large unsigned conversion.
        Value::Object(_) | Value::Array(_) => return None,
        Value::Number(n) if n.is_u64() && !n.is_i64() => return None,
        _ => serde_json::to_writer(out, value).ok()?,
    }
    Some(())
}

enum Key<'a> {
    Text(&'a str),
    Record(i64),
}
enum Fields<'a> {
    Print { test: Option<(usize, i64, &'a str, i64)>, output: usize },
    Sum { key: usize, value: usize, lookup: Key<'a> },
}
impl<'a> Fields<'a> {
    fn parse(source: &'a str) -> Option<Self> {
        if source.len() > 4096 {
            return None;
        }
        let mut c = Cursor(source);
        let test = if c.0.trim_start().starts_with('$') {
            let column = c.field()?;
            let divisor = if c.eat("%") {
                let n = c.number()?;
                if n == 0 {
                    return None;
                }
                n
            } else {
                0
            };
            let op = ["==", "!=", ">=", "<=", ">", "<"].into_iter().find(|s| c.eat(s))?;
            Some((column, divisor, op, c.number()?))
        } else {
            None
        };
        c.need("{")?;
        let name = c.ident()?;
        if name == "print" {
            c.space();
            let output = if c.0.starts_with('$') { c.field()? } else { 0 };
            c.eat(";");
            c.need("}")?;
            c.end()?;
            return Some(Self::Print { test, output });
        }
        if test.is_some()
            || matches!(
                name,
                "NR" | "NF"
                    | "FNR"
                    | "FILENAME"
                    | "FS"
                    | "RS"
                    | "OFS"
                    | "ORS"
                    | "if"
                    | "for"
                    | "while"
                    | "exit"
                    | "next"
                    | "return"
                    | "break"
                    | "continue"
                    | "printf"
            )
        {
            return None;
        }
        c.need("[")?;
        let key = c.field()?;
        c.need("]")?;
        c.need("+=")?;
        let value = c.field()?;
        c.eat(";");
        c.need("}")?;
        c.need("END")?;
        c.need("{")?;
        if c.ident()? != "print" || c.ident()? != name {
            return None;
        }
        c.need("[")?;
        let lookup = if c.eat("\"") {
            let (s, rest) = c.0.split_once('"')?;
            if s.contains(['\\', '\n']) {
                return None;
            }
            c.0 = rest;
            Key::Text(s)
        } else {
            if c.ident()? != "NR" {
                return None;
            }
            Key::Record(if c.eat("-") { c.number()? } else { 0 })
        };
        c.need("]")?;
        c.eat(";");
        c.need("}")?;
        c.end()?;
        Some(Self::Sum { key, value, lookup })
    }
    fn execute(&self, bytes: &[u8], sep: char, out: &mut Vec<u8>) -> Option<()> {
        let data = std::str::from_utf8(bytes).ok()?;
        let rows = data.split_terminator('\n');
        match self {
            Self::Print { test, output } => {
                for line in rows {
                    if let Some((column, modulus, op, target)) = *test {
                        let mut n = integer(field(line, sep, column))?;
                        if modulus != 0 {
                            n %= modulus
                        }
                        if !match op {
                            "==" => n == target,
                            "!=" => n != target,
                            ">" => n > target,
                            "<" => n < target,
                            ">=" => n >= target,
                            "<=" => n <= target,
                            _ => return None,
                        } {
                            continue;
                        }
                    }
                    out.extend_from_slice(field(line, sep, *output).as_bytes());
                    out.push(b'\n');
                    if out.len() > LIMIT {
                        return None;
                    }
                }
            }
            Self::Sum { key, value, lookup } => {
                // Only one group is observable. Bound every possible group
                // sum and the cost of treating all keys as distinct. If either
                // bound is inconclusive, retain the exact table checks below.
                let count = memchr::memchr_iter(b'\n', bytes).count()
                    + usize::from(!bytes.is_empty() && !bytes.ends_with(b"\n"));
                if count * 64 + data.len() <= LIMIT {
                    let mut buf = itoa::Buffer::new();
                    let wanted = match lookup {
                        Key::Text(s) => *s,
                        Key::Record(delta) => buf.format(count as i64 - delta),
                    };
                    let mut magnitude = 0i64;
                    let mut sum = None;
                    for line in rows.clone() {
                        let n = integer(field(line, sep, *value))?;
                        let Some(next) = magnitude.checked_add(n.checked_abs()?) else {
                            magnitude = -1;
                            break;
                        };
                        magnitude = next;
                        if field(line, sep, *key) == wanted {
                            *sum.get_or_insert(0i64) += n;
                        }
                    }
                    if magnitude >= 0 {
                        if let Some(total) = sum {
                            out.extend_from_slice(itoa::Buffer::new().format(total).as_bytes());
                        }
                        out.push(b'\n');
                        return Some(());
                    }
                }
                let mut totals: HashMap<&str, i64> = HashMap::new();
                let mut budget = LIMIT;
                let mut count = 0i64;
                for line in rows {
                    count += 1;
                    // Avoid repeated growth for high-cardinality groups. Wait
                    // for a sample so repeated keys still use a small table.
                    if count == 4097 && totals.len() >= 3072 {
                        let remaining = memchr::memchr_iter(b'\n', data.as_bytes())
                            .count()
                            .saturating_sub(4096);
                        totals.reserve(remaining.min(budget / 64));
                    }
                    let name = field(line, sep, *key);
                    let n = integer(field(line, sep, *value))?;
                    let total = totals.entry(name).or_insert_with(|| {
                        budget = budget.saturating_sub(name.len() + 64);
                        0
                    });
                    if budget == 0 {
                        return None;
                    }
                    *total = total.checked_add(n)?;
                }
                let mut buf = itoa::Buffer::new();
                let name = match lookup {
                    Key::Text(s) => *s,
                    Key::Record(delta) => buf.format(count - delta),
                };
                if let Some(n) = totals.get(name) {
                    out.extend_from_slice(itoa::Buffer::new().format(*n).as_bytes())
                }
                out.push(b'\n')
            }
        }
        Some(())
    }
}
fn integer(s: &str) -> Option<i64> {
    if s.len() > 18 {
        return None;
    }
    s.parse().ok()
}
fn field(line: &str, sep: char, n: usize) -> &str {
    if n == 0 {
        line
    } else if sep == ' ' {
        line.split_whitespace().nth(n - 1).unwrap_or("")
    } else {
        line.split(sep).nth(n - 1).unwrap_or("")
    }
}
fn read(path: &Path) -> Option<Vec<u8>> {
    if path.as_os_str().as_encoded_bytes().starts_with(b"-") {
        return None;
    }
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > LIMIT as u64 {
        return None;
    }
    let mut data = Vec::with_capacity(meta.len() as usize + 1);
    fs::File::open(path).ok()?.take(LIMIT as u64 + 1).read_to_end(&mut data).ok()?;
    (data.len() <= LIMIT).then_some(data)
}
pub(super) fn run(tool: &str, args: &[OsString]) -> Option<io::Result<()>> {
    let (file, opts) = args.split_last()?;
    let mut out = Vec::new();
    if tool == "jq" {
        let [flag, source] = opts else { return None };
        if flag != "-c" {
            return None;
        }
        Json::parse(source.to_str()?)?.execute(&read(Path::new(file))?, &mut out)?;
    } else {
        if file.as_encoded_bytes().contains(&b'=') {
            return None;
        }
        let (source, flags) = opts.split_last()?;
        let sep = match flags {
            [] => " ",
            [flag] => flag.to_str()?.strip_prefix("-F")?,
            [flag, arg] if flag == "-F" => arg.to_str()?,
            _ => return None,
        };
        if sep.len() != 1 {
            return None;
        }
        Fields::parse(source.to_str()?)?.execute(
            &read(Path::new(file))?,
            sep.chars().next()?,
            &mut out,
        )?;
    }
    Some(output(&out))
}
