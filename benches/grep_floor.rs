//! Diagnostic controls for a static, trusted drivers/net fixture.
//! In-memory inputs and pre-enumerated paths are never head-to-head scores.
#![forbid(unsafe_code)]

#[cfg(unix)]
mod unix {
    use kujo::search::{scan, Matcher, PatternOptions, ScanOptions};
    use rustix::fs::{fstat, openat, FileType, Mode, OFlags, CWD};
    use std::{
        ffi::CString,
        fs::File,
        io::{self, Read},
        ops::ControlFlow,
        os::unix::{ffi::OsStrExt, fs::FileExt},
        path::{Path, PathBuf},
        process::{Command, Stdio},
        thread,
        time::Instant,
    };
    const FILES: usize = 6255;
    const BYTES: usize = 151_880_057;
    struct Input {
        parent: PathBuf,
        name: CString,
        bytes: Vec<u8>,
    }

    fn open(dir: &File, name: &CString) -> File {
        let fd = openat(
            dir,
            name.as_c_str(),
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOCTTY,
            Mode::empty(),
        )
        .unwrap();
        assert_eq!(FileType::from_raw_mode(fstat(&fd).unwrap().st_mode), FileType::RegularFile);
        fd.into()
    }
    fn directory(path: &Path) -> File {
        openat(
            CWD,
            path,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
            Mode::empty(),
        )
        .unwrap()
        .into()
    }
    fn command(bin: &Path) -> Command {
        let mut c = Command::new(bin);
        c.arg("grep").stdin(Stdio::null());
        for key in ["KUJO_GREP_CACHE", "KUJO_GREP_WATCH", "RIPGREP_CONFIG_PATH", "RIPGREP_THREADS"]
        {
            c.env_remove(key);
        }
        c
    }
    fn records(out: Vec<u8>) -> Vec<Vec<u8>> {
        let mut rows: Vec<_> = out.split_inclusive(|b| *b == b'\n').map(<[u8]>::to_vec).collect();
        rows.sort_unstable();
        rows
    }
    fn through_eof(f: &File, buf: &mut [u8]) -> usize {
        let mut n = 0;
        loop {
            match f.read_at(buf, n as u64) {
                Ok(0) => return n,
                Ok(k) => n += k,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => panic!("{e}"),
            }
        }
    }
    // Keep descriptor ownership in the producer until a validated batch is ready.
    fn batches(mut rest: &[Input], width: usize, mut consume: impl FnMut(&mut Vec<(File, usize)>)) {
        let mut pending = Vec::with_capacity(width);
        while let Some(first) = rest.first() {
            let dir = directory(&first.parent);
            let n = rest.iter().take_while(|i| i.parent == first.parent).count();
            for item in &rest[..n] {
                pending.push((open(&dir, &item.name), item.bytes.len()));
                if pending.len() == width {
                    consume(&mut pending);
                }
            }
            rest = &rest[n..];
        }
        if !pending.is_empty() {
            consume(&mut pending);
        }
    }

    fn drain(batch: &mut Vec<(File, usize)>, buf: &mut [u8]) -> usize {
        batch
            .drain(..)
            .map(|(f, len)| {
                let size = through_eof(&f, buf);
                assert_eq!(size, len);
                size
            })
            .sum()
    }

