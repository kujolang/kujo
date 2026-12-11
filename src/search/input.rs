use std::cell::Cell;
use std::io::{BufRead, BufReader, Read};

use encoding_rs::Encoding;
use encoding_rs_io::DecodeReaderBytesBuilder;

/// Buffer a byte stream with BOM detection or an explicitly selected encoding.
pub fn reader(input: impl Read, encoding: Option<&str>) -> Result<impl BufRead, String> {
    let mut builder = DecodeReaderBytesBuilder::new();
    builder.utf8_passthru(true).strip_bom(true);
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
    Ok(BufReader::with_capacity(64 * 1024, builder.build(input)))
}

pub(super) struct BinaryReader<'a, R> {
    inner: R,
    convert: bool,
    buffer: Vec<u8>,
    consumed: usize,
    offset: u64,
    binary_offset: &'a Cell<Option<u64>>,
}

impl<'a, R> BinaryReader<'a, R> {
    pub(super) fn new(inner: R, convert: bool, binary_offset: &'a Cell<Option<u64>>) -> Self {
        Self { inner, convert, buffer: Vec::new(), consumed: 0, offset: 0, binary_offset }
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
        if !self.convert {
            return self.inner.fill_buf();
        }
        if self.consumed < self.buffer.len() {
            return Ok(&self.buffer[self.consumed..]);
        }
        self.buffer.clear();
        self.consumed = 0;
        let slice = self.inner.fill_buf()?;
        let Some(index) = memchr::memchr(0, slice) else {
            return Ok(slice);
        };
        if self.binary_offset.get().is_none() {
            self.binary_offset.set(Some(self.offset + index as u64));
        }
        self.buffer.extend(slice.iter().map(|byte| if *byte == 0 { b'\n' } else { *byte }));
        Ok(&self.buffer)
    }

    fn consume(&mut self, amount: usize) {
        if self.convert {
            if !self.buffer.is_empty() {
                self.consumed += amount;
            }
            self.offset += amount as u64;
        }
        self.inner.consume(amount);
    }
}
