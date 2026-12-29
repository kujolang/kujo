use std::cell::{Cell, RefCell};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek};
use std::path::Path;
use std::process::{Child, ChildStderr, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, RecvTimeoutError, Sender},
    Arc,
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use encoding_rs::Encoding;
use encoding_rs_io::DecodeReaderBytesBuilder;
use ignore::overrides::{Override, OverrideBuilder};

pub(super) const BUFFER_CAPACITY: usize = 64 * 1024;
#[cfg(unix)]
pub(super) const BULK_CAPACITY: usize = 4 * BUFFER_CAPACITY;
const SMALL_FILE_READ_AHEAD: usize = 8 * 1024;
pub(super) const BOM_PROBE: usize = 3;
#[cfg(unix)]
const MAX_COMPRESSED_INPUT: usize = 256 * 1024;

/// Buffer a byte stream with BOM detection or an explicitly selected encoding.
pub fn reader(input: impl Read, encoding: Option<&str>) -> Result<impl BufRead, String> {
    let builder = decoder_builder(encoding)?;
    Ok(BufReader::with_capacity(BUFFER_CAPACITY, builder.build(input)))
}

fn decoder_builder(encoding: Option<&str>) -> Result<DecodeReaderBytesBuilder, String> {
    let mut builder = DecodeReaderBytesBuilder::new();
    builder.utf8_passthru(true).strip_bom(true).bom_override(true);
    match encoding {
        None | Some("auto") => {}
        Some("none") => {
            builder.bom_sniffing(false).strip_bom(false);
        }
        Some(label) => {
            let codec = Encoding::for_label_no_replacement(label.as_bytes())
                .ok_or_else(|| format!("invalid encoding: {label}"))?;
            builder.encoding(Some(codec));
        }
    }
    Ok(builder)
}

thread_local! {
    static CLI_BUFFERS: RefCell<CliBuffers> = const { RefCell::new(CliBuffers {
        scan_output: Vec::new(),
        decoder_input: Vec::new(),
    }) };
}

#[derive(Default)]
pub(super) struct CliBuffers {
    scan_output: Vec<u8>,
    decoder_input: Vec<u8>,
}

impl CliBuffers {
    fn window(&mut self, size: usize) -> (&mut [u8], &mut Vec<u8>) {
        // Keep bulk positioned reads aligned at both ends of the copy.
        // This is an optimization only, independent of the OS page size.
        let alignment = if size > BUFFER_CAPACITY + BOM_PROBE { 4096 } else { 1 };
        self.aligned_window(size, alignment)
    }

    #[cfg(unix)]
    fn directory_window(&mut self) -> (&mut [u8], &mut Vec<u8>) {
        // The worker reuses this window across siblings. Align vector probes
        // without adding padding to one-off explicit files or streams.
        self.aligned_window(BUFFER_CAPACITY + BOM_PROBE, 64)
    }

    fn aligned_window(&mut self, size: usize, alignment: usize) -> (&mut [u8], &mut Vec<u8>) {
        let required = size + (alignment - 1);
        if self.scan_output.len() < required {
            self.scan_output = vec![0; required];
        }
        let start = self.scan_output.as_ptr().align_offset(alignment);
        // A preceding large file must not change the next file's probe.
        (&mut self.scan_output[start..start + size], &mut self.decoder_input)
    }
}

pub(super) trait CliScan<T> {
    #[cfg(unix)]
    fn file_probe_limit(&self) -> usize {
        0
    }

    /// A result valid only if this untranscoded prefix is the entire file.
    #[cfg(unix)]
    fn complete_miss(&self, _prefix: &[u8]) -> Option<T> {
        None
    }

    // Count-only scans revisit less data between refills than formatters.
    #[cfg(unix)]
    fn read_capacity(&self) -> usize {
        BULK_CAPACITY
    }

    #[cfg(target_os = "linux")]
    // If the required literal is absent from every overlapping block,
    // the caller may return this result after confirming EOF.
    fn segmented_probe(&self) -> Option<(&memchr::memmem::Finder<'static>, T)> {
        None
    }

    fn scan(self, reader: impl BufRead) -> io::Result<T>;
}

// Formatters share one reader-independent implementation. Match-only
// operations can specialize the scanner for each concrete reader instead.
pub(super) struct DynamicScan<F>(pub(super) F);

impl<T, F: FnOnce(&mut dyn BufRead) -> io::Result<T>> CliScan<T> for DynamicScan<F> {
    fn scan(self, mut reader: impl BufRead) -> io::Result<T> {
        self.0(&mut reader)
    }
}

/// Borrow one initialized buffer pair per CLI worker. The scanner keeps
/// the same decoder and logical chunk size as the general reader.
pub(super) fn with_cli_reader<T>(
    input: &mut SearchInput<'_>,
    encoding: Option<&str>,
    max_bytes: Option<u64>,
    preserve_binary_probe: bool,
    scan: impl CliScan<T>,
) -> io::Result<T> {
    #[cfg(target_os = "linux")]
    if let SearchInput::Positioned(reader) = input {
        return scan.scan(reader);
    }
    if let Some(bytes) = input.verified_text(encoding, max_bytes) {
        return scan.scan(bytes);
    }
    CLI_BUFFERS.with(|buffers| {
        buffers.borrow_mut().scan_input(input, encoding, max_bytes, preserve_binary_probe, scan)
    })
}

// Bound the retained prefix per streaming worker. The length hint controls
// admission only. A miss always requires a zero-byte read at the live end.
#[cfg(target_os = "linux")]
const SEGMENT_LIMIT: usize = 1024 * 1024;

#[cfg(target_os = "linux")]
enum SegmentResult {
    Miss,
    Candidate(usize),
    Decode,
}

#[cfg(target_os = "linux")]
fn probe_segments(
    file: &File,
    hint: usize,
    window: &mut [u8],
    finder: &memchr::memmem::Finder<'_>,
) -> SegmentResult {
    let first = BUFFER_CAPACITY + BOM_PROBE;
    let Some(mut filled) = AutoFileReader::prefix_length(file, &mut window[..first]) else {
        return SegmentResult::Decode;
    };
    // Search only new bytes plus the overlap needed for a split literal.
    // Keep all prior windows for the normal reader if a later block hits.
    let overlap = finder.needle().len() - 1;
    debug_assert!(overlap < first && hint <= SEGMENT_LIMIT);
    let mut from = 0;
    while finder.find(&window[from..filled]).is_none() {
        if filled == hint {
            if matches!(AutoFileReader::read_at(file, &mut [0], filled as u64), Ok(0)) {
                return SegmentResult::Miss;
            }
            break;
        }
        // A short read or changing file returns to ordinary live refills.
        if filled < first || filled > hint || AutoFileReader::complete_windows(filled) != filled {
            break;
        }
        let next = &mut window[filled..filled + BUFFER_CAPACITY];
        match AutoFileReader::read_at(file, next, filled as u64) {
            Ok(0) => return SegmentResult::Miss,
            Ok(n) => {
                from = filled - overlap;
                filled += n;
            }
            Err(_) => break,
        }
    }
    SegmentResult::Candidate(filled)
}

impl CliBuffers {
    pub(super) fn scan_input<T>(
        &mut self,
        input: &mut SearchInput<'_>,
        encoding: Option<&str>,
        max_bytes: Option<u64>,
        preserve_binary_probe: bool,
        scan: impl CliScan<T>,
    ) -> io::Result<T> {
        #[cfg(not(unix))]
        let _ = preserve_binary_probe;
        #[cfg(unix)]
        let ordinary = BUFFER_CAPACITY + BOM_PROBE;
        #[cfg(unix)]
        if max_bytes.is_none() && matches!(encoding, None | Some("auto")) {
            if let SearchInput::AutoFile(file, length) = input {
                #[cfg(target_os = "linux")]
                if *length > ordinary as u64 && *length <= SEGMENT_LIMIT as u64 {
                    if let Some((finder, miss)) = scan.segmented_probe() {
                        let (window, _) = self.window(SEGMENT_LIMIT + BOM_PROBE);
                        match probe_segments(file, *length as usize, window, finder) {
                            SegmentResult::Miss => return Ok(miss),
                            SegmentResult::Candidate(n) => {
                                return scan.scan(AutoFileReader::<false>::from_prefix(
                                    file,
                                    window,
                                    AutoFileReader::complete_windows(n),
                                    preserve_binary_probe,
                                ));
                            }
                            SegmentResult::Decode => {
                                return self.scan_decoded(input, encoding, max_bytes, scan)
                            }
                        }
                    }
                }
                // Size is only a scheduling hint. Never use it to infer EOF.
                let size = if *length > ordinary as u64 && *length <= scan.file_probe_limit() as u64
                {
                    // Reuse a single aligned window across siblings, including
                    // the partial tail in the whole-file probe.
                    scan.file_probe_limit() + BOM_PROBE
                } else if *length >= 1024 * 1024 {
                    scan.read_capacity() + BOM_PROBE
                } else {
                    ordinary
                };
                let (window, _) = self.window(size);
                if let Some(physical) = AutoFileReader::prefix_length(file, window) {
                    // The size hint and a short read cannot prove EOF. If the
                    // probe sees more bytes, resume at the original position.
                    // Zero also represents an unavailable length hint.
                    if (*length == 0 || physical as u64 == *length) && physical < size {
                        if let Some(miss) = scan.complete_miss(&window[..physical]) {
                            if matches!(
                                AutoFileReader::read_at(file, &mut [0], physical as u64),
                                Ok(0)
                            ) {
                                return Ok(miss);
                            }
                        }
                    }
                    return scan.scan(AutoFileReader::<false>::from_prefix(
                        file,
                        window,
                        AutoFileReader::complete_windows(physical),
                        preserve_binary_probe,
                    ));
                }
            }
        }
        self.scan_decoded(input, encoding, max_bytes, scan)
    }

