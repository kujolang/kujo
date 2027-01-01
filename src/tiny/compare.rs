//! Bounded line LCS. Hunk coordinates are zero-based, half-open ranges.
use super::*;
use std::ops::Range;
type Lines = Vec<Vec<u8>>;
type Hunk = (Range<usize>, Range<usize>);
fn read(o: &Opt, p: &str) -> Result<Lines> {
    let mut r = match o.input(p) {
        Ok(r) => r,
        Err(e) if e.kind() == io::ErrorKind::NotFound && o.has('N') => return Ok(vec![]),
        Err(e) => return Err(e),
    };
    let mut lines = vec![];
    let mut size = 0;
    while let Some(s) = record(&mut *r, 10)? {
        size += s.len() + 32;
        if size > 16 * 1024 * 1024 {
            return Err(bad("diff input exceeds 16 MiB"));
        }
        lines.push(s)
    }
    Ok(lines)
}
fn normalized(o: &Opt, lines: &Lines) -> Lines {
    lines
        .iter()
        .map(|s| {
            let mut v = Vec::new();
            let mut space = false;
            for &c in s {
                if c != 10 && c.is_ascii_whitespace() {
                    if o.has('w') {
                        continue;
                    }
                    if o.has('b') {
                        space = true;
                        continue;
                    }
                }
                if space && c != 10 {
                    v.push(32)
                }
                space = false;
                v.push(if o.has('i') { c.to_ascii_lowercase() } else { c });
            }
            v
        })
        .collect()
}
fn edits(a: &Lines, b: &Lines) -> Result<Vec<Hunk>> {
    let mut i = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let mut j = i;
    let suffix = a[i..].iter().rev().zip(b[i..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (n, m) = (a.len() - suffix, b.len() - suffix);
    let start = i;
    let cols = m - start + 1;
    let cells = (n - start + 1) * cols;
    if cells > 16 * 1024 * 1024 {
        return Err(bad("diff exceeds 16 million comparison cells"));
    }
    let at = |x: usize, y: usize| (x - start) * cols + y - start;
    let mut dp = vec![0u32; cells];
    for x in (start..n).rev() {
        for y in (start..m).rev() {
            dp[at(x, y)] = if a[x] == b[y] {
                1 + dp[at(x + 1, y + 1)]
            } else {
                dp[at(x + 1, y)].max(dp[at(x, y + 1)])
            }
        }
    }
    let mut changes = vec![];
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            i += 1;
            j += 1;
            continue;
        }
        let (x, y) = (i, j);
        while (i < n || j < m) && !(i < n && j < m && a[i] == b[j]) {
            if j == m || i < n && dp[at(i + 1, j)] >= dp[at(i, j + 1)] {
                i += 1
            } else {
                j += 1
            }
        }
        changes.push((x..i, y..j))
    }
    Ok(changes)
}
fn span(r: &Range<usize>, unified: bool) -> String {
    let first = r.start + usize::from(!r.is_empty());
    if unified && r.len() != 1 {
        format!("{first},{}", r.len())
    } else if r.len() <= 1 {
        first.to_string()
    } else {
        format!("{first},{}", r.end)
    }
}
fn rows(w: &mut dyn Write, prefix: &str, v: &[Vec<u8>]) -> Result<()> {
    for s in v {
        write!(w, "{prefix}")?;
        w.write_all(s)?;
        if s.last() != Some(&10) {
            writeln!(w, "\n\\ No newline at end of file")?
        }
    }
    Ok(())
}
fn context(
    w: &mut dyn Write,
    a: &Lines,
    b: &Lines,
    h: &[Hunk],
    n: usize,
    unified: bool,
) -> Result<()> {
    let mut i = 0;
    while i < h.len() {
        let mut j = i + 1;
        while j < h.len() && h[j].0.start - h[j - 1].0.end <= n.saturating_mul(2) {
            j += 1
        }
        let x = h[i].0.start.saturating_sub(n)..a.len().min(h[j - 1].0.end.saturating_add(n));
        let y = h[i].1.start.saturating_sub(n)..b.len().min(h[j - 1].1.end.saturating_add(n));
        if unified {
            writeln!(w, "@@ -{} +{} @@", span(&x, true), span(&y, true))?;
            let mut pos = x.start;
            for (l, r) in &h[i..j] {
                rows(w, " ", &a[pos..l.start])?;
                rows(w, "-", &a[l.clone()])?;
                rows(w, "+", &b[r.clone()])?;
                pos = l.end
            }
            rows(w, " ", &a[pos..x.end])?
        } else {
            writeln!(w, "***************")?;
            for (old, v, range, mark, end) in
                [(true, a, x, "***", "****"), (false, b, y, "---", "----")]
            {
                writeln!(w, "{mark} {} {end}", span(&range, false))?;
                if !h[i..j].iter().any(|(l, r)| if old { !l.is_empty() } else { !r.is_empty() }) {
                    continue;
                }
                let mut pos = range.start;
                for (l, r) in &h[i..j] {
                    let line = if old { l } else { r };
                    rows(w, "  ", &v[pos..line.start])?;
                    rows(
                        w,
                        if !l.is_empty() && !r.is_empty() {
                            "! "
                        } else if old {
                            "- "
                        } else {
                            "+ "
                        },
                        &v[line.clone()],
                    )?;
                    pos = line.end
                }
                rows(w, "  ", &v[pos..range.end])?
            }
        }
        i = j
    }
    Ok(())
}
pub(super) fn run(o: &Opt, w: &mut dyn Write) -> Result<u8> {
    if o.args.len() != 2 {
        return Err(bad("expected two inputs"));
    }
    let labels = o.values.get(&'L');
    let name = |i: usize| labels.and_then(|v| v.get(i)).unwrap_or(&o.args[i]);
    let (l, r) = (name(0), name(1));
    let (a, b) = (read(o, &o.args[0])?, read(o, &o.args[1])?);
    let binary = !o.has('a') && a.iter().chain(&b).any(|v| v.contains(&0));
    let mut h = if binary && a != b {
        vec![(0..a.len(), 0..b.len())]
    } else if binary || a == b {
        vec![]
    } else {
        let (x, y) = (normalized(o, &a), normalized(o, &b));
        if o.has('q') && !o.has('B') && !o.has('I') && x != y {
            vec![(0..a.len(), 0..b.len())]
        } else {
            edits(&x, &y)?
        }
    };
    if o.has('B') || o.has('I') {
        let re =
            o.val('I').map(regex::bytes::Regex::new).transpose().map_err(|e| bad(e.to_string()))?;
        h.retain(|(x, y)| {
            !a[x.clone()].iter().chain(&b[y.clone()]).all(|s| {
                o.has('B') && s.trim_ascii().is_empty()
                    || re.as_ref().is_some_and(|re| re.is_match(s))
            })
        })
    }
    if h.is_empty() {
        if o.has('s') {
            writeln!(w, "Files {l} and {r} are identical")?
        }
        if o.has('D') {
            for v in a {
                w.write_all(&v)?
            }
        }
        return Ok(0);
    }
    if o.has('q') || binary {
        writeln!(w, "{} {l} and {r} differ", if o.has('q') { "Files" } else { "Binary files" })?
    } else if o.flags.contains(['u', 'U', 'c', 'C']) {
        let u = o.has('u') || o.has('U');
        if u {
            writeln!(w, "--- {l}\n+++ {r}")?
        } else {
            writeln!(w, "*** {l}\n--- {r}")?
        }
        context(w, &a, &b, &h, o.num(if u { 'U' } else { 'C' }, 3)?, u)?
    } else if let Some(id) = o.val('D') {
        let mut p = 0;
        for (x, y) in h {
            rows(w, "", &a[p..x.start])?;
            if x.is_empty() {
                writeln!(w, "#ifdef {id}")?
            } else {
                writeln!(w, "#ifndef {id}")?;
                rows(w, "", &a[x.clone()])?;
                if !y.is_empty() {
                    writeln!(w, "#else /* {id} */")?
                }
            }
            rows(w, "", &b[y])?;
            writeln!(w, "#endif /* {id} */")?;
            p = x.end
        }
        rows(w, "", &a[p..])?
    } else {
        for (x, y) in h {
            let op = if x.is_empty() {
                "a"
            } else if y.is_empty() {
                "d"
            } else {
                "c"
            };
            writeln!(w, "{}{op}{}", span(&x, false), span(&y, false))?;
            rows(w, "< ", &a[x])?;
            if op == "c" {
                writeln!(w, "---")?
            }
            rows(w, "> ", &b[y])?
        }
    }
    Ok(1)
}
