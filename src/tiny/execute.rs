use super::*;
use std::process::{Child, Command, Stdio};
fn echo(o: &Opt, w: &mut dyn Write) -> Result<()> {
    let escapes = o.flags.chars().rev().find(|c| matches!(c, 'e' | 'E')) == Some('e');
    for (i, a) in o.args.iter().enumerate() {
        if i != 0 {
            write!(w, " ")?
        }
        let mut s = a.as_bytes();
        if !escapes {
            w.write_all(s)?;
            continue;
        }
        while !s.is_empty() {
            if s.starts_with(b"\\c") {
                return Ok(());
            }
            if s.starts_with(b"\\x") {
                let count = s[2..].iter().take(2).take_while(|c| c.is_ascii_hexdigit()).count();
                if count != 0 {
                    w.write_all(&[u8::from_str_radix(
                        std::str::from_utf8(&s[2..2 + count]).unwrap(),
                        16,
                    )
                    .unwrap()])?;
                    s = &s[2 + count..];
                    continue;
                }
            }
            if s.len() > 1 && s[0] == 92 && !b"abefnrtvE\\0".contains(&s[1]) {
                w.write_all(&[92])?;
                s = &s[1..];
                continue;
            }
            if s.starts_with(b"\\0") && s.get(2).is_some_and(|c| matches!(c, b'0'..=b'7')) {
                s = &s[1..];
                let count =
                    s[1..].iter().take(3).take_while(|&&b| matches!(b, b'0'..=b'7')).count();
                let v =
                    u16::from_str_radix(std::str::from_utf8(&s[1..=count]).unwrap(), 8).unwrap();
                w.write_all(&[v as u8])?;
                s = &s[1 + count..];
                continue;
            }
            let (c, n) = fields::escape(s);
            w.write_all(&[c])?;
            s = &s[n..]
        }
    }
    if !o.has('n') {
        writeln!(w)?
    }
    Ok(())
}
fn tokenize(o: &Opt) -> Result<Vec<(usize, String)>> {
    let mut b = vec![];
    io::stdin().lock().take(MAX as u64 + 1).read_to_end(&mut b)?;
    if b.len() > MAX {
        return Err(bad("xargs input exceeds 8 MiB"));
    }
    let delim = if o.has('0') {
        Some(0)
    } else if let Some(d) = o.val('d') {
        if d.is_empty() {
            return Err(bad("empty delimiter"));
        }
        let (c, n) = fields::escape(d.as_bytes());
        if n != d.len() {
            return Err(bad("expected one byte"));
        }
        Some(c)
    } else {
        None
    };
    let mut args = vec![];
    let mut push = |line, word| {
        if args.len() >= 262144 {
            return Err(bad("too many arguments"));
        }
        args.push((line, String::from_utf8(word).map_err(|_| bad("non-UTF8 argument"))?));
        Ok(())
    };
    let mut word = vec![];
    let mut quote = None;
    let mut escaped = false;
    let mut active = false;
    let mut line = 1;
    for c in b {
        let end = if let Some(d) = delim {
            d == c
        } else if escaped {
            escaped = false;
            false
        } else if let Some(q) = quote {
            if c == q {
                quote = None;
                continue;
            }
            false
        } else if c == 92 {
            escaped = true;
            continue;
        } else if c == 39 || c == 34 {
            quote = Some(c);
            active = true;
            continue;
        } else if o.has('I') {
            c == 10
        } else {
            c.is_ascii_whitespace()
        };
        if end {
            if active || delim.is_some() {
                push(line, std::mem::take(&mut word))?;
                active = false
            }
            if c == 10 || delim.is_some() {
                line += 1
            }
        } else {
            active = true;
            word.push(c)
        }
    }
    if escaped || quote.is_some() {
        return Err(bad("unterminated quote or escape"));
    }
    if active {
        push(line, word)?;
    }
    Ok(args)
}
#[derive(Default)]
struct Jobs(VecDeque<Child>);
impl Drop for Jobs {
    fn drop(&mut self) {
        for c in &mut self.0 {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}
impl Jobs {
    fn reap(&mut self) -> Result<u8> {
        let status = self.0.front_mut().unwrap().wait()?;
        self.0.pop_front();
        Ok(match status.code() {
            Some(0) => 0,
            Some(255) => 124,
            Some(_) => 123,
            None => 125,
        })
    }
}
fn xargs(o: &Opt, w: &mut dyn Write) -> Result<u8> {
    if o.restricted && !o.allow {
        return Err(bad("process-exec required"));
    }
    let max = o.num('n', usize::MAX)?;
    let lines = o.num('L', usize::MAX)?;
    let parallel = match o.num('P', 1)? {
        0 => 128,
        n => n,
    };
    let limit = o.num('s', 131072)?;
    let fixed = o.args.iter().map(|s| s.len() + 1).sum::<usize>();
    if parallel > 128
        || max == 0
        || lines == 0
        || limit == 0
        || (!o.has('I') && limit < fixed)
        || limit > MAX
        || o.val('I') == Some("")
    {
        return Err(bad("invalid argument limits"));
    }
    let args = tokenize(o)?;
    if args.is_empty() && (o.has('r') || o.has('I')) {
        return Ok(0);
    }
    let mut jobs = Jobs::default();
    let mut status = 0;
    let mut i = 0;
    loop {
        let mut cmd = o.args.clone();
        if let Some(token) = o.val('I') {
            let value = &args[i].1;
            if cmd.is_empty() {
                cmd.push(value.clone())
            } else {
                let mut budget =
                    limit.checked_sub(cmd[0].len() + 1).ok_or_else(|| bad("argv too long"))?;
                for s in cmd.iter_mut().skip(1) {
                    // Charge unchanged bytes and substitutions before allocating the result.
                    let count = s.matches(token).count();
                    let fixed_bytes = s.len() - count * token.len() + 1;
                    budget = budget
                        .checked_sub(fixed_bytes)
                        .and_then(|left| left.checked_sub(count.saturating_mul(value.len())))
                        .ok_or_else(|| bad("replacement too large"))?;
                    *s = s.replace(token, value);
                }
            }
            i += 1
        } else {
            let start = i;
            let mut size = fixed;
            while i < args.len() && i - start < max && args[i].0 - args[start].0 < lines {
                size += args[i].1.len() + 1;
                if size > limit {
                    if i == start || o.has('x') {
                        return Err(bad("argument too long"));
                    }
                    break;
                }
                cmd.push(args[i].1.clone());
                i += 1
            }
        }
        if cmd.iter().map(|v| v.len() + 1).sum::<usize>() > limit {
            return Err(bad("argv too long"));
        }
        if o.has('t') {
            eprintln!("{}", cmd.join(" "))
        }
        if o.args.is_empty() {
            writeln!(w, "{}", cmd.join(" "))?
        } else {
            if jobs.0.len() >= parallel {
                status = status.max(jobs.reap()?);
                if status >= 124 {
                    return Ok(status);
                }
            }
            match Command::new(&cmd[0]).args(&cmd[1..]).stdin(Stdio::null()).spawn() {
                Ok(c) => jobs.0.push_back(c),
                Err(e) => {
                    eprintln!("kujo xargs: {e}");
                    return Ok(if e.kind() == io::ErrorKind::NotFound { 127 } else { 126 });
                }
            }
        }
        if i == args.len() {
            break;
        }
    }
    while !jobs.0.is_empty() {
        status = status.max(jobs.reap()?)
    }
    Ok(status)
}
pub(super) fn run(t: &str, o: &Opt, w: &mut dyn Write) -> Result<u8> {
    match t {
        "echo" => echo(o, w)?,
        "yes" => {
            let mut line = if o.args.is_empty() { String::from("y") } else { o.args.join(" ") };
            line.push('\n');
            let block = line.repeat((16384 / line.len()).max(1));
            loop {
                w.write_all(block.as_bytes())?
            }
        }
        _ => return xargs(o, w),
    }
    Ok(0)
}