    fn scan_decoded<T>(
        &mut self,
        input: &mut SearchInput<'_>,
        encoding: Option<&str>,
        max_bytes: Option<u64>,
        scan: impl CliScan<T>,
    ) -> io::Result<T> {
        let (scan_output, decoder_input) = self.window(BUFFER_CAPACITY + BOM_PROBE);
        decoder_input.resize(8 * 1024, 0);
        let builder = decoder_builder(encoding)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        let input = input.take(max_bytes.unwrap_or(u64::MAX));
        let decoder = builder.build_with_buffer(input, decoder_input.as_mut_slice())?;
        let reader = BorrowedReader {
            input: decoder,
            buffer: &mut scan_output[..BUFFER_CAPACITY],
            start: 0,
            end: 0,
        };
        scan.scan(reader)
    }
}

#[cfg(unix)]
pub(super) fn scan_regular_file<T>(mut file: File, scan: impl CliScan<T>) -> io::Result<T> {
    CLI_BUFFERS.with(|buffers| {
        let mut buffers = buffers.borrow_mut();
        let (scan_output, decoder_input) = buffers.directory_window();
        let count = match read_file(&file, scan_output) {
            Ok(count) => count,
            Err(error) if termination_status().is_some() => return Err(error),
            Err(_) => {
                let _ = file.rewind();
                return scan_auto_decoded(&file, scan_output, decoder_input, scan);
            }
        };
        if AutoFileReader::<true>::can_use_prefix(&scan_output[..count]) {
            return scan.scan(AutoFileReader::<true>::from_prefix(
                &file,
                scan_output,
                count,
                false,
            ));
        }

        if file.rewind().is_ok() {
            return scan_auto_decoded(&file, scan_output, decoder_input, scan);
        }
        // Some regular-looking inputs are not seekable. Replay everything
        // consumed by the probe so decoding starts from the first byte.
        let prefix = scan_output[..count].to_vec();
        scan_auto_decoded(prefix.as_slice().chain(&file), scan_output, decoder_input, scan)
    })
}

#[cfg(unix)]
fn scan_auto_decoded<T>(
    input: impl Read,
    output: &mut [u8],
    decoder_buffer: &mut Vec<u8>,
    scan: impl CliScan<T>,
) -> io::Result<T> {
    decoder_buffer.resize(8 * 1024, 0);
    let input = SearchInput::Plain(Box::new(input));
    let decoder = decoder_builder(None)
        .expect("automatic encoding is valid")
        .build_with_buffer(input, decoder_buffer)?;
    scan.scan(BorrowedReader {
        input: decoder,
        buffer: &mut output[..BUFFER_CAPACITY],
        start: 0,
        end: 0,
    })
}

#[cfg(unix)]
fn read_file(file: &File, buffer: &mut [u8]) -> io::Result<usize> {
    loop {
        if termination_status().is_some() {
            return Err(io::Error::other("search interrupted"));
        }
        match rustix::io::read(file, &mut *buffer) {
            Err(rustix::io::Errno::INTR) => continue,
            result => return result.map_err(io::Error::from),
        }
    }
}

struct BorrowedReader<'a, R> {
    input: R,
    buffer: &'a mut [u8],
    start: usize,
    end: usize,
}

impl<R: Read> Read for BorrowedReader<'_, R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let bytes = self.fill_buf()?;
        let length = bytes.len().min(out.len());
        out[..length].copy_from_slice(&bytes[..length]);
        self.consume(length);
        Ok(length)
    }
}

impl<R: Read> BufRead for BorrowedReader<'_, R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.start == self.end {
            self.end = self.input.read(self.buffer)?;
            self.start = 0;
        }
        Ok(&self.buffer[self.start..self.end])
    }

    fn consume(&mut self, length: usize) {
        self.start += length.min(self.end - self.start);
    }
}

/// Share the first validated file read between BOM detection and scanning.
#[cfg(unix)]
pub(super) struct AutoFileReader<'a, const SEQUENTIAL: bool = false> {
    file: &'a File,
    buffer: &'a mut [u8],
    start: usize,
    end: usize,
    prefetched: usize,
    offset: u64,
}

#[cfg(unix)]
impl<'a> AutoFileReader<'a> {
    #[cfg(test)]
    fn new(file: &'a File, buffer: &'a mut [u8], preserve_binary_probe: bool) -> Option<Self> {
        let count = Self::prefix_length(file, buffer)?;
        Some(Self::from_prefix(file, buffer, Self::complete_windows(count), preserve_binary_probe))
    }

    // A positional read leaves byte zero available to the decoder on a BOM
    // or an incomplete encoding probe. Prepare the reader only after a hit.
    fn prefix_length(file: &File, buffer: &mut [u8]) -> Option<usize> {
        let (_, count) = Self::window(file, buffer, 0).ok()?;
        Self::can_use_prefix(&buffer[..count]).then_some(count)
    }

    // Re-read a partial future window when requested so an append can
    // still join it, including a binary marker.
    fn complete_windows(count: usize) -> usize {
        if count > BUFFER_CAPACITY + BOM_PROBE {
            count - (count - BOM_PROBE) % BUFFER_CAPACITY
        } else {
            count
        }
    }

    // Include the probe bytes in the first read. Subsequent bulk reads
    // overlap those three bytes to keep the physical offset aligned.
    // Expose only new bytes. A short read of just the overlap cannot
    // prove EOF, so retry at the exact logical offset in that case.
    fn window(file: &File, buffer: &mut [u8], offset: u64) -> io::Result<(usize, usize)> {
        let first = offset == 0;
        let ordinary = BUFFER_CAPACITY + if first { BOM_PROBE } else { 0 };
        if buffer.len() >= 2 * BUFFER_CAPACITY + BOM_PROBE
            && (first || offset % BUFFER_CAPACITY as u64 == BOM_PROBE as u64)
        {
            let skip = if first { 0 } else { BOM_PROBE };
            match Self::read_at(file, buffer, offset - skip as u64) {
                Ok(n) if n > skip => {
                    let end = if first { n } else { Self::complete_windows(n) };
                    return Ok((skip, end));
                }
                Ok(0) if first => return Ok((0, 0)),
                Err(error) if termination_status().is_some() => return Err(error),
                _ => {}
            }
        }
        Self::read_at(file, &mut buffer[..ordinary], offset).map(|n| (0, n))
    }

    pub(super) fn read_at(file: &File, buffer: &mut [u8], offset: u64) -> io::Result<usize> {
        loop {
            if termination_status().is_some() {
                return Err(io::Error::other("search interrupted"));
            }
            match rustix::io::pread(file, &mut *buffer, offset) {
                Err(rustix::io::Errno::INTR) => continue,
                result => return result.map_err(io::Error::from),
            }
        }
    }
}

#[cfg(unix)]
impl<'a, const SEQUENTIAL: bool> AutoFileReader<'a, SEQUENTIAL> {
    fn can_use_prefix(bytes: &[u8]) -> bool {
        bytes.is_empty() || (bytes.len() >= BOM_PROBE && Encoding::for_bom(bytes).is_none())
    }

    fn from_prefix(
        file: &'a File,
        buffer: &'a mut [u8],
        count: usize,
        preserve_binary_probe: bool,
    ) -> Self {
        // A binary chunk rejects all of its records. The decoder's short
        // probe only changes the result if it contains a complete line or
        // the caller converts NUL bytes into record terminators.
        let keep_probe = preserve_binary_probe || buffer[..count.min(BOM_PROBE)].contains(&b'\n');
        let first = count.min(BUFFER_CAPACITY + BOM_PROBE);
        let end = if keep_probe && memchr::memchr(0, &buffer[..first]).is_some() {
            BOM_PROBE
        } else {
            first
        };
        Self { file, buffer, start: 0, end, prefetched: count, offset: count as u64 }
    }
}

#[cfg(unix)]
impl<const SEQUENTIAL: bool> Read for AutoFileReader<'_, SEQUENTIAL> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let bytes = self.fill_buf()?;
        let length = bytes.len().min(out.len());
        out[..length].copy_from_slice(&bytes[..length]);
        self.consume(length);
        Ok(length)
    }
}

#[cfg(unix)]
impl<const SEQUENTIAL: bool> BufRead for AutoFileReader<'_, SEQUENTIAL> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.start == self.end {
            if self.end < self.prefetched {
                if termination_status().is_some() {
                    return Err(io::Error::other("search interrupted"));
                }
                self.end = self.prefetched.min(self.end + BUFFER_CAPACITY);
            } else if self.offset > 0 && self.end > 0 {
                let (start, end) = if SEQUENTIAL {
                    (0, read_file(self.file, &mut self.buffer[..BUFFER_CAPACITY])?)
                } else {
                    let (start, end) = AutoFileReader::window(self.file, self.buffer, self.offset)?;
                    self.offset += (end - start) as u64;
                    (start, end)
                };
                self.start = start;
                self.prefetched = end;
                self.end = end.min(start + BUFFER_CAPACITY);
            }
        }
        Ok(&self.buffer[self.start..self.end])
    }

    fn consume(&mut self, length: usize) {
        self.start += length.min(self.end - self.start);
    }
}

#[derive(PartialEq, Eq)]
pub(super) enum BinaryRecords {
    AsText,
    SplitAtNul,
    PreserveNul,
}

pub(super) struct BinaryReader<'a, R> {
    inner: R,
    records: BinaryRecords,
    buffer: Vec<u8>,
    consumed: usize,
    offset: u64,
    binary_offset: &'a Cell<Option<u64>>,
}

impl<'a, R> BinaryReader<'a, R> {
    pub(super) fn new(
        inner: R,
        records: BinaryRecords,
        binary_offset: &'a Cell<Option<u64>>,
    ) -> Self {
        Self { inner, records, buffer: Vec::new(), consumed: 0, offset: 0, binary_offset }
    }
}

impl<R: BufRead> Read for BinaryReader<'_, R> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let bytes = self.fill_buf()?;
        let length = bytes.len().min(out.len());
        out[..length].copy_from_slice(&bytes[..length]);
        self.consume(length);
        Ok(length)
    }
}

