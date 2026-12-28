//! Linux text-fixture experiment. Independent and joint queries over worker-local batches.
//! This is a benchmark, not a CLI implementation. Reject unsupported inputs.
#![forbid(unsafe_code)]

#[cfg(target_os = "linux")]
mod linux {
    use ignore::{DirEntry, ParallelVisitor, ParallelVisitorBuilder, WalkBuilder, WalkState};
    use kujo::search::{scan, Matcher, PatternOptions, ScanOptions};
    use memchr::memmem::Finder;
    use regex_syntax::hir::HirKind;
    use rustix::fs::{fstat, openat, FileType, Mode, OFlags};
    use std::{
        ffi::CStr,
        io::{self, Write},
        ops::ControlFlow,
        os::fd::BorrowedFd,
        path::Path,
        sync::Mutex,
    };

    const BLOCK: usize = 64 * 1024;
    const MAX_FILE: usize = 16 * 1024 * 1024;
    struct Query {
        matcher: Matcher,
        required: Option<Finder<'static>>,
    }
    impl Query {
        fn new(pattern: &str) -> Self {
            let matcher =
                Matcher::compile(&[pattern.to_owned()], &PatternOptions::default()).unwrap();
            let hir = regex_syntax::parse(pattern).unwrap();
            // A suffix is only a gate. The full matcher determines the selected lines.
            let required = match hir.kind() {
                HirKind::Concat(parts) => parts.last().unwrap().kind(),
                other => other,
            };
            let required = match required {
                HirKind::Literal(bytes) if !bytes.0.is_empty() => {
                    Some(Finder::new(&bytes.0).into_owned())
                }
                _ => None,
            };
            Self { matcher, required }
        }
    }

    #[derive(Default)]
    struct Pack {
        data: Vec<u8>,
        used: usize,
        paths: Vec<u8>,
        ends: Vec<(usize, usize)>,
    }
    fn checked_open(dir: BorrowedFd<'_>, name: &CStr) -> io::Result<std::os::fd::OwnedFd> {
        let fd = openat(
            dir,
            name,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY,
            Mode::empty(),
        )?;
        if FileType::from_raw_mode(fstat(&fd)?.st_mode) != FileType::RegularFile {
            return Err(io::Error::other("expected regular file"));
        }
        Ok(fd)
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Stage {
        Search,
        Open,
        Read,
    }

    fn drain(fd: BorrowedFd<'_>, buf: &mut [u8]) -> io::Result<usize> {
        let mut total = 0;
        loop {
            match rustix::io::read(fd, &mut *buf) {
                Ok(0) => return Ok(total),
                Ok(n) => total += n,
                Err(rustix::io::Errno::INTR) => continue,
                Err(e) => return Err(e.into()),
            }
            if total > MAX_FILE {
                return Err(io::Error::other("fixture file exceeds 16 MiB"));
            }
        }
    }
    impl Pack {
        fn append(&mut self, dir: BorrowedFd<'_>, prefix: &[u8], name: &CStr) -> io::Result<()> {
            let fd = checked_open(dir, name)?;
            let start = self.used;
            loop {
                if self.data.len() < self.used + BLOCK {
                    self.data.resize((self.used + BLOCK).next_multiple_of(BLOCK), 0);
                }
                let n = match rustix::io::read(&fd, &mut self.data[self.used..self.used + BLOCK]) {
                    Err(rustix::io::Errno::INTR) => continue,
                    result => result?,
                };
                if n == 0 {
                    break;
                }
                self.used += n;
                if self.used - start > MAX_FILE {
                    return Err(io::Error::other("fixture file exceeds 16 MiB"));
                }
            }
            let bytes = &self.data[start..self.used];
            if encoding_rs::Encoding::for_bom(bytes).is_some() || memchr::memchr(0, bytes).is_some()
            {
                return Err(io::Error::other("expected BOM-free text without NUL"));
            }
            self.paths.extend_from_slice(prefix);
            self.paths.extend_from_slice(name.to_bytes());
            self.ends.push((self.used, self.paths.len()));
            Ok(())
        }

        fn selected(&self, required: Option<&Finder<'_>>, mut visit: impl FnMut(&[u8], &[u8])) {
            let mut index = 0;
            while index < self.ends.len() {
                if let Some(finder) = required {
                    let from = if index == 0 { 0 } else { self.ends[index - 1].0 };
                    let Some(offset) = finder.find(&self.data[from..self.used]) else { break };
                    let pos = from + offset;
                    index += self.ends[index..].partition_point(|&(end, _)| end <= pos);
                    // A synthetic match can straddle two files. Restart at the next
                    // file's first byte so an overlapping real match isn't lost.
                    if pos + finder.needle().len() > self.ends[index].0 {
                        index += 1;
                        continue;
                    }
                }
                let (base, name) = if index == 0 { (0, 0) } else { self.ends[index - 1] };
                let (end, path_end) = self.ends[index];
                visit(&self.paths[name..path_end], &self.data[base..end]);
                index += 1;
            }
        }
    }

    struct Plan {
        stage: Stage,
        queries: Vec<Query>,
        limit: usize,
        totals: Mutex<(usize, usize, usize)>,
    }
    struct Worker<'a> {
        plan: &'a Plan,
        pack: Pack,
        output: Vec<u8>,
        totals: (usize, usize, usize),
    }

