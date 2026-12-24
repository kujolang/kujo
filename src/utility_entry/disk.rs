//! Linux descriptor-relative no-follow walk. Read metadata in parallel but
//! account for links and emit rows on one thread in byte-sorted postorder.
use super::{OsString, LIMIT};
use rustix::fs::{openat, statat, AtFlags, FileType, Mode, OFlags, RawDir, Stat, CWD};
use std::{
    collections::HashSet,
    ffi::OsStr,
    io::{self, Write},
    mem::MaybeUninit,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

#[derive(Default)]
struct Walk {
    all: bool,
    summary: bool,
    apparent: bool,
    links: bool,
    zero: bool,
    unit: u64,
    first_link: Option<(u64, u64)>,
    other_links: Option<HashSet<(u64, u64)>>,
    failed: bool,
}
struct Entry {
    name: Vec<u8>,
    meta: io::Result<Stat>,
}
type Listing = io::Result<(u64, Vec<Entry>)>;

// Leaves whose path cannot affect output or hard-link ownership commute with
// the ordered traversal. Fold them in the directory reader before sorting.
#[derive(Clone, Copy)]
struct Fold {
    apparent: bool,
    links: bool,
}

fn directory(m: &Stat) -> bool {
    FileType::from_raw_mode(m.st_mode) == FileType::Directory
}
fn list(path: &Path, fold: Option<Fold>) -> Listing {
    let fd = openat(
        CWD,
        path,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    let mut buf = [MaybeUninit::uninit(); 8192];
    let mut dir = RawDir::new(&fd, &mut buf);
    let mut entries = Vec::new();
    let mut subtotal = 0;
    let mut left = LIMIT;
    while let Some(row) = dir.next() {
        let row = row?;
        let name = row.file_name();
        if matches!(name.to_bytes(), b"." | b"..") {
            continue;
        }
        left = left
            .checked_sub(path.as_os_str().len() + name.to_bytes().len() + 65)
            .ok_or_else(|| io::Error::other("directory exceeds 8 MiB"))?;
        let meta = statat(&fd, name, AtFlags::SYMLINK_NOFOLLOW).map_err(io::Error::from);
        if let (Some(mode), Ok(m)) = (fold, &meta) {
            if !directory(m) && (mode.links || m.st_nlink <= 1) {
                subtotal += if mode.apparent { m.st_size as u64 } else { m.st_blocks as u64 * 512 };
                continue;
            }
        }
        entries.push(Entry { name: name.to_bytes().to_vec(), meta });
    }
    entries.sort_unstable_by(|a, b| a.name.cmp(&b.name));
    Ok((subtotal, entries))
}
impl Walk {
    fn fold(&self, depth: usize) -> Option<Fold> {
        (!self.all && depth <= 256).then_some(Fold { apparent: self.apparent, links: self.links })
    }
    fn error(&mut self, path: &Path, e: impl std::fmt::Display) {
        eprintln!("du: {}: {e}", path.display());
        self.failed = true;
    }
    fn size(&self, m: &Stat) -> u64 {
        if self.apparent {
            if directory(m) {
                0
            } else {
                m.st_size as u64
            }
        } else {
            m.st_blocks as u64 * 512
        }
    }
    fn emit(&self, out: &mut dyn Write, path: &Path, n: u64) -> io::Result<()> {
        out.write_all(itoa::Buffer::new().format(n.div_ceil(self.unit)).as_bytes())?;
        out.write_all(b"\t")?;
        out.write_all(path.as_os_str().as_bytes())?;
        out.write_all(if self.zero { b"\0" } else { b"\n" })
    }
    // Small walks often have no hard links or just one shared inode.
    // Initialize the randomized set only for a second distinct inode.
    fn duplicate(&mut self, m: &Stat) -> bool {
        if self.links || m.st_nlink <= 1 {
            return false;
        }
        let id = (m.st_dev, m.st_ino);
        match self.first_link {
            None => {
                self.first_link = Some(id);
                false
            }
            Some(first) if first == id => true,
            Some(_) => !self.other_links.get_or_insert_with(HashSet::new).insert(id),
        }
    }
    fn leaf(&mut self, m: &Stat) -> u64 {
        if self.duplicate(m) {
            return 0;
        }
        self.size(m)
    }
    fn children(
        &mut self,
        path: &mut PathBuf,
        depth: usize,
        rows: Listing,
        out: &mut dyn Write,
        parallel: bool,
    ) -> io::Result<u64> {
        let (mut sum, rows) = match rows {
            Ok(rows) => rows,
            Err(e) => {
                self.error(path, e);
                return Ok(0);
            }
        };
        let fold = self.fold(depth + 1);
        let fanout = parallel
            && depth <= 256
            && rows.iter().filter(|e| e.meta.as_ref().is_ok_and(directory)).take(4).count() >= 4;
        let consume = |this: &mut Self,
                       path: &mut PathBuf,
                       entry: &Entry,
                       listing: Option<Listing>,
                       out: &mut dyn Write|
         -> io::Result<u64> {
            let meta = match &entry.meta {
                Ok(m) => m,
                Err(e) => {
                    this.error(path, e);
                    return Ok(0);
                }
            };
            if depth > 256 {
                this.error(path, "directory depth exceeded");
                return Ok(0);
            }
            if directory(meta) {
                let listing = listing.unwrap_or_else(|| list(path, fold));
                let n = this.size(meta)
                    + this.children(path, depth + 1, listing, out, parallel && !fanout)?;
                if !this.summary {
                    this.emit(out, path, n)?
                }
                Ok(n)
            } else {
                if this.duplicate(meta) {
                    return Ok(0);
                }
                let n = this.size(meta);
                if this.all {
                    this.emit(out, path, n)?
                }
                Ok(n)
            }
        };
        if !fanout {
            for entry in &rows {
                if !self.all && depth <= 256 {
                    if let Ok(m) = &entry.meta {
                        if !directory(m) {
                            sum += self.leaf(m);
                            continue;
                        }
                    }
                }
                path.push(OsStr::from_bytes(&entry.name));
                sum += consume(self, path, entry, None, out)?;
                path.pop();
            }
            return Ok(sum);
        }
        std::thread::scope(|scope| -> io::Result<()> {
            // Stripe independent directory reads across bounded queues. The
            // caller reads lane zero and consumes every result in byte order,
            // so only the caller assigns link ownership or emits diagnostics.
            let width = if rows.len() >= 8 {
                std::thread::available_parallelism()
                    .map_or(2, usize::from)
                    .min((rows.len() / 2).min(8))
            } else {
                2
            };
            let mut lanes = Vec::with_capacity(width);
            lanes.push(None);
            for index in 1..width {
                let (tx, rx) = std::sync::mpsc::sync_channel(2);
                let mut child = path.clone();
                let items = &rows;
                let worker = std::thread::Builder::new().spawn_scoped(scope, move || {
                    for e in items
                        .iter()
                        .filter(|e| e.meta.as_ref().is_ok_and(directory))
                        .skip(index)
                        .step_by(width)
                    {
                        child.push(OsStr::from_bytes(&e.name));
                        let result = list(&child, fold);
                        child.pop();
                        if tx.send(result).is_err() {
                            break;
                        }
                    }
                });
                // Failed spawns leave the corresponding stripe on the caller.
                lanes.push(worker.ok().map(|_| rx));
            }
            let mut lane = 0;
            for entry in &rows {
                if !self.all && depth <= 256 {
                    if let Ok(m) = &entry.meta {
                        if !directory(m) {
                            sum += self.leaf(m);
                            continue;
                        }
                    }
                }
                path.push(OsStr::from_bytes(&entry.name));
                let mut listing = None;
                if entry.meta.as_ref().is_ok_and(directory) {
                    if let Some(rx) = &lanes[lane] {
                        listing = rx.recv().ok();
                    }
                    lane = (lane + 1) % width;
                }
                sum += consume(self, path, entry, listing, out)?;
                path.pop();
            }
            Ok(())
        })?;
        Ok(sum)
    }
    fn execute(mut self, path: &Path) -> io::Result<()> {
        let meta = statat(CWD, path, AtFlags::SYMLINK_NOFOLLOW)
            .map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
        let mut out = io::BufWriter::with_capacity(65536, io::stdout().lock());
        let mut n = self.size(&meta);
        if directory(&meta) {
            n += self.children(&mut path.to_owned(), 1, list(path, self.fold(1)), &mut out, true)?
        }
        self.emit(&mut out, path, n)?;
        out.flush()?;
        if self.failed {
            return Err(io::Error::other("incomplete traversal"));
        }
        Ok(())
    }
}
pub(super) fn run(args: &[OsString]) -> Option<io::Result<()>> {
    let mut walk = Walk { unit: 1024, ..Walk::default() };
    let mut root = None;
    for a in args {
        let s = a.as_bytes();
        if !s.starts_with(b"-") || s == b"-" {
            if root.replace(Path::new(a)).is_some() {
                return None;
            }
            continue;
        }
        for flag in &s[1..] {
            match flag {
                b'a' => walk.all = true,
                b's' => walk.summary = true,
                b'0' => walk.zero = true,
                b'l' => walk.links = true,
                b'P' => {}
                b'k' => walk.unit = 1024,
                b'm' => walk.unit = 1048576,
                b'b' => {
                    walk.unit = 1;
                    walk.apparent = true
                }
                _ => return None,
            }
        }
    }
    if walk.summary && walk.all {
        return None;
    }
    Some(walk.execute(root.unwrap_or(Path::new("."))))
}
