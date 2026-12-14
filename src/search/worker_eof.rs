//! Opt-in experiment for ordinary, buffered parallel output.
use std::io::{BufRead, Read};
use std::os::fd::AsRawFd;

use io_uring::{opcode, types, IoUring};

use super::{
    input::{AutoFileReader, SearchInput, BOM_PROBE, BUFFER_CAPACITY},
    *,
};

const WIDTH: usize = 8;

pub(super) fn enabled(search: &SearchPlan<'_>) -> bool {
    let config = search.config;
    config.action == Action::Search
        && config.output == Output::Normal
        && !config.search_zip
        && !config.multiline
        && !config.binary
        && !config.quiet
        && !config.stats
        && config.max_bytes.is_none()
        && matches!(config.encoding.as_deref(), None | Some("auto"))
        && !search.matcher.may_match_across_records()
        && !search.format.line_buffered
        && std::env::var_os("KUJO_EXPERIMENT_WORKER_EOF").is_some_and(|value| value == "1")
}

pub(super) struct Batch<'a, 'p, W: Write> {
    search: &'a SearchPlan<'p>,
    publisher: TreePublisher<'a, W>,
    limit: usize,
    ring: Option<Option<IoUring>>,
    free: Vec<Slot>,
    pending: Vec<Pending>,
}

struct Slot {
    prefix: Vec<u8>,
    refill: Vec<u8>,
    spool: FileOutput,
}

impl Slot {
    fn new(limit: usize) -> Self {
        Self {
            prefix: vec![0; BUFFER_CAPACITY + BOM_PROBE],
            refill: vec![0; BUFFER_CAPACITY],
            spool: FileOutput::new(limit),
        }
    }
}

struct Pending {
    file: SearchFile,
    handle: File,
    slot: Slot,
    length: usize,
    outcome: io::Result<Outcome>,
}

impl<'a, 'p, W: Write> Batch<'a, 'p, W> {
    pub(super) fn new(search: &'a SearchPlan<'p>, sink: &'a TreeSink<W>, limit: usize) -> Self {
        Self {
            search,
            publisher: TreePublisher { sink, output: TreeOutput::default() },
            limit: limit / WIDTH,
            ring: None,
            free: Vec::new(),
            pending: Vec::new(),
        }
    }

    pub(super) fn scan(&mut self, file: SearchFile) -> WalkState {
        let mut slot = self.free.pop().unwrap_or_else(|| Slot::new(self.limit));
        let (outcome, staged) = self.scan_first(&file, &mut slot);
        match (outcome, staged) {
            (outcome, Some((handle, length))) => {
                self.pending.push(Pending { file, handle, slot, length, outcome });
                if self.pending.len() == WIDTH {
                    self.flush()
                } else {
                    WalkState::Continue
                }
            }
            (outcome, _) => self.publish(&file, slot, outcome),
        }
    }

    fn scan_first(
        &self,
        file: &SearchFile,
        slot: &mut Slot,
    ) -> (io::Result<Outcome>, Option<(File, usize)>) {
        if file.explicit || file.stdin {
            return (self.search.file(file, &mut slot.spool), None);
        }
        let (source, mapped) = match self.search.inputs.open(&file.path, true) {
            Ok(source) => source,
            Err(error) => return (Err(error), None),
        };
        let SearchInput::AutoFile(handle, length_hint) = source else {
            return (self.scan_source(file, &mut slot.spool, source, mapped), None);
        };
        let length = match AutoFileReader::read_at(&handle, &mut slot.prefix, 0) {
            Ok(length) => length,
            Err(_) => {
                return (
                    self.scan_source(
                        file,
                        &mut slot.spool,
                        SearchInput::AutoFile(handle, length_hint),
                        mapped,
                    ),
                    None,
                );
            }
        };
        let prefix = &slot.prefix[..length];
        if (1..BOM_PROBE).contains(&length) || encoding_rs::Encoding::for_bom(prefix).is_some() {
            // Preserve the original decoder and its initial probe boundaries.
            return (
                self.scan_source(
                    file,
                    &mut slot.spool,
                    SearchInput::AutoFile(handle, length_hint),
                    mapped,
                ),
                None,
            );
        }
        let defer = (BOM_PROBE..BUFFER_CAPACITY).contains(&length);
        let mut reader = Positioned::new(&handle, prefix, &mut slot.refill, None, defer);
        let result =
            self.scan_source(file, &mut slot.spool, SearchInput::Positioned(&mut reader), mapped);
        let staged = reader.requested.then_some((handle, length));
        (result, staged)
    }