impl<R: BufRead> BinaryReader<'_, R> {
    pub(super) fn can_prefilter(&self) -> bool {
        self.records == BinaryRecords::SplitAtNul
    }

    /// The second value is a lower bound on the first possible anchor.
    /// None rules out the anchor in this slice, not a cross-buffer match.
    pub(super) fn fill_prefiltered_buf(
        &mut self,
        anchor: Option<u8>,
    ) -> io::Result<(&[u8], Option<usize>)> {
        if self.records == BinaryRecords::AsText {
            return Ok((self.inner.fill_buf()?, Some(0)));
        }
        if self.consumed < self.buffer.len() {
            return Ok((&self.buffer[self.consumed..], Some(0)));
        }
        self.buffer.clear();
        self.consumed = 0;
        let slice = self.inner.fill_buf()?;
        if self.records == BinaryRecords::PreserveNul && self.offset >= BUFFER_CAPACITY as u64 {
            return Ok((slice, Some(0)));
        }
        let inspected = if self.records == BinaryRecords::PreserveNul {
            &slice[..slice.len().min(BUFFER_CAPACITY - self.offset as usize)]
        } else {
            slice
        };
        let mut start = 0;
        let index = if let Some(anchor) = anchor
            .filter(|_| self.records == BinaryRecords::SplitAtNul && inspected.len() >= 16 * 1024)
        {
            let Some(first) = super::probe::nul_or_anchor(anchor, inspected) else {
                // There is neither a NUL to rewrite nor a possible match
                // in a complete record wholly inside this block.
                return Ok((slice, None));
            };
            if inspected[first] == 0 {
                Some(first)
            } else {
                start = first;
                let rest = first + 1;
                memchr::memchr(0, &inspected[rest..]).map(|index| rest + index)
            }
        } else {
            memchr::memchr(0, inspected)
        };
        let Some(index) = index else {
            return Ok((slice, Some(start)));
        };
        if self.binary_offset.get().is_none() {
            self.binary_offset.set(Some(self.offset + index as u64));
        }
        if self.records == BinaryRecords::PreserveNul {
            return Ok((slice, Some(0)));
        }
        self.buffer.extend(slice.iter().map(|byte| if *byte == 0 { b'\n' } else { *byte }));
        Ok((&self.buffer, Some(0)))
    }
}

impl<R: BufRead> BufRead for BinaryReader<'_, R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.fill_prefiltered_buf(None).map(|(bytes, _)| bytes)
    }

    fn consume(&mut self, amount: usize) {
        if self.records != BinaryRecords::AsText {
            if !self.buffer.is_empty() {
                self.consumed += amount;
            }
            self.offset += amount as u64;
        }
        self.inner.consume(amount);
    }
}

/// Input transformations used only when requested by the command line.
pub(super) struct SearchInputs {
    preprocessor: Option<OsString>,
    pre_globs: Override,
    compressed: bool,
    probe_compression_magic: bool,
    #[cfg(unix)]
    native_compression: NativeCompression,
    preserve_binary_layout: bool,
    sniff_bom: bool,
}

impl SearchInputs {
    pub(super) fn new(
        preprocessor: Option<OsString>,
        pre_globs: &[String],
        compressed: bool,
        preserve_binary_layout: bool,
        sniff_bom: bool,
        max_bytes: Option<u64>,
    ) -> io::Result<Self> {
        #[cfg(not(unix))]
        let _ = max_bytes;
        let pre_globs = if pre_globs.is_empty() {
            Override::empty()
        } else {
            let mut builder = OverrideBuilder::new(std::env::current_dir()?);
            for glob in pre_globs {
                builder.add(glob).map_err(io::Error::other)?;
            }
            builder.build().map_err(io::Error::other)?
        };
        // The reference registers built-in magic rules without resolving PATH
        // on Unix. Windows registers only rules with a resolvable helper.
        let probe_compression_magic =
            compressed && CODECS.iter().any(|codec| !codec.magic.is_empty() && codec.registered());
        Ok(Self {
            preprocessor,
            pre_globs,
            compressed,
            probe_compression_magic,
            #[cfg(unix)]
            native_compression: NativeCompression::new(compressed && max_bytes.is_none()),
            preserve_binary_layout,
            sniff_bom,
        })
    }

    pub(super) fn open(
        &self,
        path: &Path,
        allow_read_ahead: bool,
    ) -> io::Result<(SearchInput<'static>, bool)> {
        let (mut file, length) = crate::path_security::open_regular_file_with_len(path)?;
        if let Some(program) = &self.preprocessor {
            if !self.pre_globs.matched(path, false).is_ignore() {
                let mut command = Command::new(resolve_program(program)?);
                command.arg(path).stdin(file);
                return Ok((
                    SearchInput::Transform(ProcessInput::spawn(command, "preprocessor")?),
                    false,
                ));
            }
        }
        if self.compressed {
            let named = path.file_name().and_then(|name| {
                CODECS.iter().find(|codec| {
                    codec.suffixes.iter().any(|suffix| name.as_encoded_bytes().ends_with(suffix))
                })
            });
            if let Some(codec) = named {
                #[cfg(unix)]
                if let Some(decoded) = self.native_compression.decode(codec, &file, length)? {
                    return Ok((
                        SearchInput::Decoded(DecodedFile(io::Cursor::new(decoded))),
                        false,
                    ));
                }
                if let Some(decoded) = codec.open(&file)? {
                    return Ok((SearchInput::Transform(decoded), false));
                }
            }
            if self.probe_compression_magic {
                let mut magic = Vec::with_capacity(6);
                (&mut file).take(6).read_to_end(&mut magic)?;
                file.rewind()?;
                if let Some(codec) = CODECS
                    .iter()
                    .find(|codec| !codec.magic.is_empty() && magic.starts_with(codec.magic))
                {
                    if Some(codec.program) != named.map(|codec| codec.program) {
                        if let Some(decoded) = codec.open(&file)? {
                            return Ok((SearchInput::Transform(decoded), false));
                        }
                    }
                }
            }
            if self.probe_compression_magic || named.is_some_and(Codec::registered) {
                // A decompression reader uses buffered binary handling even
                // when no helper could start or the file is uncompressed.
                return Ok((SearchInput::File(file), false));
            }
        }
        let preserve_binary_layout =
            self.preserve_binary_layout && (!self.sniff_bom || !starts_with_bom(&mut file)?);
        let input = if cfg!(unix)
            && self.sniff_bom
            && !self.preserve_binary_layout
            && self.preprocessor.is_none()
            && !self.compressed
            && allow_read_ahead
        {
            SearchInput::AutoFile(file, length)
        } else if allow_read_ahead
            && self.sniff_bom
            && !self.preserve_binary_layout
            && (1..=SMALL_FILE_READ_AHEAD as u64).contains(&length)
        {
            // Serve the decoder's initial three-byte read from the same OS
            // read as the payload, while preserving its chunk boundaries.
            SearchInput::SmallFile(file)
        } else {
            SearchInput::File(file)
        };
        Ok((input, preserve_binary_layout))
    }
}

#[cfg(unix)]
struct NativeCompression {
    enabled: bool,
    gzip: std::sync::OnceLock<bool>,
    zstd: std::sync::OnceLock<bool>,
}

#[cfg(unix)]
impl NativeCompression {
    fn new(enabled: bool) -> Self {
        Self { enabled, gzip: Default::default(), zstd: Default::default() }
    }

    fn decode(&self, codec: &Codec, file: &File, length: u64) -> io::Result<Option<Vec<u8>>> {
        const MAX_OUTPUT: usize = 1024 * 1024;
        if !self.enabled || length == 0 || length > MAX_COMPRESSED_INPUT as u64 {
            return Ok(None);
        }
        // Resolve helper precedence only for eligible inputs of this codec.
        // Share the result across all search workers.
        let gzip = match codec.program {
            "gzip"
                if *self.gzip.get_or_init(|| {
                    std::env::var_os("GZIP").is_none() && system_decoder("gzip")
                }) =>
            {
                true
            }
            "zstd" if *self.zstd.get_or_init(|| system_decoder("zstd")) => false,
            _ => return Ok(None),
        };
        let decoded = COMPRESSED_INPUT.with(|scratch| {
            let mut scratch = scratch.borrow_mut();
            let scratch = scratch.get_or_insert_with(CompressionBuffers::new);
            let mut used = 0;
            loop {
                let count =
                    AutoFileReader::read_at(file, &mut scratch.input[used..], used as u64).ok()?;
                if count == 0 {
                    break;
                }
                used += count;
                if used == scratch.input.len() {
                    if used > MAX_COMPRESSED_INPUT {
                        return None;
                    }
                    let next = (used * 2).min(MAX_COMPRESSED_INPUT + 1);
                    scratch.input.try_reserve_exact(next - used).ok()?;
                    scratch.input.resize(next, 0);
                }
            }
            let compressed = &scratch.input[..used];
            let mut decoded = DECOMPRESSED_OUTPUT.with(Cell::take);
            let result = if gzip {
                if decode_gzip_member(compressed, &mut scratch.gzip, &mut decoded, MAX_OUTPUT) {
                    true
                } else {
                    decoded.clear();
                    flate2::bufread::MultiGzDecoder::new(compressed)
                        .take((MAX_OUTPUT + 1) as u64)
                        .read_to_end(&mut decoded)
                        .is_ok()
                }
            } else if let Some(plan) = zstd_output_plan(compressed, MAX_OUTPUT) {
                if scratch.zstd.is_none() {
                    scratch.zstd = zstd::zstd_safe::DCtx::try_create();
                }
                if decoded.capacity() > MAX_OUTPUT {
                    decoded = Vec::new();
                }
                scratch.zstd.as_mut().is_some_and(|context| {
                    // Known frame sizes permit one bounded decode. An
                    // unknown size can still need a larger destination.
                    decoded.try_reserve_exact(plan.initial).is_ok()
                        && (context.decompress(&mut decoded, compressed).is_ok()
                            || plan.unknown
                                && decoded.capacity() < MAX_OUTPUT
                                && decoded.try_reserve_exact(MAX_OUTPUT).is_ok()
                                && context.decompress(&mut decoded, compressed).is_ok())
                })
            } else {
                false
            };
            if result && decoded.len() <= MAX_OUTPUT && memchr::memchr(0, &decoded).is_none() {
                return Some(decoded);
            }
            release_decompressed(decoded);
            None
        });
        // Positional reads leave the validated descriptor at offset zero
        // for helper diagnostics on corrupt, unsupported or binary streams.
        if termination_status().is_some() {
            return Err(io::Error::other("search interrupted"));
        }
        Ok(decoded)
    }
}

