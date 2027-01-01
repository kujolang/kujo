use super::*;
use std::io::{Seek, SeekFrom};
fn take_lines(r: &mut dyn BufRead, w: &mut dyn Write, mut n: usize, d: u8) -> Result<()> {
    while n > 0 {
        let b = r.fill_buf()?;
        if b.is_empty() {
            break;
        }
        let mut end = b.len();
        for (i, &c) in b.iter().enumerate() {
            if c == d {
                n -= 1;
                if n == 0 {
                    end = i + 1;
                    break;
                }
            }
        }
        w.write_all(&b[..end])?;
        r.consume(end)
    }
    Ok(())
}
// Keep record lengths separately so a window of short lines does not
// allocate a new vector for every input record.
fn line_window(r: &mut dyn BufRead, w: &mut dyn Write, tail: bool, n: usize, d: u8) -> Result<()> {
    let mut row = Vec::new();
    let mut lengths = VecDeque::new();
    let mut data: VecDeque<u8> = VecDeque::new();
    while read_record(r, d, &mut row)? {
        if lengths.len() == n {
            let len: usize = lengths.pop_front().unwrap();
            if !tail {
                let (a, b) = data.as_slices();
                w.write_all(&a[..a.len().min(len)])?;
                if len > a.len() {
                    w.write_all(&b[..len - a.len()])?;
                }
            }
            data.drain(..len);
        }
        // Preserve the original per-record charge and window limit.
        if data.len() + row.len() + (lengths.len() + 1) * 32 > 64 * 1024 * 1024 {
            return Err(bad("retained window exceeds 64 MiB"));
        }
        lengths.push_back(row.len());
        data.extend(row.iter().copied());
    }
    if tail {
        let (a, b) = data.as_slices();
        w.write_all(a)?;
        w.write_all(b)?;
    }
    Ok(())
}

fn select(
    r: &mut dyn BufRead,
    w: &mut dyn Write,
    tail: bool,
    bytes: bool,
    s: &str,
    d: u8,
) -> Result<()> {
    let n = number(s.strip_prefix('-').unwrap_or(s))?;
    let from = tail && s.starts_with('+');
    if from || !tail && !s.starts_with('-') {
        let prefix = if from { n.saturating_sub(1) } else { n };
        let mut discard = io::sink();
        let dest: &mut dyn Write = if from { &mut discard } else { w };
        if bytes {
            io::copy(&mut r.take(prefix as u64), dest)?;
        } else {
            take_lines(r, dest, prefix, d)?
        }
        if from {
            io::copy(r, w)?;
        }
        return Ok(());
    }
    if n == 0 {
        if !tail {
            io::copy(r, w)?;
        }
        return Ok(());
    }
    if !bytes {
        return line_window(r, w, tail, n, d);
    }
    let mut ring = VecDeque::new();
    let mut size = 0;
    loop {
        let b = r.fill_buf()?;
        if b.is_empty() {
            break;
        }
        let len = b.len();
        size += len;
        ring.push_back(b.to_vec());
        r.consume(len);
        while size > n {
            let mut oldest = ring.pop_front().unwrap();
            let cut = oldest.len().min(size - n);
            if !tail {
                w.write_all(&oldest[..cut])?
            }
            size -= cut;
            if cut < oldest.len() {
                oldest.drain(..cut);
                ring.push_front(oldest)
            }
        }
        if size + ring.len() * 32 > 64 * 1024 * 1024 {
            return Err(bad("retained window exceeds 64 MiB"));
        }
    }
    if tail {
        for b in ring {
            w.write_all(&b)?
        }
    }
    Ok(())
}
fn initial_window(
    file: File,
    w: &mut dyn Write,
    bytes: bool,
    count: &str,
    sep: u8,
) -> Result<File> {
    let mut r = BufReader::new(file);
    if !count.starts_with('+') && number(count.strip_prefix('-').unwrap_or(count))? == 0 {
        r.seek(SeekFrom::End(0))?;
    } else {
        select(&mut r, w, true, bytes, count, sep)?;
    }
    Ok(r.into_inner())
}
pub(super) fn run(t: &str, o: &Opt, w: &mut dyn Write) -> Result<u8> {
    let files = o.files();
    let headers = o.has('v') || files.len() > 1 && !o.has('q');
    let bytes = o.flags.chars().rev().find(|c| matches!(c, 'c' | 'n')) == Some('c');
    let count = o.val(if bytes { 'c' } else { 'n' }).unwrap_or("10");
    let follow = o.has('f') || o.has('F');
    let mut watchers = vec![];
    let pid = o
        .val('p')
        .map(|s| s.parse::<i32>().ok().filter(|n| *n > 0).ok_or_else(|| bad("invalid pid")))
        .transpose()?;
    #[cfg(not(unix))]
    if pid.is_some() {
        return Err(bad("--pid requires Unix"));
    }
    for (i, p) in files.iter().enumerate() {
        if headers {
            writeln!(
                w,
                "{}==> {} <==",
                if i > 0 { "\n" } else { "" },
                if p == "-" { "standard input" } else { p }
            )?
        }
        if follow && p != "-" {
            if o.restricted && !o.allow_read {
                return Err(bad("filesystem-read required"));
            }
            let file = initial_window(File::open(p)?, w, bytes, count, o.sep())?;
            watchers.push((p, file));
        } else {
            select(&mut *o.input(p)?, w, t == "tail", bytes, count, o.sep())?
        }
    }
    let mut last = watchers.len().saturating_sub(1);
    while !watchers.is_empty() {
        w.flush()?;
        std::thread::sleep(std::time::Duration::from_millis(100));
        for (idx, (p, f)) in watchers.iter_mut().enumerate() {
            let mut pos = f.stream_position()?;
            if o.has('F') {
                let Ok(next) = File::open(p.as_str()) else { continue };
                if same_file::Handle::from_file(f.try_clone()?)?
                    != same_file::Handle::from_file(next.try_clone()?)?
                {
                    *f = next;
                    pos = 0
                }
            }
            let len = f.metadata()?.len();
            if len < pos {
                f.seek(SeekFrom::Start(0))?;
                pos = 0
            }
            if len > pos {
                if headers && last != idx {
                    writeln!(w, "\n==> {p} <==")?
                }
                last = idx;
                io::copy(&mut f.take(len - pos), w)?;
            }
        }
        #[cfg(unix)]
        if let Some(id) = pid {
            if nix::sys::signal::kill(nix::unistd::Pid::from_raw(id), None)
                == Err(nix::errno::Errno::ESRCH)
            {
                break;
            }
        }
    }
    Ok(0)
}

#[test]
fn follow_zero_starts_at_end() -> Result<()> {
    for bytes in [true, false] {
        let mut f = tempfile::tempfile()?;
        f.write_all(b"history\n")?;
        f.rewind()?;
        let mut output = Vec::new();
        let mut watched = initial_window(f, &mut output, bytes, "0", 10)?;
        assert_eq!(watched.stream_position()?, 8);
        assert!(output.is_empty());
    }
    Ok(())
}
