//! Linux drivers/net probe. Measures transfer or mandatory-literal filtering, never search results.
#![forbid(unsafe_code)]

#[cfg(target_os = "linux")]
mod linux {
    use kujo::search::walk::{walk, WalkOptions};
    use memchr::memmem::Finder;
    use rustix::{
        fs::{fstat, openat, FileType, Mode, OFlags, CWD},
        thread::{sched_getaffinity, sched_setaffinity, CpuSet},
    };
    use std::{
        ffi::CString,
        fs::File,
        io::Read,
        os::unix::ffi::OsStrExt,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering::Relaxed},
        thread,
    };

    const BLOCK: usize = 64 * 1024;
    const WIDTH: usize = 8;
    struct Batch {
        parent: PathBuf,
        names: Vec<CString>,
    }

    // Preserve only the suffix that could start a cross-read match.
    #[derive(Default)]
    struct Probe {
        suffix: [u8; 16],
        kept: usize,
        hit: bool,
    }
    impl Probe {
        fn feed(&mut self, finder: &Finder<'_>, bytes: &[u8]) {
            if self.hit {
                return;
            }
            let n = finder.needle().len() - 1;
            assert!(2 * n <= self.suffix.len());
            let k = n.min(bytes.len());
            self.suffix[self.kept..self.kept + k].copy_from_slice(&bytes[..k]);
            self.hit = finder.find(&self.suffix[..self.kept + k]).is_some()
                || finder.find(bytes).is_some();
            if bytes.len() >= n {
                self.suffix[..n].copy_from_slice(&bytes[bytes.len() - n..]);
                self.kept = n;
            } else {
                let end = self.kept + k;
                self.kept = end.min(n);
                self.suffix.copy_within(end - self.kept..end, 0);
            }
        }
    }

    fn check_boundaries() {
        for needle in ["TODO", "_SUSPEND"] {
            let finder = Finder::new(needle);
            for text in [format!("x{needle}y"), format!("x{}y", &needle[1..]), needle.to_string()] {
                for split in 0..=text.len() {
                    for size in 1..=text.len() {
                        let mut probe = Probe::default();
                        probe.feed(&finder, &text.as_bytes()[..split]);
                        for chunk in text.as_bytes()[split..].chunks(size) {
                            probe.feed(&finder, chunk);
                        }
                        assert_eq!(probe.hit, text.contains(needle));
                    }
                }
            }
        }
    }

    // Only for the transfer control. A nonzero short send cannot establish EOF.
    fn transfer(file: &File, sink: &File) -> usize {
        let mut offset = 0;
        loop {
            match rustix::fs::sendfile(sink, file, Some(&mut offset), BLOCK) {
                Ok(0) => return offset.try_into().unwrap(),
                Ok(_) | Err(rustix::io::Errno::INTR) => {}
                Err(error) => panic!("sendfile failed: {error}"),
            }
        }
    }

    fn check_transfer() {
        use std::io::{Seek, Write};

        let mut source = tempfile::tempfile().unwrap();
        let sink = File::options().write(true).open("/dev/null").unwrap();
        assert_eq!(transfer(&source, &sink), 0);
        source.write_all(&vec![b'x'; BLOCK + 17]).unwrap();
        source.rewind().unwrap();
        assert_eq!(transfer(&source, &sink), BLOCK + 17);
        assert_eq!(source.stream_position().unwrap(), 0);
    }

    pub fn run() {
        let args: Vec<_> = std::env::args_os().skip(1).filter(|a| a != "--bench").collect();
        if args.is_empty() || (args.len() == 1 && args[0] == "--check") {
            check_boundaries();
            check_transfer();
            return;
        }
        assert_eq!(args.len(), 4, "ROOT NEEDLE JOBS POLICY");
        let root = PathBuf::from(&args[0]).canonicalize().unwrap();
        let needle = args[1].as_bytes();
        let jobs: usize = args[2].to_str().unwrap().parse().unwrap();
        let policy = args[3].to_str().unwrap();
        let transfer_only = matches!(policy, "read" | "sendfile");
        if transfer_only {
            assert_eq!(needle, b"-", "use - instead of a needle for transfer controls");
        } else {
            assert!(matches!(needle, b"TODO" | b"_SUSPEND"));
            assert!(matches!(policy, "buffer" | "stream" | "stripe" | "pin" | "steal"));
        }
        let allowed = sched_getaffinity(None).unwrap();
        let cpus: Vec<_> = (0..CpuSet::MAX_CPU).filter(|&i| allowed.is_set(i)).collect();
        assert!((1..=cpus.len()).contains(&jobs));
        let mut groups: Vec<Batch> = Vec::new();
        for entry in walk(&[root], &WalkOptions::default()).unwrap() {
            let path = entry.unwrap().path;
            let parent = path.parent().unwrap();
            if groups.last().is_none_or(|g| g.parent != parent || g.names.len() == WIDTH) {
                groups.push(Batch { parent: parent.into(), names: Vec::new() });
            }
            groups
                .last_mut()
                .unwrap()
                .names
                .push(CString::new(path.file_name().unwrap().as_bytes()).unwrap());
        }
        let cursors: Vec<_> = (0..jobs).map(AtomicUsize::new).collect();
        let worker = |id: usize| {
            if policy == "pin" {
                let mut mask = CpuSet::new();
                mask.set(cpus[id]);
                sched_setaffinity(None, &mask).unwrap();
            }
            let sink = (policy == "sendfile")
                .then(|| File::options().write(true).open("/dev/null").unwrap());
            let finder = Finder::new(needle);
            let mut buf = vec![0; BLOCK];
            let mut all = Vec::new();
            let mut totals = [0usize; 3];
            let mut visit = |idx: usize| {
                let batch = &groups[idx];
                let dir = openat(
                    CWD,
                    &batch.parent,
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .unwrap();
                for name in &batch.names {
                    let fd = openat(
                        &dir,
                        name.as_c_str(),
                        OFlags::RDONLY
                            | OFlags::CLOEXEC
                            | OFlags::NOFOLLOW
                            | OFlags::NOCTTY
                            | OFlags::NONBLOCK,
                        Mode::empty(),
                    )
                    .unwrap();
                    assert_eq!(
                        FileType::from_raw_mode(fstat(&fd).unwrap().st_mode),
                        FileType::RegularFile
                    );
                    let mut file = File::from(fd);
                    if let Some(sink) = &sink {
                        totals[0] += 1;
                        totals[1] += transfer(&file, sink);
                        continue;
                    }
                    let mut probe = Probe::default();
                    all.clear();
                    loop {
                        let n = match file.read(&mut buf) {
                            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                            r => r.unwrap(),
                        };
                        if n == 0 {
                            break;
                        }
                        totals[1] += n;
                        if policy == "buffer" {
                            assert!(all.len() + n <= 16 * 1024 * 1024);
                            all.extend_from_slice(&buf[..n]);
                        } else if !transfer_only {
                            probe.feed(&finder, &buf[..n]);
                        }
                    }
                    totals[0] += 1;
                    totals[2] += usize::from(if policy == "buffer" {
                        finder.find(&all).is_some()
                    } else {
                        probe.hit
                    });
                }
            };
            if policy == "steal" {
                for shift in 0..jobs {
                    let cursor = &cursors[(id + shift) % jobs];
                    loop {
                        let idx = cursor.fetch_add(jobs, Relaxed);
                        if idx >= groups.len() {
                            break;
                        }
                        visit(idx);
                    }
                }
            } else if matches!(policy, "stripe" | "pin") {
                (id..groups.len()).step_by(jobs).for_each(visit);
            } else {
                (groups.len() * id / jobs..groups.len() * (id + 1) / jobs).for_each(visit);
            }
            totals
        };
        let mut sum = [0; 3];
        thread::scope(|s| {
            let handles: Vec<_> = (0..jobs).map(|id| s.spawn(move || worker(id))).collect();
            for h in handles {
                for (total, n) in sum.iter_mut().zip(h.join().unwrap()) {
                    *total += n;
                }
            }
        });
        assert_eq!(&sum[..2], &[6255, 151880057]);
        if transfer_only {
            println!("{} {} -", sum[0], sum[1]);
            return;
        }
        assert_eq!(sum[2], if needle == b"TODO" { 398 } else { 198 });
        println!("{} {} {}", sum[0], sum[1], sum[2]);
    }
}

fn main() {
    #[cfg(target_os = "linux")]
    linux::run();
}