/// Decode a single fixed-header gzip member into worker-owned storage.
/// ISIZE is an untrusted hint, never proof of a complete stream. Anything
/// ambiguous (including optional headers and concatenation) is replayed
/// by MultiGzDecoder from the original input.
#[cfg(unix)]
fn decode_gzip_member(
    input: &[u8],
    state: &mut Option<flate2::Decompress>,
    output: &mut Vec<u8>,
    limit: usize,
) -> bool {
    use flate2::{Crc, Decompress, FlushDecompress, Status};

    if input.len() < 18 || !input.starts_with(&[0x1f, 0x8b, 8, 0]) {
        return false;
    }
    let (member, trailer) = input.split_at(input.len() - 8);
    let payload = &member[10..];
    let size = u32::from_le_bytes(trailer[4..].try_into().unwrap()) as usize;
    // Leave one spare byte to distinguish exhaustion from stream end.
    if size > limit || output.try_reserve_exact(size + 1).is_err() {
        return false;
    }
    // decompress_vec can fill all spare capacity. A previous multi-member
    // decode may have grown this vector beyond the single-member budget.
    if output.capacity() > limit + 1 {
        return false;
    }
    if let Some(decoder) = state {
        decoder.reset(false);
    }
    let decoder = state.get_or_insert_with(|| Decompress::new(false));
    if !matches!(
        decoder.decompress_vec(payload, output, FlushDecompress::Finish),
        Ok(Status::StreamEnd)
    ) || decoder.total_in() != payload.len() as u64
        || decoder.total_out() != size as u64
    {
        return false;
    }
    let mut crc = Crc::new();
    crc.update(output);
    crc.sum().to_le_bytes() == trailer[..4]
}

#[cfg(unix)]
struct ZstdOutputPlan {
    initial: usize,
    unknown: bool,
}

/// A size-less, dictionary-free stream has a fixed six-byte frame
/// header. For a single final block, its length and optional checksum
/// locate the end without walking the frame a second time in libzstd.
/// Any unrecognized layout takes the general path. The decoder still
/// verifies the entire frame, including its checksum.
#[cfg(unix)]
fn single_stream_block(bytes: &[u8]) -> bool {
    let [0x28, 0xb5, 0x2f, 0xfd, flags, window, lo, mid, hi, rest @ ..] = bytes else {
        return false;
    };
    if !matches!(*flags, 0 | 4) || *window > 0x60 || lo & 1 == 0 {
        return false;
    }
    let length = (u32::from_le_bytes([*lo, *mid, *hi, 0]) >> 3) as usize;
    let payload = match (lo >> 1) & 3 {
        0 | 2 => length,
        1 => 1, // RLE stores just the repeated byte.
        _ => return false,
    };
    length <= 128 * 1024 && rest.len() == payload + usize::from(*flags)
}

/// Keep the streaming decoder's 4 MiB window ceiling for every frame.
/// Declared sizes only guide allocation. The decoder validates the data
/// and the caller still checks the actual output length and binary marker.
#[cfg(unix)]
fn zstd_output_plan(mut frames: &[u8], limit: usize) -> Option<ZstdOutputPlan> {
    use zstd::zstd_safe::{find_frame_compressed_size, get_frame_content_size};

    if single_stream_block(frames) {
        return Some(ZstdOutputPlan { initial: (64 * 1024).min(limit), unknown: true });
    }
    let mut known = 0usize;
    let mut unknown = false;
    while let [0x28, 0xb5, 0x2f, 0xfd, descriptor, window, ..] = frames {
        let single = descriptor & 0x20 != 0;
        // Exponent 12 with mantissa zero declares 4 MiB. Single-segment
        // frames instead use their declared content size as the window.
        if !single && *window > 0x60 {
            return None;
        }
        // With neither a size flag nor a single segment there is no
        // content-size field. Avoid a second header parse for streams.
        let content_size = if !single && descriptor >> 6 == 0 {
            None
        } else {
            get_frame_content_size(frames).ok()?
        };
        match content_size {
            Some(size) => {
                if single && size > 4 * 1024 * 1024 {
                    return None;
                }
                known = known.checked_add(usize::try_from(size).ok()?)?;
                if known > limit {
                    return None;
                }
            }
            None if !single => unknown = true,
            None => return None,
        }
        let size = find_frame_compressed_size(frames).ok()?;
        frames = frames.get(size..)?;
    }
    if !frames.is_empty() {
        return None;
    }
    let initial = if unknown { known.saturating_add(64 * 1024).min(limit) } else { known };
    Some(ZstdOutputPlan { initial, unknown })
}

#[cfg(unix)]
struct CompressionBuffers {
    gzip: Option<flate2::Decompress>,
    input: Vec<u8>,
    zstd: Option<zstd::zstd_safe::DCtx<'static>>,
}

#[cfg(unix)]
impl CompressionBuffers {
    fn new() -> Self {
        Self { input: vec![0; 8 * 1024], gzip: None, zstd: None }
    }
}

#[cfg(unix)]
thread_local! {
    static COMPRESSED_INPUT: RefCell<Option<CompressionBuffers>> = const { RefCell::new(None) };
    static DECOMPRESSED_OUTPUT: Cell<Vec<u8>> = const { Cell::new(Vec::new()) };
}

#[cfg(unix)]
pub(super) struct DecodedFile(io::Cursor<Vec<u8>>);

#[cfg(unix)]
fn release_decompressed(mut bytes: Vec<u8>) {
    bytes.clear();
    let _ = DECOMPRESSED_OUTPUT.try_with(|scratch| scratch.set(bytes));
}

#[cfg(unix)]
impl Drop for DecodedFile {
    fn drop(&mut self) {
        release_decompressed(std::mem::take(self.0.get_mut()));
    }
}

#[cfg(unix)]
fn system_decoder(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|path| system_decoder_on_path(program, &path))
}

#[cfg(unix)]
fn system_decoder_on_path(program: &str, path: &OsStr) -> bool {
    use rustix::fs::{access, Access};

    // A caller's custom executable takes precedence over the system codec.
    for directory in std::env::split_paths(path) {
        let candidate = directory.join(program);
        if candidate.is_file() && access(&candidate, Access::EXEC_OK).is_ok() {
            if directory == Path::new("/usr/bin") || directory == Path::new("/bin") {
                return true;
            }
            #[cfg(target_os = "linux")]
            if program == "zstd" && directory == Path::new("/usr/local/bin") {
                return is_local_zstd_binary(&candidate);
            }
            return false;
        }
    }
    false
}

#[cfg(all(unix, test))]
#[test]
fn system_decoder_respects_custom_path_entries() -> io::Result<()> {
    use std::os::unix::{ffi::OsStrExt, fs::PermissionsExt};
    let root = tempfile::tempdir()?;
    // A missing non-UTF-8 component must not hide a later override.
    // macOS filesystems can reject creating such a directory.
    let missing = root.path().join(OsStr::from_bytes(b"missing-\xff"));
    let dir = root.path().join("custom tools");
    std::fs::create_dir(&dir)?;
    let shell = dir.join("sh");
    let path = std::env::join_paths([missing.as_path(), dir.as_path(), Path::new("/bin")]).unwrap();
    assert!(system_decoder_on_path("sh", &path));
    std::fs::write(&shell, b"")?;
    std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o600))?;
    assert!(system_decoder_on_path("sh", &path));
    std::fs::remove_file(&shell)?;
    std::os::unix::fs::symlink("/bin/sh", shell)?;
    assert!(!system_decoder_on_path("sh", &path));
    assert!(system_decoder_on_path("sh", OsStr::new("/bin")));
    Ok(())
}

#[cfg(target_os = "linux")]
fn is_local_zstd_binary(candidate: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;

    // Hosted Ubuntu runners install their distribution of zstd here.
    // Preserve custom helpers, including symlinks and shell scripts.
    let Ok(metadata) = candidate.symlink_metadata() else {
        return false;
    };
    if !metadata.is_file() || metadata.uid() != 0 || metadata.mode() & 0o022 != 0 {
        return false;
    }
    let mut magic = [0; 4];
    File::open(candidate).and_then(|mut file| file.read_exact(&mut magic)).is_ok()
        && magic == *b"\x7fELF"
}

fn starts_with_bom(file: &mut File) -> io::Result<bool> {
    let mut bytes = [0; 3];
    let mut length = 0;
    while length < bytes.len() {
        match file.read(&mut bytes[length..]) {
            Ok(0) => break,
            Ok(read) => length += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    file.rewind()?;
    Ok(Encoding::for_bom(&bytes[..length]).is_some())
}

struct Codec {
    suffixes: &'static [&'static [u8]],
    magic: &'static [u8],
    program: &'static str,
    args: &'static [&'static str],
}

impl Codec {
    fn registered(&self) -> bool {
        resolve_program(OsStr::new(self.program)).is_ok()
    }