    impl Worker<'_> {
        fn flush(&mut self) {
            if self.pack.ends.is_empty() {
                return;
            }
            self.totals.0 += self.pack.ends.len();
            self.totals.1 += self.pack.used;
            self.totals.2 += 1;
            let out = &mut self.output;
            let options = ScanOptions { skip_unmatched_records: true, ..Default::default() };
            for (q, query) in self.plan.queries.iter().enumerate() {
                self.pack.selected(query.required.as_ref(), |path, bytes| {
                    scan(bytes, &query.matcher, &options, |r| {
                        if r.selected {
                            if self.plan.queries.len() > 1 {
                                write!(out, "{q}\t")?;
                            }
                            out.extend_from_slice(path);
                            write!(out, ":{}:", r.line)?;
                            out.extend_from_slice(r.bytes);
                            if !r.bytes.ends_with(b"\n") {
                                out.push(b'\n');
                            }
                            if out.len() >= BLOCK {
                                io::stdout().lock().write_all(out)?;
                                out.clear();
                            }
                        }
                        Ok(ControlFlow::Continue(()))
                    })
                    .unwrap();
                });
            }
            self.pack.paths.clear();
            self.pack.ends.clear();
            self.pack.used = 0;
        }
    }
    impl Drop for Worker<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                return;
            }
            self.flush();
            io::stdout().lock().write_all(&self.output).unwrap();
            let mut totals = self.plan.totals.lock().unwrap();
            totals.0 += self.totals.0;
            totals.1 += self.totals.1;
            totals.2 += self.totals.2;
        }
    }

    impl ParallelVisitor for Worker<'_> {
        fn visit(&mut self, entry: Result<DirEntry, ignore::Error>) -> WalkState {
            let e = entry.unwrap();
            assert!(e.error().is_none());
            assert!(e.file_type().is_some_and(|t| !t.is_file()), "unhandled file {:?}", e.path());
            WalkState::Continue
        }
        fn visit_linux_leaf_parts(
            &mut self,
            prefix: &[u8],
            name: &CStr,
            kind: FileType,
            _depth: usize,
            dir: BorrowedFd<'_>,
        ) -> Option<WalkState> {
            assert_eq!(kind, FileType::RegularFile);
            if self.plan.stage != Stage::Search {
                use std::os::fd::AsFd;
                let fd = checked_open(dir, name).unwrap();
                if self.plan.stage == Stage::Read {
                    self.pack.data.resize(BLOCK, 0);
                    self.totals.1 += drain(fd.as_fd(), &mut self.pack.data).unwrap();
                }
                self.totals.0 += 1;
                return Some(WalkState::Continue);
            }
            self.pack.append(dir, prefix, name).unwrap();
            if self.pack.used >= self.plan.limit || self.pack.ends.len() >= 64 {
                self.flush();
            }
            Some(WalkState::Continue)
        }
    }
    impl<'a> ParallelVisitorBuilder<'a> for &'a Plan {
        fn build(&mut self) -> Box<dyn ParallelVisitor + 'a> {
            Box::new(Worker {
                plan: self,
                pack: Pack::default(),
                output: vec![],
                totals: (0, 0, 0),
            })
        }
    }

    fn check_inputs() {
        use std::{
            fs,
            os::{fd::AsFd, unix::fs::symlink},
        };
        let root = tempfile::tempdir().unwrap();
        let dir = fs::File::open(root.path()).unwrap();
        let text = vec![b'x'; BLOCK + 5];
        fs::write(root.path().join("text"), &text).unwrap();
        fs::write(root.path().join("nul"), b"x\0y").unwrap();
        fs::write(root.path().join("bom"), b"\xef\xbb\xbfx").unwrap();
        symlink("text", root.path().join("link")).unwrap();
        rustix::fs::mkfifoat(&dir, "fifo", Mode::RUSR).unwrap();
        for name in [c"link", c"fifo", c".", c"missing", c"bom", c"nul"] {
            assert!(Pack::default().append(dir.as_fd(), b"", name).is_err());
        }
        let fd = checked_open(dir.as_fd(), c"text").unwrap();
        assert_eq!(drain(fd.as_fd(), &mut [0; 1024]).unwrap(), text.len());
        assert_eq!(drain(fd.as_fd(), &mut [0; 1024]).unwrap(), 0);
        let mut pack = Pack::default();
        pack.append(dir.as_fd(), b"/", c"text").unwrap();
        assert_eq!(&pack.data[..pack.used], text);
        assert_eq!(pack.paths, b"/text");
    }

    fn check() {
        let files: [&[u8]; 6] = [b"ab", b"", b"aba", b"c", b"abcabc", b""];
        let mut pack = Pack::default();
        for (i, f) in files.iter().enumerate() {
            pack.data.extend_from_slice(f);
            pack.paths.push(i as u8);
            pack.ends.push((pack.data.len(), pack.paths.len()));
        }
        pack.used = pack.data.len();
        for needle in ["aba", "abc", "a", "ca", "a[bc]", "abc|c", "^$", "[a-z]+abc"] {
            let q = Query::new(needle);
            let mut hits = vec![];
            pack.selected(q.required.as_ref(), |path, bytes| {
                assert_eq!(bytes, files[path[0] as usize]);
                hits.push(path[0] as usize);
            });
            let expected: Vec<_> = files
                .iter()
                .enumerate()
                .filter(|(_, bytes)| q.required.as_ref().is_none_or(|f| f.find(bytes).is_some()))
                .map(|(i, _)| i)
                .collect();
            assert_eq!(hits, expected);
        }
    }
    pub fn run() {
        let args: Vec<_> = std::env::args().skip(1).filter(|s| s != "--bench").collect();
        if args.is_empty() || args == ["--check"] {
            check_inputs();
            check();
            return;
        }
        let stage = match args.first().map(String::as_str) {
            Some("--open") => Stage::Open,
            Some("--read") => Stage::Read,
            _ => Stage::Search,
        };
        assert!(
            if stage != Stage::Search {
                args.len() == 4 && args[1] == "-j"
            } else {
                args.len() >= 6 && args[..2] == ["grep", "-j"] && args[3] == "-n"
            },
            "(--open|--read) -j JOBS ROOT or grep -j JOBS -n PATTERN [PATTERN ...] ROOT"
        );
        let jobs: usize = args[2].parse().unwrap();
        assert!((1..=64).contains(&jobs));
        let root = Path::new(args.last().unwrap());
        assert!(root.symlink_metadata().unwrap().is_dir());
        let limit =
            std::env::var("PACK_KIB").unwrap_or_else(|_| "256".into()).parse::<usize>().unwrap();
        assert!(limit <= 4096);
        let plan = Plan {
            stage,
            queries: if stage == Stage::Search {
                args[4..args.len() - 1].iter().map(|p| Query::new(p)).collect()
            } else {
                vec![]
            },
            limit: limit * 1024,
            totals: Mutex::default(),
        };
        let mut walk = WalkBuilder::new(root)
            .threads(jobs)
            .follow_links(false)
            .skip_stdout(true)
            .add_custom_ignore_filename(".rgignore")
            .scoped_parent_ignores(true)
            .parallel_streaming(true)
            .build_parallel();
        walk.filter_linux_leaf_types([FileType::RegularFile]);
        walk.linux_leaf_parts();
        walk.linux_seed_workers();
        walk.visit_with_caller(&mut &plan);
        let (files, bytes, batches) = plan.totals.into_inner().unwrap();
        if std::env::var_os("PACK_AUDIT").is_some() {
            eprintln!("{files} files {bytes} bytes {batches} batches");
        }
        assert_eq!((files, bytes), (6255, if stage == Stage::Open { 0 } else { 151880057 }));
    }
}
fn main() {
    #[cfg(target_os = "linux")]
    linux::run();
}