    fn scan_source(
        &self,
        file: &SearchFile,
        spool: &mut FileOutput,
        source: SearchInput<'_>,
        mapped: bool,
    ) -> io::Result<Outcome> {
        search_source(
            file,
            self.search.config,
            self.search.format,
            self.search.matcher,
            spool,
            source,
            mapped,
            None,
        )
    }

    fn publish(
        &mut self,
        file: &SearchFile,
        mut slot: Slot,
        outcome: io::Result<Outcome>,
    ) -> WalkState {
        let state = match outcome.and_then(|report| {
            slot.spool.flush()?;
            Ok(report)
        }) {
            Ok(report) => {
                let printed = report.printed;
                self.publisher.report(report);
                if printed {
                    self.publisher.publish_file(&mut slot.spool, self.limit)
                } else {
                    WalkState::Continue
                }
            }
            Err(error) => self.publisher.sink.publish(|shared| {
                integrate(file, self.search.config, Err(error), &mut shared.totals).map(|_| ())
            }),
        };
        slot.spool.clear(self.limit);
        self.free.push(slot);
        state
    }

    fn flush(&mut self) -> WalkState {
        if self.pending.is_empty() {
            return WalkState::Continue;
        }
        if self.publisher.sink.is_stopped() {
            self.pending.clear();
            return WalkState::Quit;
        }
        let mut pending = std::mem::take(&mut self.pending);
        let mut completed = [None; WIDTH];
        if pending.len() > 1 {
            let ring = self.ring.get_or_insert_with(|| IoUring::new(WIDTH as u32).ok());
            if let Some(ring) = ring {
                submit(ring, &mut pending, &mut completed);
            }
        }
        for (index, Pending { file, handle, mut slot, length, outcome }) in
            pending.drain(..).enumerate()
        {
            if self.publisher.sink.is_stopped() {
                return WalkState::Quit;
            }
            let completion = completed[index];
            let fallback = completion.is_none_or(|read| {
                read < 0
                    && matches!(
                        -read,
                        libc::EINTR | libc::EINVAL | libc::EOPNOTSUPP | libc::EAGAIN | libc::ENOSYS
                    )
            });
            let result = if fallback {
                AutoFileReader::read_at(&handle, &mut slot.refill, length as u64)
            } else {
                completion_result(completion.unwrap())
            };
            let authoritative = match result {
                Ok(0) => outcome,
                Ok(read) => {
                    slot.spool.clear(self.limit);
                    let prefix = &slot.prefix[..length];
                    let mut reader =
                        Positioned::new(&handle, prefix, &mut slot.refill, Some(read), false);
                    self.scan_source(
                        &file,
                        &mut slot.spool,
                        SearchInput::Positioned(&mut reader),
                        false,
                    )
                }
                Err(error) => Err(error),
            };
            if self.publish(&file, slot, authoritative) == WalkState::Quit {
                return WalkState::Quit;
            }
        }
        self.pending = pending;
        WalkState::Continue
    }
}

impl<W: Write> Drop for Batch<'_, '_, W> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.flush();
        }
    }
}

fn completion_result(read: i32) -> io::Result<usize> {
    usize::try_from(read).map_err(|_| io::Error::from_raw_os_error(-read))
}

fn submit(ring: &mut IoUring, files: &mut [Pending], completed: &mut [Option<i32>; WIDTH]) {
    let count = files.len();
    {
        let mut queue = ring.submission();
        for (index, file) in files.iter_mut().enumerate() {
            let read = opcode::Read::new(
                types::Fd(file.handle.as_raw_fd()),
                file.slot.refill.as_mut_ptr(),
                BUFFER_CAPACITY as u32,
            )
            .offset(file.length as u64)
            .build()
            .user_data(index as u64);
            // SAFETY: The worker owns every file and heap buffer exclusively.
            // Nothing below releases or accesses them until all CQEs arrive.
            // Unexpected transport failures abort before those buffers can drop.
            if unsafe { queue.push(&read) }.is_err() {
                std::process::abort();
            }
        }
    }
    let mut received = 0;
    while received < count {
        match ring.submit_and_wait(count - received) {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => std::process::abort(),
        }
        for entry in ring.completion() {
            let index = entry.user_data() as usize;
            let read = entry.result();
            if index >= count || read > BUFFER_CAPACITY as i32 || completed[index].is_some() {
                std::process::abort();
            }
            completed[index] = Some(read);
            received += 1;
        }
    }
}

