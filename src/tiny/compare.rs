//! Bounded line LCS. Hunk coordinates are zero-based, half-open ranges.
use super::*;
use std::{borrow::Cow, ops::Range};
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
fn normalized<'a>(o: &Opt, lines: &'a Lines) -> Cow<'a, Lines> {
    if !o.flags.contains(['w', 'b', 'i']) {
        return Cow::Borrowed(lines);
    }
    let (ignore, collapse, fold) = (o.has('w'), o.has('b'), o.has('i'));
    Cow::Owned(
        lines
            .iter()
            .map(|s| {
                let mut v = Vec::with_capacity(s.len());
                let mut space = false;
                for &c in s {
                    if c != 10 && c.is_ascii_whitespace() {
                        if ignore {
                            continue;
                        }
                        if collapse {
                            space = true;
                            continue;
                        }
                    }
                    if space && c != 10 {
                        v.push(32)
                    }
                    space = false;
                    v.push(if fold { c.to_ascii_lowercase() } else { c });
                }
                v
            })
            .collect(),
    )
}

// Assign the same ID only after exact byte equality. Index the shorter
// input so an asymmetric comparison cannot build a large hash table.
fn line_ids(a: &[Vec<u8>], b: &[Vec<u8>]) -> (Vec<usize>, Vec<usize>) {
    if a.len() > b.len() {
        let (right, left) = line_ids(b, a);
        return (left, right);
    }
    let mut index = HashMap::with_capacity(a.len());
    let left = a.iter().enumerate().map(|(i, s)| *index.entry(s.as_slice()).or_insert(i)).collect();
    let right = b.iter().map(|s| index.get(s.as_slice()).copied().unwrap_or(usize::MAX)).collect();
    (left, right)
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
    if start == n || start == m {
        return Ok(if n == m { vec![] } else { vec![(start..n, start..m)] });
    }

    // Scores only depend on the row below and the next column. Traceback
    // needs one bit per mismatch to preserve the deletion-first tie rule.
    let (left, right) = line_ids(&a[start..n], &b[start..m]);
    let mut scores = vec![0u32; cols];
    let mut deletions = vec![0u64; cells.div_ceil(64)];
    for (x, l) in left.iter().enumerate().rev() {
        let mut diagonal = 0;
        for (y, r) in right.iter().enumerate().rev() {
            let below = scores[y];
            let next = scores[y + 1];
            scores[y] = if l == r {
                diagonal + 1
            } else if below >= next {
                let bit = x * cols + y;
                deletions[bit / 64] |= 1 << (bit % 64);
                below
            } else {
                next
            };
            diagonal = below;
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
            let bit = (i - start) * cols + (j - start);
            if j == m || i < n && deletions[bit / 64] & (1 << (bit % 64)) != 0 {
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
    let mut h = if a == b {
        vec![]
    } else if binary {
        vec![(0..a.len(), 0..b.len())]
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
