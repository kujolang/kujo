// File: src/runtime_limits.rs
//
// Centralized default resource limits for parser/runtime/native operations.

pub const DEFAULT_MAX_SOURCE_BYTES: usize = 1_048_576;
pub const DEFAULT_MAX_STRING_LITERAL_LENGTH: usize = 8_192;
pub const DEFAULT_MAX_COLLECTION_LITERAL_ITEMS: usize = 4_096;

pub const DEFAULT_MAX_EXPRESSION_DEPTH: usize = 256;
pub const DEFAULT_MAX_BLOCK_DEPTH: usize = 128;
/// Comparing, printing and dropping a value recurse into it, and a wasm32 stack
/// holds far fewer levels than a native one.
pub const DEFAULT_MAX_VALUE_NESTING_DEPTH: usize =
    if cfg!(target_family = "wasm") { 512 } else { 4096 };
pub const MAX_GENERATED_SEQUENCE_ITEMS: usize = 1_000_000;
pub const MAX_GENERATED_STRING_CHARS: usize = MAX_FILE_IO_BYTES + 1;

/// AST calls recurse on the stack, which cannot grow on wasm32. In Node an
/// unoptimized build overflowed it after 38 nested calls.
pub const DEFAULT_MAX_INTERPRETER_CALL_DEPTH: usize =
    if cfg!(target_family = "wasm") { 32 } else { 256 };
pub const DEFAULT_MAX_VM_CALL_DEPTH: usize = 256;

thread_local! {
    static CALLBACK_BRIDGE_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Separate VMs must not reset the bound on synchronous cross-runtime recursion.
pub(crate) struct CallbackBridgeGuard;

impl CallbackBridgeGuard {
    pub(crate) fn enter() -> Result<Self, String> {
        CALLBACK_BRIDGE_DEPTH.with(|depth| {
            if depth.get() >= 32 {
                return Err("Maximum cross-runtime callback depth exceeded".to_string());
            }
            depth.set(depth.get() + 1);
            Ok(Self)
        })
    }
}

impl Drop for CallbackBridgeGuard {
    fn drop(&mut self) {
        CALLBACK_BRIDGE_DEPTH.with(|depth| depth.set(depth.get() - 1));
    }
}

pub const MAX_FILE_IO_BYTES: usize = 8 * 1024 * 1024;
pub(crate) const MAX_TLS_PEM_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_NETWORK_BODY_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_PARALLEL_HTTP_REQUESTS: usize = 128;
pub const MAX_ROUTED_HTTP_UPLOAD_BYTES: u64 = 64 * 1024 * 1024;

/// Read a regular file, returning no content if it exceeds the byte limit.
/// Check the opened handle and cap the read so growth cannot bypass the limit.
pub(crate) fn read_regular_file_bounded(
    path: &std::path::Path,
    limit: usize,
) -> std::io::Result<Option<Vec<u8>>> {
    let (file, metadata) = crate::path_security::open_regular_file(path)?;
    read_file_bounded(&file, &metadata, limit)
}

pub(crate) fn read_file_bounded(
    file: &std::fs::File,
    metadata: &std::fs::Metadata,
    limit: usize,
) -> std::io::Result<Option<Vec<u8>>> {
    if metadata.len() > limit as u64 {
        return Ok(None);
    }
    // Reserve from the opened handle, but still enforce the limit at read time
    // in case the file grows. Cap speculative allocation for sparse files.
    if metadata.len() == 0 {
        return read_bounded(file, limit);
    }
    read_with_hint(file, limit, (metadata.len() as usize).min(MAX_FILE_IO_BYTES))
}

/// Validate large buffers in blocks without copying the allocation.
/// The public file reader reports a single error for any invalid UTF-8.
pub(crate) fn validated_text(bytes: Vec<u8>) -> Option<String> {
    String::from_utf8(bytes).ok()
}

pub(crate) fn read_bounded(
    reader: impl std::io::Read,
    limit: usize,
) -> std::io::Result<Option<Vec<u8>>> {
    read_with_hint(reader, limit, 0)
}

fn read_with_hint(
    reader: impl std::io::Read,
    limit: usize,
    hint: usize,
) -> std::io::Result<Option<Vec<u8>>> {
    let mut bytes = Vec::with_capacity(hint.saturating_add(usize::from(hint != 0)));
    let mut reader = reader.take((limit as u64).saturating_add(1));
    std::io::Read::read_to_end(&mut reader, &mut bytes)?;
    Ok((bytes.len() <= limit).then_some(bytes))
}

/// Stop a write before it would exceed its byte budget.
pub(crate) struct BoundedWriter<W> {
    inner: W,
    remaining: u64,
}
impl<W> BoundedWriter<W> {
    pub(crate) fn new(inner: W, limit: u64) -> Self {
        Self { inner, remaining: limit }
    }
}

impl<W: std::io::Write> std::io::Write for BoundedWriter<W> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if b.len() as u64 > self.remaining {
            return Err(std::io::Error::other("output byte limit exceeded"));
        }
        let n = self.inner.write(b)?;
        self.remaining -= n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::read_regular_file_bounded;
    use std::fs;

    #[test]
    fn bounded_writer_preserves_the_exact_limit() {
        use std::io::Write;
        let mut output = Vec::new();
        let mut writer = super::BoundedWriter::new(&mut output, 3);
        writer.write_all(b"ab").unwrap();
        assert!(writer.write_all(b"cd").is_err());
        writer.write_all(b"c").unwrap();
        assert!(writer.write_all(b"d").is_err());
        assert_eq!(output, b"abc");
    }

    #[test]
    fn metadata_reads_enforce_the_open_file_type_and_exact_limit() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("metadata");
        fs::write(&file, b"abc").unwrap();
        assert_eq!(read_regular_file_bounded(&file, 3).unwrap().as_deref(), Some(&b"abc"[..]));
        assert!(read_regular_file_bounded(&file, 2).unwrap().is_none());
        assert!(read_regular_file_bounded(root.path(), 3).is_err());
    }
}

#[cfg(test)]
mod read_hint_tests {
    use super::*;

    #[test]
    fn direct_decode_large_utf8_matches_standard_validation() {
        for size in [0, 4095, 4096, 4097, 8191, 65536] {
            let mut bytes = vec![b'a'; size];
            bytes.extend_from_slice("é猫🌱".as_bytes());
            assert_eq!(validated_text(bytes.clone()), String::from_utf8(bytes.clone()).ok());
            for i in [0, size / 2, size, bytes.len() - 1] {
                let mut bad = bytes.clone();
                bad[i] = 0xff;
                assert!(validated_text(bad).is_none());
            }
            bytes.pop();
            assert!(validated_text(bytes).is_none());
        }
    }

    #[test]
    fn direct_decode_read_hint_never_replaces_size_check() {
        for hint in [0, 1, 4, 16] {
            assert_eq!(read_with_hint(&b"1234"[..], 4, hint).unwrap(), Some(b"1234".to_vec()));
            assert_eq!(read_with_hint(&b"12345"[..], 4, hint).unwrap(), None);
        }
        assert_eq!(read_bounded(&b"abc"[..], 2).unwrap(), None);
    }
}
