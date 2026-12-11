use std::cell::Cell;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};

use encoding_rs::Encoding;
use encoding_rs_io::DecodeReaderBytesBuilder;
use ignore::overrides::{Override, OverrideBuilder};

const BUFFER_CAPACITY: usize = 64 * 1024;

/// Buffer a byte stream with BOM detection or an explicitly selected encoding.
pub fn reader(input: impl Read, encoding: Option<&str>) -> Result<impl BufRead, String> {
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
    Ok(BufReader::with_capacity(BUFFER_CAPACITY, builder.build(input)))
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

impl<R: BufRead> BufRead for BinaryReader<'_, R> {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        if self.records == BinaryRecords::AsText {
            return self.inner.fill_buf();
        }
        if self.consumed < self.buffer.len() {
            return Ok(&self.buffer[self.consumed..]);
        }
        self.buffer.clear();
        self.consumed = 0;
        let slice = self.inner.fill_buf()?;
        if self.records == BinaryRecords::PreserveNul && self.offset >= BUFFER_CAPACITY as u64 {
            return Ok(slice);
        }
        let inspected = if self.records == BinaryRecords::PreserveNul {
            &slice[..slice.len().min(BUFFER_CAPACITY - self.offset as usize)]
        } else {
            slice
        };
        let Some(index) = memchr::memchr(0, inspected) else {
            return Ok(slice);
        };
        if self.binary_offset.get().is_none() {
            self.binary_offset.set(Some(self.offset + index as u64));
        }
        if self.records == BinaryRecords::PreserveNul {
            return Ok(slice);
        }
        self.buffer.extend(slice.iter().map(|byte| if *byte == 0 { b'\n' } else { *byte }));
        Ok(&self.buffer)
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
    ) -> io::Result<Self> {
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
            preserve_binary_layout,
            sniff_bom,
        })
    }

    pub(super) fn open(&self, path: &Path) -> io::Result<(Box<dyn Read>, bool)> {
        let (mut file, _) = crate::path_security::open_regular_file(path)?;
        if let Some(program) = &self.preprocessor {
            if !self.pre_globs.matched(path, false).is_ignore() {
                let mut command = Command::new(resolve_program(program)?);
                command.arg(path).stdin(file);
                return Ok((Box::new(ProcessInput::spawn(command, "preprocessor")?), false));
            }
        }
        if self.compressed {
            let named = path.file_name().and_then(|name| {
                CODECS.iter().find(|codec| {
                    codec.suffixes.iter().any(|suffix| name.as_encoded_bytes().ends_with(suffix))
                })
            });
            if let Some(codec) = named {
                if let Some(decoded) = codec.open(&file)? {
                    return Ok((Box::new(decoded), false));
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
                            return Ok((Box::new(decoded), false));
                        }
                    }
                }
            }
            if self.probe_compression_magic || named.is_some_and(Codec::registered) {
                // A decompression reader uses buffered binary handling even
                // when no helper could start or the file is uncompressed.
                return Ok((Box::new(file), false));
            }
        }
        let preserve_binary_layout =
            self.preserve_binary_layout && (!self.sniff_bom || !starts_with_bom(&mut file)?);
        Ok((Box::new(file), preserve_binary_layout))
    }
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
fn resolve_program(program: &OsStr) -> io::Result<std::path::PathBuf> {
    Ok(program.into())
}

#[cfg(windows)]
fn resolve_program(program: &OsStr) -> io::Result<std::path::PathBuf> {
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

/// Stream stdout and reap the direct child on EOF or an abandoned search.
/// Redirect stderr to a file so stderr volume cannot deadlock the stdout pipe.
struct ProcessInput {
    child: Child,
    stdout: Option<ChildStdout>,
    stderr: File,
    kind: &'static str,
}

impl ProcessInput {
    fn spawn(mut command: Command, kind: &'static str) -> io::Result<Self> {
        let stderr = tempfile::tempfile()?;
        let mut child =
            command.stdout(Stdio::piped()).stderr(stderr.try_clone()?).spawn().map_err(
                |error| io::Error::new(error.kind(), format!("{kind} could not start: {error}")),
            )?;
        let stdout = child.stdout.take();
        Ok(Self { child, stdout, stderr, kind })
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
        let count = stdout.read(output)?;
        if count == 0 {
            self.stdout = None;
            let status = self.child.wait()?;
            if !status.success() {
                self.stderr.rewind()?;
                let mut diagnostic = Vec::new();
                (&mut self.stderr).take(16 * 1024).read_to_end(&mut diagnostic)?;
                return Err(io::Error::other(format!(
                    "{} failed ({status}): {}",
                    self.kind,
                    String::from_utf8_lossy(&diagnostic).trim_end(),
                )));
            }
        }
        Ok(count)
    }
}

impl Drop for ProcessInput {
    fn drop(&mut self) {
        self.stdout = None;
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(windows))]
    #[test]
    fn compression_magic_fallback_uses_buffered_binary_handling() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("ordinary");
        let bytes = b"before\0match\n";
        std::fs::write(&path, bytes).unwrap();

        for compressed in [false, true] {
            let inputs = SearchInputs::new(None, &[], compressed, true, true).unwrap();
            let (mut input, preserve_layout) = inputs.open(&path).unwrap();
            assert_eq!(preserve_layout, !compressed);
            let mut output = Vec::new();
            input.read_to_end(&mut output).unwrap();
            assert_eq!(output, bytes);
        }
    }

    #[test]
    fn binary_records_preserve_or_replace_nuls_at_the_same_byte_offset() {
        let input = b"TODO\nbinary\0TODO\n";
        for (mode, expected) in [
            (BinaryRecords::PreserveNul, &input[..]),
            (BinaryRecords::SplitAtNul, &b"TODO\nbinary\nTODO\n"[..]),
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