    fn worker(inputs: &[Input], stage: &str, matcher: &Matcher, needle: &[u8]) -> usize {
        if matches!(stage, "memory" | "filtered") {
            let finder = memchr::memmem::Finder::new(needle);
            let options = ScanOptions {
                skip_unmatched_records: true,
                skip_binary: true,
                ..Default::default()
            };
            return inputs
                .iter()
                .filter(|item| stage == "memory" || finder.find(&item.bytes).is_some())
                .map(|item| {
                    scan(item.bytes.as_slice(), matcher, &options, |_| {
                        Ok(ControlFlow::Continue(()))
                    })
                    .unwrap()
                    .matched_lines as usize
                })
                .sum();
        }
        if stage == "probe" {
            let finder = memchr::memmem::Finder::new(needle);
            return inputs.iter().filter(|item| finder.find(&item.bytes).is_some()).count();
        }
        let mut buf = vec![0; 65536];
        if stage == "pipeline" {
            return thread::scope(|scope| {
                let (tx, rx) = std::sync::mpsc::sync_channel(2);
                scope.spawn(move || {
                    batches(inputs, 8, |group| {
                        tx.send(std::mem::replace(group, Vec::with_capacity(8))).unwrap()
                    })
                });
                rx.into_iter().map(|mut group| drain(&mut group, &mut buf)).sum()
            });
        }
        let mut total = 0;
        batches(inputs, if stage == "batch8" { 8 } else { 1 }, |group| {
            if stage == "open" {
                total += group.len();
                group.clear();
            } else {
                total += drain(group, &mut buf);
            }
        });
        total
    }
    pub fn run() {
        let args: Vec<_> = std::env::args_os().filter(|a| a != "--bench").collect();
        if args.len() == 1 {
            return;
        }
        assert_eq!(args.len(), 5, "pass KUJO ROOT THREADS ROUNDS");
        let bin = Path::new(&args[1]);
        let root = Path::new(&args[2]).canonicalize().unwrap();
        let jobs = args[3].to_str().unwrap().parse::<usize>().unwrap();
        let runs = args[4].to_str().unwrap().parse::<usize>().unwrap();
        assert!(
            (2..=64).contains(&jobs) && jobs % 2 == 0 && runs > 0,
            "use an even thread count, 2 through 64"
        );
        let list = command(bin).arg("--files").arg(&root).output().unwrap();
        assert!(list.status.success() && list.stderr.is_empty());
        let mut paths = records(list.stdout);
        assert_eq!(paths.len(), FILES);
        paths.dedup();
        assert_eq!(paths.len(), FILES);
        let inputs: Vec<_> = paths
            .into_iter()
            .map(|mut line| {
                assert_eq!(line.pop(), Some(b'\n'));
                let path = Path::new(std::ffi::OsStr::from_bytes(&line));
                assert!(path.starts_with(&root) && path.canonicalize().unwrap() == path);
                let parent = path.parent().unwrap().to_owned();
                let name = CString::new(path.file_name().unwrap().as_bytes()).unwrap();
                let mut bytes = vec![];
                open(&directory(&parent), &name).read_to_end(&mut bytes).unwrap();
                Input { parent, name, bytes }
            })
            .collect();
        assert_eq!(inputs.iter().map(|i| i.bytes.len()).sum::<usize>(), BYTES);
        let stages = [
            "startup", "list", "open", "read", "batch8", "pipeline", "probe", "memory", "filtered",
            "discard", "capture",
        ];
        println!("pattern,round,stage,ms");
        for (pattern, needle, lines) in
            [("TODO", "TODO", 1015), ("[A-Z]+_SUSPEND", "_SUSPEND", 645)]
        {
            let matcher = Matcher::compile(&[pattern.into()], &PatternOptions::default()).unwrap();
            let selected = inputs
                .iter()
                .filter(|i| memchr::memmem::find(&i.bytes, needle.as_bytes()).is_some())
                .count();
            let reference = command(bin).args(["-j1", "-n", pattern]).arg(&root).output().unwrap();
            assert!(reference.status.success() && reference.stderr.is_empty());
            let expected = records(reference.stdout);
            assert_eq!(expected.len(), lines);
            for round in 0..runs + 3 {
                for i in 0..stages.len() {
                    let stage = stages[(i + round) % stages.len()];
                    let mut cmd = command(bin);
                    cmd.arg(format!("-j{jobs}"));
                    match stage {
                        "startup" => {
                            cmd.arg("--version");
                        }
                        "list" => {
                            cmd.arg("--files").arg(&root);
                        }
                        _ => {
                            cmd.args(["-n", pattern]).arg(&root);
                        }
                    }
                    let start = Instant::now();
                    let elapsed = match stage {
                        "startup" | "list" | "discard" => {
                            assert!(cmd.stdout(Stdio::null()).status().unwrap().success());
                            start.elapsed()
                        }
                        "capture" => {
                            let out = cmd.output().unwrap();
                            let elapsed = start.elapsed();
                            assert!(out.status.success() && out.stderr.is_empty());
                            assert!(
                                records(out.stdout) == expected,
                                "output differs for {pattern} in round {round}"
                            );
                            elapsed
                        }
                        _ => {
                            let count = thread::scope(|scope| {
                                let handles: Vec<_> = inputs
                                    .chunks(inputs.len().div_ceil(if stage == "pipeline" {
                                        jobs / 2
                                    } else {
                                        jobs
                                    }))
                                    .map(|chunk| {
                                        scope.spawn(|| {
                                            worker(chunk, stage, &matcher, needle.as_bytes())
                                        })
                                    })
                                    .collect();
                                handles.into_iter().map(|h| h.join().unwrap()).sum::<usize>()
                            });
                            let elapsed = start.elapsed();
                            assert_eq!(
                                count,
                                match stage {
                                    "open" => FILES,
                                    "probe" => selected,
                                    "memory" | "filtered" => lines,
                                    _ => BYTES,
                                }
                            );
                            elapsed
                        }
                    };
                    if round >= 3 {
                        println!(
                            "{pattern},{},{stage},{:.6}",
                            round - 2,
                            elapsed.as_secs_f64() * 1000.0
                        );
                    }
                }
            }
        }
    }
}
fn main() {
    #[cfg(unix)]
    unix::run();
}