    fn open(&self, file: &File) -> io::Result<Option<ProcessInput>> {
        // The decoder consumes an already opened regular file. A pathname
        // cannot be reinterpreted as a decoder argument or reopened as a FIFO.
        let decoded = resolve_program(OsStr::new(self.program)).and_then(|program| {
            let mut command = Command::new(program);
            command.args(self.args).stdin(file.try_clone()?);
            ProcessInput::spawn(command, "decompressor")
        });
        match decoded {
            Ok(reader) => Ok(Some(reader)),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied
                ) =>
            {
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }
}

const CODECS: &[Codec] = &[
    Codec { suffixes: &[b".gz", b".tgz"], magic: b"\x1f\x8b", program: "gzip", args: &["-dc"] },
    Codec { suffixes: &[b".bz2", b".tbz2"], magic: b"BZh", program: "bzip2", args: &["-dc"] },
    Codec { suffixes: &[b".xz", b".txz"], magic: b"\xfd7zXZ\0", program: "xz", args: &["-dc"] },
    Codec { suffixes: &[b".lz4"], magic: b"\x04\x22\x4d\x18", program: "lz4", args: &["-dc"] },
    Codec { suffixes: &[b".lzma"], magic: b"", program: "xz", args: &["--format=lzma", "-dc"] },
    Codec { suffixes: &[b".br"], magic: b"", program: "brotli", args: &["-dc"] },
    Codec {
        suffixes: &[b".zst", b".zstd"],
        magic: b"\x28\xb5\x2f\xfd",
        program: "zstd",
        args: &["-qdc"],
    },
    Codec { suffixes: &[b".Z"], magic: b"\x1f\x9d", program: "uncompress", args: &["-c"] },
];

#[cfg(not(windows))]
pub(super) fn resolve_program(program: &OsStr) -> io::Result<std::path::PathBuf> {
    Ok(program.into())
}

#[cfg(windows)]
pub(super) fn resolve_program(program: &OsStr) -> io::Result<std::path::PathBuf> {
    // Use an explicit path to prevent CreateProcess from preferring the
    // current directory over PATH. Batch scripts invoke cmd.exe implicitly.
    let mut name = std::path::PathBuf::from(program);
    if name.extension().is_none() {
        name.set_extension("exe");
    }
    if !name.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a Windows executable (.exe)",
        ));
    }
    if name.is_absolute() || name.components().count() > 1 {
        return std::path::absolute(name);
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&paths).filter(|path| !path.as_os_str().is_empty()) {
            let candidate = directory.join(&name);
            if candidate.is_file() {
                return std::path::absolute(candidate);
            }
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!("{} is unavailable on PATH", name.display()),
    ))
}

/// Preserve an explicit completion boundary through decoding and search.
pub(super) enum SearchInput<'a> {
    Plain(Box<dyn Read + 'a>),
    #[cfg(target_os = "linux")]
    Positioned(&'a mut dyn BufRead),
    #[cfg(unix)]
    Decoded(DecodedFile),
    File(File),
    SmallFile(File),
    AutoFile(File, u64),
    ReadAhead(BufReader<File>),
    Transform(ProcessInput),
}

impl SearchInput<'_> {
    // Only native decompression validates the entire payload for NUL.
    // Transcoding (including BOM detection) could change those bytes.
    pub(super) fn verified_text(
        &self,
        encoding: Option<&str>,
        limit: Option<u64>,
    ) -> Option<&[u8]> {
        #[cfg(unix)]
        if let Self::Decoded(decoded) = self {
            let bytes = decoded.0.get_ref();
            return (limit.is_none()
                && matches!(encoding, None | Some("auto"))
                && Encoding::for_bom(bytes).is_none())
            .then_some(bytes.as_slice());
        }
        let _ = (encoding, limit);
        None
    }

    pub(super) fn small_literal_match<T>(
        &mut self,
        search: impl FnOnce(&[u8]) -> T,
    ) -> io::Result<Option<T>> {
        let Self::SmallFile(file) = self else {
            return Ok(None);
        };
        // The extra byte detects growth beyond the read-ahead budget.
        let mut bytes = [0; SMALL_FILE_READ_AHEAD + 1];
        let length = loop {
            match file.read(&mut bytes) {
                Ok(length) => break length,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        };
        let bytes = &bytes[..length];
        let bom = bytes.starts_with(b"\xef\xbb\xbf")
            || bytes.starts_with(b"\xff\xfe")
            || bytes.starts_with(b"\xfe\xff");
        if length > SMALL_FILE_READ_AHEAD || bom {
            file.rewind()?;
            return Ok(None);
        }
        if length != 0 {
            let mut extra = [0];
            loop {
                match file.read(&mut extra) {
                    Ok(0) => break,
                    Ok(_) => {
                        file.rewind()?;
                        return Ok(None);
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => {
                        // EOF confirmation is only needed by the fast path.
                        // Let the streaming search decide whether it needs
                        // this read after processing its first records.
                        file.rewind()?;
                        return Ok(None);
                    }
                }
            }
        }
        Ok(Some(search(bytes)))
    }

    pub(super) fn with_read_ahead(self) -> Self {
        match self {
            Self::SmallFile(file) => {
                Self::ReadAhead(BufReader::with_capacity(SMALL_FILE_READ_AHEAD, file))
            }
            input => input,
        }
    }

    pub(super) fn finish(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(_)
            | Self::File(_)
            | Self::SmallFile(_)
            | Self::AutoFile(..)
            | Self::ReadAhead(_) => Ok(()),
            #[cfg(unix)]
            Self::Decoded(_) => Ok(()),
            #[cfg(target_os = "linux")]
            Self::Positioned(_) => Ok(()),
            Self::Transform(process) => process.close(false),
        }
    }
}

pub(super) fn termination_status() -> Option<u8> {
    #[cfg(unix)]
    {
        crate::interpreter::native_functions::system::process_cancel_signal()
            .map(|signal| 128 + signal as u8)
    }
    #[cfg(not(unix))]
    None
}

impl Read for SearchInput<'_> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if termination_status().is_some() {
            return Err(io::Error::other("search interrupted"));
        }
        match self {
            Self::Plain(reader) => reader.read(output),
            #[cfg(target_os = "linux")]
            Self::Positioned(reader) => reader.read(output),
            #[cfg(unix)]
            Self::Decoded(decoded) => decoded.0.read(output),
            Self::File(file) | Self::SmallFile(file) | Self::AutoFile(file, _) => file.read(output),
            Self::ReadAhead(file) => file.read(output),
            Self::Transform(process) => process.read(output),
        }
    }
}

#[derive(Debug)]
pub(super) struct TransformError(String);

impl std::fmt::Display for TransformError {
    fn fmt(&self, format: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(format)
    }
}

impl std::error::Error for TransformError {}

const DIAGNOSTIC_BYTES: usize = 16 * 1024;
const CLOSE_GRACE: Duration = Duration::from_secs(1);
const PROCESS_POLL: Duration = Duration::from_millis(10);

enum CloseRequest {
    Finish,
    Cancel,
}

#[cfg(unix)]
fn set_nonblocking(pipe: impl std::os::fd::AsFd) -> io::Result<()> {
    use rustix::fs::{fcntl_getfl, fcntl_setfl, OFlags};
    let flags = fcntl_getfl(pipe.as_fd())?;
    Ok(fcntl_setfl(pipe, flags | OFlags::NONBLOCK)?)
}

#[cfg(unix)]
fn read_process_pipe(
    pipe: &mut (impl Read + std::os::fd::AsFd),
    output: &mut [u8],
    queued: &mut Option<u64>,
    finished: impl Fn() -> bool,
) -> io::Result<usize> {
    use rustix::event::{poll, PollFd, PollFlags, Timespec};
    use rustix::io::{ioctl_fionread, Errno};

    const WAIT: Timespec = Timespec { tv_sec: 0, tv_nsec: 10_000_000 };
    loop {
        if queued.is_none() && finished() {
            // After ownership ends, drain bytes already queued. A descendant
            // outside the group may keep the pipe open indefinitely.
            *queued = Some(ioctl_fionread(&*pipe)?);
        }
        let limit = queued.and_then(|bytes| usize::try_from(bytes).ok()).unwrap_or(output.len());
        let limit = limit.min(output.len());
        if limit == 0 {
            return Ok(0);
        }
        match pipe.read(&mut output[..limit]) {
            Ok(read) => {
                if let Some(queued) = queued {
                    *queued -= read as u64;
                }
                return Ok(read);
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                match poll(&mut [PollFd::new(&*pipe, PollFlags::IN)], Some(&WAIT)) {
                    Ok(_) | Err(Errno::INTR) => {}
                    Err(error) => return Err(error.into()),
                }
            }
            Err(error) => return Err(error),
        }
    }
}

#[cfg(not(unix))]
fn read_process_pipe(
    pipe: &mut impl Read,
    output: &mut [u8],
    _queued: &mut Option<u64>,
    _finished: impl Fn() -> bool,
) -> io::Result<usize> {
    pipe.read(output)
}

struct Diagnostic {
    bytes: Vec<u8>,
    truncated: bool,
}

impl Diagnostic {
    fn drain(mut pipe: ChildStderr, finished: Arc<AtomicBool>) -> io::Result<Self> {
        let mut diagnostic = Self { bytes: Vec::with_capacity(DIAGNOSTIC_BYTES), truncated: false };
        let mut chunk = [0; 8192];
        let mut queued = None;
        loop {
            let count = match read_process_pipe(&mut pipe, &mut chunk, &mut queued, || {
                finished.load(Ordering::Acquire)
            }) {
                Ok(0) => return Ok(diagnostic),
                Ok(count) => count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            };
            let retained = count.min(DIAGNOSTIC_BYTES - diagnostic.bytes.len());
            diagnostic.bytes.extend_from_slice(&chunk[..retained]);
            diagnostic.truncated |= retained != count;
        }
    }

    fn text(&self) -> String {
        let text = String::from_utf8_lossy(&self.bytes);
        if self.truncated {
            format!("{} [stderr truncated]", text.trim_end())
        } else {
            text.trim_end().to_owned()
        }
    }
}

struct OwnedProcess {
    child: Option<Child>,
    #[cfg(windows)]
    job: crate::interpreter::native_functions::system::command_job::CommandJob,
}