struct Positioned<'a> {
    file: &'a File,
    prefix: &'a [u8],
    refill: &'a mut [u8],
    start: usize,
    end: usize,
    offset: u64,
    saved: Option<usize>,
    first: bool,
    defer: bool,
    requested: bool,
}

impl<'a> Positioned<'a> {
    fn new(
        file: &'a File,
        prefix: &'a [u8],
        refill: &'a mut [u8],
        saved: Option<usize>,
        defer: bool,
    ) -> Self {
        let end = if prefix.get(..BOM_PROBE).is_some_and(|bytes| bytes.contains(&b'\n'))
            && memchr::memchr(0, prefix).is_some()
        {
            BOM_PROBE
        } else {
            prefix.len()
        };
        Self {
            file,
            prefix,
            refill,
            start: 0,
            end,
            offset: prefix.len() as u64,
            saved,
            first: true,
            defer,
            requested: false,
        }
    }
}

impl Read for Positioned<'_> {
    fn read(&mut self, target: &mut [u8]) -> io::Result<usize> {
        let bytes = self.fill_buf()?;
        let length = target.len().min(bytes.len());
        target[..length].copy_from_slice(&bytes[..length]);
        self.consume(length);
        Ok(length)
    }
}

impl BufRead for Positioned<'_> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.start == self.end && self.first && self.end < self.prefix.len() {
            self.end = self.prefix.len();
        } else if self.start == self.end && self.end != 0 {
            self.first = false;
            self.start = 0;
            self.end = if let Some(read) = self.saved.take() {
                read
            } else if self.defer {
                self.requested = true;
                0
            } else {
                AutoFileReader::read_at(self.file, self.refill, self.offset)?
            };
            self.offset += self.end as u64;
        }
        let data = if self.first { self.prefix } else { &*self.refill };
        Ok(&data[self.start..self.end])
    }

    fn consume(&mut self, length: usize) {
        self.start += length.min(self.end - self.start);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_after_staging_replaces_tentative_unterminated_match() {
        let temp = tempfile::tempdir().unwrap();
        let config = args::parse(["^old$", "."].map(OsString::from)).unwrap();
        let inputs = input::SearchInputs::new(None, &[], false, false, true, None).unwrap();
        let matcher = Matcher::compile(&["^old$".into()], &PatternOptions::default()).unwrap();
        let format = Format {
            show_path: false,
            lines: true,
            heading: false,
            color: false,
            line_buffered: false,
        };
        let search = SearchPlan::new(&config, &inputs, format, &matcher, true);
        let sink = TreeSink {
            state: Mutex::new(TreeSinkState {
                out: Vec::new(),
                totals: Outcome::default(),
                write_error: None,
            }),
            stopped: AtomicBool::new(false),
        };
        {
            let mut batch = Batch::new(&search, &sink, 1 << 20);
            for index in 0..2 {
                let path = temp.path().join(index.to_string());
                std::fs::write(&path, b"old").unwrap();
                let file = SearchFile { path: path.clone(), explicit: false, stdin: false };
                assert_eq!(batch.scan(file), WalkState::Continue);
                assert_eq!(batch.pending.len(), index + 1);
                assert!(!sink.state.lock().unwrap().totals.found);
                let mut writer = std::fs::OpenOptions::new().append(true).open(path).unwrap();
                writer.write_all(b"suffix\nold\n").unwrap();
            }
            // A partial group is drained at the end of the worker's walk.
        }
        let state = sink.state.into_inner().unwrap();
        assert_eq!(state.out, b"2:old\n2:old\n");
        assert!(state.totals.found);
        assert!(!state.totals.error);
    }
}
