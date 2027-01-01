use super::*;
use std::borrow::Cow;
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
fn tokenize<'a>(o: &Opt, mut input: &'a mut [u8]) -> Result<Vec<(usize, &'a str)>> {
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
    let mut push = |line, word: &'a [u8]| {
        if args.len() >= 262144 {
            return Err(bad("too many arguments"));
        }
        args.push((line, std::str::from_utf8(word).map_err(|_| bad("non-UTF8 argument"))?));
        Ok(())
    };
    if let Some(d) = delim {
        // Only a final terminator is optional. Consecutive delimiters
        // still denote empty arguments, including at the start.
        if !input.is_empty() {
            let data = input.strip_suffix(&[d]).unwrap_or(input);
            for (i, word) in data.split(|&c| c == d).enumerate() {
                push(i + 1, word)?;
            }
        }
        return Ok(args);
    }

    let replace = o.has('I');
    let mut line = 1;
    while !input.is_empty() {
        // Removing quotes and escapes can only shorten a word. Compact
        // it in place and lend the completed prefix to the argument list.
        let mut used = 0;
        let mut quote = None;
        let mut escaped = false;
        let mut active = false;
        let mut consumed = 0;
        let mut newline = false;
        while consumed < input.len() {
            let c = input[consumed];
            consumed += 1;
            if escaped {
                escaped = false;
            } else if let Some(q) = quote {
                if c == q {
                    quote = None;
                    continue;
                }
            } else if c == b'\\' {
                escaped = true;
                continue;
            } else if c == 39 || c == 34 {
                quote = Some(c);
                active = true;
                continue;
            } else if c == 10 || !replace && c.is_ascii_whitespace() {
                newline = c == 10;
                break;
            }
            active = true;
            input[used] = c;
            used += 1;
        }
        if escaped || quote.is_some() {
            return Err(bad("unterminated quote or escape"));
        }
        let (word, rest) = input.split_at_mut(consumed);
        if active {
            push(line, &word[..used])?;
        }
        line += usize::from(newline);
        input = rest;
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
    let mut input = Vec::new();
    io::stdin().lock().take(MAX as u64 + 1).read_to_end(&mut input)?;
    if input.len() > MAX {
        return Err(bad("xargs input exceeds 8 MiB"));
    }
    let args = tokenize(o, &mut input)?;
    if args.is_empty() && (o.has('r') || o.has('I')) {
        return Ok(0);
    }
    let mut jobs = Jobs::default();
    let mut status = 0;
    let mut i = 0;
    let mut cmd: Vec<Cow<'_, str>> = Vec::new();
    let replace = o.val('I');
    loop {
        cmd.clear();
        cmd.extend(o.args.iter().map(|v| Cow::Borrowed(v.as_str())));
        if let Some(token) = replace {
            let value = args[i].1;
            if cmd.is_empty() {
                cmd.push(Cow::Borrowed(value))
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
                    if count != 0 {
                        *s = Cow::Owned(s.replace(token, value));
                    }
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
                cmd.push(Cow::Borrowed(args[i].1));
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
            for (index, arg) in cmd.iter().enumerate() {
                if index > 0 {
                    w.write_all(b" ")?;
                }
                w.write_all(arg.as_bytes())?;
            }
            writeln!(w)?
        } else {
            if jobs.0.len() >= parallel {
                status = status.max(jobs.reap()?);
                if status >= 124 {
                    return Ok(status);
                }
            }
            match Command::new(cmd[0].as_ref())
                .args(cmd[1..].iter().map(|s| s.as_ref()))
                .stdin(Stdio::null())
                .spawn()
            {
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