impl OwnedProcess {
    fn spawn(command: &mut Command) -> io::Result<Self> {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        #[cfg(windows)]
        let (child, job) =
            crate::interpreter::native_functions::system::command_job::CommandJob::spawn(command)?;
        #[cfg(not(windows))]
        let child = command.spawn()?;
        Ok(Self {
            child: Some(child),
            #[cfg(windows)]
            job,
        })
    }

    fn has_exited(&mut self) -> io::Result<bool> {
        let child = self.child.as_mut().expect("process is owned");
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            use rustix::process::{waitid, Pid, WaitId, WaitIdOptions};
            let pid = Pid::from_child(child);
            // Keep the leader waitable until the last process-group signal.
            // This prevents PID reuse from redirecting cleanup to another group.
            let options = WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT;
            loop {
                match waitid(WaitId::Pid(pid), options) {
                    Ok(status) => return Ok(status.is_some()),
                    Err(rustix::io::Errno::INTR) => continue,
                    Err(error) => return Err(error.into()),
                }
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        child.try_wait().map(|status| status.is_some())
    }

    fn reap(&mut self) -> io::Result<ExitStatus> {
        let mut child = self.child.take().expect("process is owned");
        #[cfg(windows)]
        let terminated = self.job.terminate().is_ok();
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let terminated = {
            use rustix::process::{kill_process_group, Pid, Signal};
            kill_process_group(Pid::from_child(&child), Signal::KILL).is_ok()
        };
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
        let terminated = false;
        if !terminated {
            let _ = child.kill();
        }
        child.wait()
    }
}

impl Drop for OwnedProcess {
    fn drop(&mut self) {
        if self.child.is_some() {
            let _ = self.reap();
        }
    }
}

struct ProcessExit {
    status: ExitStatus,
    timed_out: bool,
}

fn supervise(
    mut process: OwnedProcess,
    control: Receiver<CloseRequest>,
) -> io::Result<ProcessExit> {
    let mut deadline = None;
    loop {
        if termination_status().is_some() {
            return Ok(ProcessExit { status: process.reap()?, timed_out: false });
        }
        if process.has_exited()? {
            return Ok(ProcessExit { status: process.reap()?, timed_out: false });
        }
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            return Ok(ProcessExit { status: process.reap()?, timed_out: true });
        }
        match control.recv_timeout(PROCESS_POLL) {
            Ok(CloseRequest::Finish) => deadline = Some(Instant::now() + CLOSE_GRACE),
            Ok(CloseRequest::Cancel) | Err(RecvTimeoutError::Disconnected) => {
                return Ok(ProcessExit { status: process.reap()?, timed_out: false });
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

/// Drain diagnostics continually, stream stdout, and own each helper's child tree.
pub(super) struct ProcessInput {
    stdout: Option<ChildStdout>,
    queued_stdout: Option<u64>,
    diagnostic_finished: Arc<AtomicBool>,
    control: Sender<CloseRequest>,
    supervisor: Option<JoinHandle<io::Result<ProcessExit>>>,
    diagnostic: Option<JoinHandle<io::Result<Diagnostic>>>,
    kind: &'static str,
}

impl ProcessInput {
    pub(super) fn spawn(mut command: Command, kind: &'static str) -> io::Result<Self> {
        #[cfg(unix)]
        crate::interpreter::native_functions::system::install_process_signal_handler();
        if termination_status().is_some() {
            return Err(io::Error::other("search interrupted"));
        }
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut process = OwnedProcess::spawn(&mut command).map_err(|error| {
            io::Error::new(error.kind(), format!("{kind} could not start: {error}"))
        })?;
        let child = process.child.as_mut().expect("just spawned process");
        let stdout = child.stdout.take().expect("piped stdout");
        let stderr = child.stderr.take().expect("piped stderr");
        #[cfg(unix)]
        {
            set_nonblocking(&stdout)?;
            set_nonblocking(&stderr)?;
        }
        let diagnostic_finished = Arc::new(AtomicBool::new(false));
        let finished = Arc::clone(&diagnostic_finished);
        let diagnostic =
            thread::Builder::new().spawn(move || Diagnostic::drain(stderr, finished))?;

        // Keep process ownership on the caller until both workers start. If
        // either thread fails to start, OwnedProcess still reaps on this path.
        let (owner, handoff) = mpsc::sync_channel(0);
        let (control, requests) = mpsc::channel();
        let supervisor = match thread::Builder::new().spawn(move || {
            let process = handoff.recv().map_err(|_| io::Error::other("process handoff closed"))?;
            supervise(process, requests)
        }) {
            Ok(supervisor) => supervisor,
            Err(error) => {
                drop(process);
                diagnostic_finished.store(true, Ordering::Release);
                let _ = diagnostic.join();
                return Err(error);
            }
        };
        if let Err(error) = owner.send(process) {
            drop(error);
            let _ = supervisor.join();
            diagnostic_finished.store(true, Ordering::Release);
            let _ = diagnostic.join();
            return Err(io::Error::other("cannot transfer helper process ownership"));
        }
        Ok(Self {
            stdout: Some(stdout),
            queued_stdout: None,
            diagnostic_finished,
            control,
            supervisor: Some(supervisor),
            diagnostic: Some(diagnostic),
            kind,
        })
    }

    fn stop(&mut self, request: CloseRequest) -> io::Result<Option<(ProcessExit, Diagnostic)>> {
        self.stdout = None;
        let Some(supervisor) = self.supervisor.take() else {
            return Ok(None);
        };
        let _ = self.control.send(request);
        let exit = supervisor.join().map_err(|_| io::Error::other("process supervisor panicked"));
        self.diagnostic_finished.store(true, Ordering::Release);
        let diagnostic = self
            .diagnostic
            .take()
            .expect("diagnostic worker is owned")
            .join()
            .map_err(|_| io::Error::other("process diagnostic worker panicked"));
        Ok(Some((exit??, diagnostic??)))
    }

    fn close(&mut self, eof: bool) -> io::Result<()> {
        let result = self.stop(CloseRequest::Finish).map_err(|error| {
            io::Error::new(
                error.kind(),
                TransformError(format!("{} cleanup failed: {error}", self.kind)),
            )
        })?;
        let Some((exit, diagnostic)) = result else {
            return Ok(());
        };
        // A parent that closes stdout early can make an otherwise successful
        // helper exit on its broken output pipe. Follow the reference and
        // surface early failures only when the helper produced diagnostics.
        if exit.status.success() || (!eof && diagnostic.bytes.is_empty()) {
            return Ok(());
        }
        let reason = if exit.timed_out {
            "did not exit after closing stdout".to_owned()
        } else {
            format!("failed ({})", exit.status)
        };
        let message = format!("{} {reason}: {}", self.kind, diagnostic.text());
        let kind = if exit.timed_out { io::ErrorKind::TimedOut } else { io::ErrorKind::Other };
        Err(io::Error::new(kind, TransformError(message)))
    }
}

impl Read for ProcessInput {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let Some(stdout) = &mut self.stdout else {
            return Ok(0);
        };
        if output.is_empty() {
            return Ok(0);
        }
        let supervisor = self.supervisor.as_ref().expect("active stdout requires a supervisor");
        let count = read_process_pipe(stdout, output, &mut self.queued_stdout, || {
            supervisor.is_finished()
        })?;
        if count == 0 {
            self.close(true)?;
        }
        Ok(count)
    }
}

impl Drop for ProcessInput {
    fn drop(&mut self) {
        let _ = self.stop(CloseRequest::Cancel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn segmented_misses_require_live_eof_and_cover_split_literals() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("input");
        let mut window = vec![0; SEGMENT_LIMIT + BOM_PROBE];
        let finder = memchr::memmem::Finder::new(b"needle");
        let mut check = |bytes: &[u8], hint| {
            std::fs::write(&path, bytes).unwrap();
            let file = File::open(&path).unwrap();
            probe_segments(&file, hint, &mut window, &finder)
        };
        let mut data = vec![b'x'; SEGMENT_LIMIT];
        assert!(matches!(check(&data, data.len()), SegmentResult::Miss));
        let boundary = 2 * BUFFER_CAPACITY + BOM_PROBE;
        // Simulate growth since fstat, including growth after a full window.
        for hint in [boundary, boundary + 7] {
            assert!(matches!(check(&data, hint), SegmentResult::Candidate(_)));
        }
        for split in 1..6 {
            let start = boundary - split;
            data[start..start + 6].copy_from_slice(b"needle");
            assert!(matches!(check(&data, data.len()), SegmentResult::Candidate(_)));
            data[start..start + 6].fill(b'x');
        }
        data[..3].copy_from_slice(b"\xef\xbb\xbf");
        assert!(matches!(check(&data, data.len()), SegmentResult::Decode));
    }

    #[cfg(unix)]
    #[test]
    fn prefetched_file_preserves_medium_file_tail_and_bom() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("medium");
        for size in [2 * BULK_CAPACITY, 1024 * 1024, 2 * 1024 * 1024]
            .into_iter()
            .flat_map(|n| [n - 1, n, n + 1])
        {
            for bom in [false, true] {
                let mut data = vec![b'a'; size];
                if bom {
                    data[..3].copy_from_slice(b"\xef\xbb\xbf");
                }
                data[BULK_CAPACITY + BOM_PROBE] = 0;
                std::fs::write(&path, &data).unwrap();
                let mut input = SearchInput::AutoFile(File::open(&path).unwrap(), size as u64);
                let scan = DynamicScan(|reader: &mut dyn BufRead| {
                    assert!(!reader.fill_buf()?.is_empty());
                    let mut writer = std::fs::OpenOptions::new().append(true).open(&path)?;
                    std::io::Write::write_all(&mut writer, b"end\n")?;
                    let mut actual = Vec::new();
                    reader.read_to_end(&mut actual)?;
                    Ok(actual)
                });
                let actual = with_cli_reader(&mut input, None, None, true, scan).unwrap();
                data.extend_from_slice(b"end\n");
                assert!(actual == &data[if bom { 3 } else { 0 }..], "{size} {bom}");
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn whole_file_probe_checks_live_eof_and_includes_partial_tail() {
        use std::io::Write;
        struct Probe<'a> {
            expected: &'a [u8],
            append: Option<&'a Path>,
        }
        impl CliScan<Vec<u8>> for Probe<'_> {
            fn file_probe_limit(&self) -> usize {
                BULK_CAPACITY
            }

            fn complete_miss(&self, prefix: &[u8]) -> Option<Vec<u8>> {
                assert!(prefix == self.expected);
                if let Some(path) = self.append {
                    std::fs::OpenOptions::new()
                        .append(true)
                        .open(path)
                        .unwrap()
                        .write_all(b"hit\n")
                        .unwrap();
                }
                Some(Vec::new())
            }

            fn scan(self, mut reader: impl BufRead) -> io::Result<Vec<u8>> {
                let mut bytes = Vec::new();
                reader.read_to_end(&mut bytes)?;
                Ok(bytes)
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("source");
        for n in [17, BUFFER_CAPACITY + BOM_PROBE + 1, 2 * BUFFER_CAPACITY + 19, BULK_CAPACITY] {
            let mut data = vec![b'a'; n];
            std::fs::write(&path, &data).unwrap();
            let run = |probe| {
                let hint = if n == 17 { 0 } else { n as u64 };
                let mut input = SearchInput::AutoFile(File::open(&path).unwrap(), hint);
                with_cli_reader(&mut input, None, None, false, probe).unwrap()
            };
            let miss: Vec<u8> = run(Probe { expected: &data, append: None });
            assert!(miss.is_empty());
            let matches = run(Probe { expected: &data, append: Some(&path) });
            data.extend_from_slice(b"hit\n");
            assert!(matches == data);
        }
    }

    #[cfg(unix)]
    #[test]
    fn prefetched_file_preserves_bulk_windows_and_live_tail() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bulk");
        let mut large = vec![0; BULK_CAPACITY + BOM_PROBE];
        let mut small = vec![0; BUFFER_CAPACITY + BOM_PROBE];
        for nul in [0, 3, BUFFER_CAPACITY + 2, BUFFER_CAPACITY + 3, BULK_CAPACITY + 4] {
            let mut data = vec![b'x'; 2 * BULK_CAPACITY + 79];
            data[nul] = 0;
            std::fs::write(&path, &data).unwrap();
            let file = File::open(&path).unwrap();
            let mut a = AutoFileReader::new(&file, &mut small, true).unwrap();
            let mut b = AutoFileReader::new(&file, &mut large, true).unwrap();
            assert_eq!(b.prefetched, BULK_CAPACITY + BOM_PROBE);
            loop {
                let chunk = a.fill_buf().unwrap();
                assert_eq!(chunk, b.fill_buf().unwrap());
                if chunk.is_empty() {
                    break;
                }
                let n = chunk.len().min(13001);
                a.consume(n);
                b.consume(n);
            }
        }
        // The first bulk read sees four bytes of the next window.
        // They must be read again alongside bytes appended afterwards.
        let first = BUFFER_CAPACITY + BOM_PROBE;
        std::fs::write(&path, vec![b'a'; first + 4]).unwrap();
        let file = File::open(&path).unwrap();
        let mut reader = AutoFileReader::new(&file, &mut large, true).unwrap();
        reader.consume(first);
        std::fs::OpenOptions::new().append(true).open(&path).unwrap().write_all(b"new\0").unwrap();
        assert_eq!(reader.fill_buf().unwrap(), b"aaaanew\0");
        reader.consume(8);
        assert!(reader.fill_buf().unwrap().is_empty());

        // A later overwrite of the physical overlap must not be replayed.
        let first = BULK_CAPACITY + BOM_PROBE;
        std::fs::write(&path, vec![b'a'; first + 4]).unwrap();
        let file = File::open(&path).unwrap();
        let mut reader = AutoFileReader::new(&file, &mut large, true).unwrap();
        let mut consumed = 0;
        while consumed < first {
            let n = reader.fill_buf().unwrap().len();
            assert!(n > 0);
            reader.consume(n);
            consumed += n;
        }
        assert_eq!(consumed, first);
        let mut writer = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        writer.seek(std::io::SeekFrom::Start(BULK_CAPACITY as u64)).unwrap();
        writer.write_all(b"bad").unwrap();
        std::fs::OpenOptions::new().append(true).open(&path).unwrap().write_all(b"new\0").unwrap();
        assert_eq!(reader.fill_buf().unwrap(), b"aaaanew\0");
        reader.consume(8);
        assert!(reader.fill_buf().unwrap().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn prefetched_file_preserves_probe_and_follows_appends() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("source");
        let mut buffer = vec![0; BUFFER_CAPACITY + BOM_PROBE];
        for bytes in [&b""[..], &b"ab"[..], &b"\xef\xbb\xbfdata"[..]] {
            std::fs::write(&path, bytes).unwrap();
            let mut file = File::open(&path).unwrap();
            let opened = AutoFileReader::new(&file, &mut buffer, true);
            assert_eq!(opened.is_some(), bytes.is_empty());
            assert_eq!(file.stream_position().unwrap(), 0);
        }

        std::fs::write(&path, b"x\na\0b\n").unwrap();
        let file = File::open(&path).unwrap();
        let mut reader = AutoFileReader::new(&file, &mut buffer, false).unwrap();
        assert_eq!(reader.fill_buf().unwrap(), b"x\na");
        reader.consume(BOM_PROBE);
        assert_eq!(reader.fill_buf().unwrap(), b"\0b\n");
        reader.consume(3);
        assert!(reader.fill_buf().unwrap().is_empty());

        std::fs::write(&path, b"abc\0b\n").unwrap();
        let file = File::open(&path).unwrap();
        let mut implicit = AutoFileReader::new(&file, &mut buffer, false).unwrap();
        assert_eq!(implicit.fill_buf().unwrap(), b"abc\0b\n");
        let mut converting = AutoFileReader::new(&file, &mut buffer, true).unwrap();
        assert_eq!(converting.fill_buf().unwrap(), b"abc");

        let first = vec![b'a'; BUFFER_CAPACITY + BOM_PROBE];
        std::fs::write(&path, &first).unwrap();
        let file = File::open(&path).unwrap();
        let mut reader = AutoFileReader::new(&file, &mut buffer, true).unwrap();
        let mut append = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
        std::io::Write::write_all(&mut append, b"end\n").unwrap();
        assert_eq!(reader.fill_buf().unwrap(), first);
        reader.consume(first.len());
        assert_eq!(reader.fill_buf().unwrap(), b"end\n");
        reader.consume(4);
        assert!(reader.fill_buf().unwrap().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn sequential_listing_reads_growth_and_decodes_from_start() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        std::fs::write(&path, b"initial\n").unwrap();

        let scan = DynamicScan(|reader: &mut dyn BufRead| {
            let bytes = reader.fill_buf()?;
            assert_eq!(bytes, b"initial\n");
            let consumed = bytes.len();
            reader.consume(consumed);
            let mut writer = std::fs::OpenOptions::new().append(true).open(&path)?;
            std::io::Write::write_all(&mut writer, b"appended\n")?;
            let mut tail = Vec::new();
            reader.read_to_end(&mut tail)?;
            assert_eq!(tail, b"appended\n");
            Ok(())
        });
        scan_regular_file(File::open(&path).unwrap(), scan).unwrap();

        for (raw, expected) in [
            (&b"x"[..], &b"x"[..]),
            (&b"\xff\xfex\x00\n\x00"[..], &b"x\n"[..]),
            (&b"\xef\xbb\xbfx\n"[..], &b"x\n"[..]),
        ] {
            std::fs::write(&path, raw).unwrap();
            let read = DynamicScan(|reader: &mut dyn BufRead| {
                let mut bytes = Vec::new();
                reader.read_to_end(&mut bytes)?;
                Ok(bytes)
            });
            assert_eq!(scan_regular_file(File::open(&path).unwrap(), read).unwrap(), expected);
        }
    }

    #[cfg(unix)]
    #[test]
    fn reused_cli_buffers_align_both_windows() {
        let mut buffers = CliBuffers { scan_output: Vec::new(), decoder_input: Vec::new() };
        let ordinary = BUFFER_CAPACITY + BOM_PROBE;
        let bulk = BULK_CAPACITY + BOM_PROBE;
        assert_eq!(buffers.window(ordinary).0.len(), ordinary);
        assert_eq!(buffers.directory_window().0.as_ptr().align_offset(64), 0);
        assert_eq!(buffers.scan_output.len(), ordinary + 63);
        assert_eq!(buffers.directory_window().0.len(), ordinary);
        let (window, _) = buffers.window(bulk);
        assert_eq!(window.len(), bulk);
        let ptr = window.as_ptr();
        assert_eq!(ptr.align_offset(4096), 0);
        assert_eq!(buffers.window(ordinary).0.len(), ordinary);
        assert_eq!(buffers.directory_window().0.as_ptr().align_offset(64), 0);
        assert_eq!(buffers.window(bulk).0.as_ptr(), ptr);
    }

    #[test]
    fn reused_cli_buffers_match_decoder_chunks_across_inputs() {
        fn chunks(input: &mut dyn BufRead) -> io::Result<Vec<Vec<u8>>> {
            let mut chunks = Vec::new();
            loop {
                let bytes = input.fill_buf()?;
                if bytes.is_empty() {
                    return Ok(chunks);
                }
                let length = bytes.len();
                chunks.push(bytes.to_vec());
                input.consume(length);
            }
        }

        let mut utf16 = vec![0xff, 0xfe];
        utf16.extend("café\n".repeat(26_000).encode_utf16().flat_map(u16::to_le_bytes));
        let plain = b"ordinary\n".repeat(12_000);
        for (bytes, encoding) in [
            (utf16.as_slice(), None),
            (b"a\0b", None),
            (plain.as_slice(), Some("none")),
            (b"caf\xe9", Some("windows-1252")),
            (b"", None),
        ] {
            let expected = chunks(&mut reader(bytes, encoding).unwrap()).unwrap();
            assert_eq!(
                with_cli_reader(
                    &mut SearchInput::Plain(Box::new(bytes)),
                    encoding,
                    None,
                    true,
                    DynamicScan(chunks)
                )
                .unwrap(),
                expected
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn bounded_native_gzip_validates_single_member_before_reuse() {
        use std::io::Write;

        let mut state = None;
        let mut out = Vec::new();
        let mut direct = |data: &[u8]| {
            out.clear();
            decode_gzip_member(data, &mut state, &mut out, 65536).then(|| out.clone())
        };
        for n in [0, 1, 257, 32768, 65536] {
            let text: Vec<u8> = (0..n).map(|i| (i % 251) as u8).collect();
            let mut encoder = flate2::write::GzEncoder::new(Vec::new(), Default::default());
            encoder.write_all(&text).unwrap();
            let data = encoder.finish().unwrap();
            for i in [0, 2, 3, data.len() - 8, data.len() - 4, data.len() - 1] {
                let mut bad = data.clone();
                bad[i] ^= 1;
                assert!(direct(&bad).is_none());
            }
            let mut invalid = data.clone();
            invalid[10] |= 6; // Reserved DEFLATE block type.
            assert!(direct(&invalid).is_none());
            assert_eq!(direct(&data).as_ref(), Some(&text));
            assert!(direct(&[data.as_slice(), &data].concat()).is_none());
            assert!(direct(&data[..data.len() - 1]).is_none());
            let mut extra = data.clone();
            extra.insert(data.len() - 8, 0);
            assert!(direct(&extra).is_none());
            assert_eq!(direct(&data), Some(text));
        }
    }

    #[cfg(unix)]
    #[test]
    fn bounded_native_gzip_rewinds_streams_that_need_the_helper() {
        use std::io::Write;

        let compression = NativeCompression::new(true);
        compression.gzip.set(true).unwrap();
        let fixture = tempfile::tempdir().unwrap();
        let path = fixture.path().join("member.gz");
        let encode = |data: &[u8]| {
            let mut writer = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
            writer.write_all(data).unwrap();
            writer.finish().unwrap()
        };
        let mut named = flate2::GzBuilder::new()
            .filename("sample.txt")
            .write(Vec::new(), flate2::Compression::fast());
        named.write_all(b"named member").unwrap();
        let encoded = named.finish().unwrap();
        std::fs::write(&path, &encoded).unwrap();
        let file = File::open(&path).unwrap();
        assert_eq!(
            compression.decode(&CODECS[0], &file, encoded.len() as u64).unwrap(),
            Some(b"named member".to_vec())
        );

        let mut parts = encode(b"first\n");
        parts.extend_from_slice(&encode(b"second\n"));
        std::fs::write(&path, &parts).unwrap();
        let file = File::open(&path).unwrap();
        assert_eq!(
            compression.decode(&CODECS[0], &file, parts.len() as u64).unwrap(),
            Some(b"first\nsecond\n".to_vec())
        );

        for encoded in [
            parts[..parts.len() - 3].to_vec(),
            encode(b"binary\0bytes"),
            encode(&vec![b'x'; 1024 * 1024 + 1]),
        ] {
            std::fs::write(&path, &encoded).unwrap();
            let mut file = File::open(&path).unwrap();
            assert!(compression.decode(&CODECS[0], &file, encoded.len() as u64).unwrap().is_none());
            assert_eq!(file.stream_position().unwrap(), 0);
        }
    }

    #[cfg(unix)]
    #[test]
    fn verified_text_requires_unchanged_decoded_bytes() {
        let source =
            |bytes: &[u8]| SearchInput::Decoded(DecodedFile(io::Cursor::new(bytes.to_vec())));
        let text = source(b"read me");
        assert_eq!(text.verified_text(None, None), Some(&b"read me"[..]));
        assert!(text.verified_text(Some("auto"), None).is_some());
        assert!(text.verified_text(Some("utf-16le"), None).is_none());
        assert!(text.verified_text(None, Some(4)).is_none());
        assert!(source(b"\xff\xfeab").verified_text(None, None).is_none());
        assert!(source(b"\xef\xbb\xbfabc").verified_text(None, None).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn single_block_requires_an_exact_frame_boundary() {
        for checksum in [false, true] {
            let mut encoder = zstd::stream::Encoder::new(Vec::new(), 1).unwrap();
            encoder.include_checksum(checksum).unwrap();
            std::io::Write::write_all(&mut encoder, &b"example".repeat(4096)).unwrap();
            let frame = encoder.finish().unwrap();
            assert!(single_stream_block(&frame));
            for end in 0..frame.len() {
                assert!(!single_stream_block(&frame[..end]));
            }
            let pair = [frame.as_slice(), frame.as_slice()].concat();
            assert!(!single_stream_block(&pair));
            assert!(zstd_output_plan(&pair, 65536).unwrap().unknown);
            let mut invalid = frame.clone();
            invalid[5] = 0x61;
            assert!(zstd_output_plan(&invalid, 65536).is_none());
            invalid[5] = frame[5];
            invalid[6] &= !1;
            assert!(!single_stream_block(&invalid));
        }
    }

    #[cfg(unix)]
    #[test]
    fn reusable_native_zstd_resets_after_invalid_and_concatenated_frames() {
        let compression = NativeCompression::new(true);
        compression.zstd.set(true).unwrap();
        let codec = CODECS.iter().find(|codec| codec.program == "zstd").unwrap();
        let fixture = tempfile::tempdir().unwrap();
        let path = fixture.path().join("source.zst");
        let empty = zstd::bulk::compress(b"", 1).unwrap();
        let first = zstd::stream::encode_all(&b"first\n"[..], 1).unwrap();
        let second = zstd::stream::encode_all(&b"second\n"[..], 1).unwrap();
        let binary = zstd::stream::encode_all(&b"binary\0text"[..], 1).unwrap();
        let oversized = zstd::stream::encode_all(&vec![b'a'; 1024 * 1024 + 1][..], 1).unwrap();
        let parts = [first.as_slice(), second.as_slice()].concat();
        // A tiny non-single-segment frame that declares a 256 MiB window.
        let wide = [
            0x28, 0xb5, 0x2f, 0xfd, 0x00, 0x90, 0x31, 0x00, 0x00, b'T', b'O', b'K', b'E', b'N',
            b'\n',
        ];
        let trailing_wide = [first.as_slice(), wide.as_slice()].concat();

        let mut state = 17u32;
        let medium: Vec<u8> = (0..96 * 1024)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                (state % 255 + 1) as u8
            })
            .collect();
        let encoded_medium = zstd::stream::encode_all(medium.as_slice(), 1).unwrap();
        assert!(encoded_medium.len() > 8 * 1024);
        let sized = zstd::bulk::compress(&medium, 1).unwrap();
        let pair = [sized.as_slice(), sized.as_slice()].concat();
        let both = [medium.as_slice(), medium.as_slice()].concat();
        let plan = zstd_output_plan(&pair, both.len()).unwrap();
        assert_eq!(plan.initial, both.len());
        assert!(!plan.unknown);
        assert!(zstd_output_plan(&pair, both.len() - 1).is_none());
        let mixed = [sized.as_slice(), first.as_slice()].concat();
        let mix = [medium.as_slice(), b"first\n"].concat();
        assert!(zstd_output_plan(&mixed, mix.len()).unwrap().unknown);
        assert!(zstd_output_plan(&trailing_wide, usize::MAX).is_none());

        // Exercise the unknown-size retry before a larger decoded file
        // can leave behind enough capacity to hide it.
        DECOMPRESSED_OUTPUT.with(|scratch| scratch.set(Vec::new()));
        assert!(zstd_output_plan(&encoded_medium, medium.len()).unwrap().initial < medium.len());
        for (encoded, expected) in [
            (encoded_medium.as_slice(), Some(medium.as_slice())),
            (empty.as_slice(), Some(&b""[..])),
            (pair.as_slice(), Some(both.as_slice())),
            (mixed.as_slice(), Some(mix.as_slice())),
            (parts.as_slice(), Some(&b"first\nsecond\n"[..])),
            (&parts[..parts.len() - 1], None),
            (binary.as_slice(), None),
            (oversized.as_slice(), None),
            (wide.as_slice(), None),
            (trailing_wide.as_slice(), None),
            (second.as_slice(), Some(&b"second\n"[..])),
        ] {
            std::fs::write(&path, encoded).unwrap();
            let mut file = File::open(&path).unwrap();
            let decoded = compression.decode(codec, &file, encoded.len() as u64).unwrap();
            assert_eq!(decoded.as_deref(), expected);
            assert_eq!(file.stream_position().unwrap(), 0);
            if let Some(decoded) = decoded {
                release_decompressed(decoded);
            }
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn compression_magic_fallback_uses_buffered_binary_handling() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("ordinary");
        let bytes = b"before\0match\n";
        std::fs::write(&path, bytes).unwrap();

        for compressed in [false, true] {
            let inputs = SearchInputs::new(None, &[], compressed, true, true, None).unwrap();
            let (mut input, preserve_layout) = inputs.open(&path, false).unwrap();
            assert_eq!(preserve_layout, !compressed);
            let mut output = Vec::new();
            input.read_to_end(&mut output).unwrap();
            assert_eq!(output, bytes);
        }
    }

    #[test]
    fn binary_records_preserve_or_replace_nuls_at_the_same_byte_offset() {
        let input = b"FIND\nbinary\0FIND\n";
        for (mode, expected) in [
            (BinaryRecords::PreserveNul, &input[..]),
            (BinaryRecords::SplitAtNul, &b"FIND\nbinary\nFIND\n"[..]),
        ] {
            let offset = Cell::new(None);
            let mut output = Vec::new();
            BinaryReader::new(BufReader::with_capacity(3, &input[..]), mode, &offset)
                .read_to_end(&mut output)
                .unwrap();
            assert_eq!(expected, output);
            assert_eq!(Some(11), offset.get());
        }
    }
}
