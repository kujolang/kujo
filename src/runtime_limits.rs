// File: src/runtime_limits.rs
//
// Centralized default resource limits for parser/runtime/native operations.

pub const DEFAULT_MAX_SOURCE_BYTES: usize = 1_048_576;
pub const DEFAULT_MAX_STRING_LITERAL_LENGTH: usize = 8_192;
pub const DEFAULT_MAX_COLLECTION_LITERAL_ITEMS: usize = 4_096;

pub const DEFAULT_MAX_EXPRESSION_DEPTH: usize = 256;
pub const DEFAULT_MAX_BLOCK_DEPTH: usize = 128;
pub const DEFAULT_MAX_VALUE_NESTING_DEPTH: usize = 4096;
pub const MAX_GENERATED_SEQUENCE_ITEMS: usize = 1_000_000;
pub const MAX_GENERATED_STRING_CHARS: usize = MAX_FILE_IO_BYTES + 1;

pub const DEFAULT_MAX_INTERPRETER_CALL_DEPTH: usize = 256;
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
pub const MAX_NETWORK_BODY_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_PARALLEL_HTTP_REQUESTS: usize = 128;

/// Read a regular file, returning no content if it exceeds the byte limit.
/// Check the opened handle and cap the read so growth cannot bypass the limit.
pub(crate) fn read_regular_file_bounded(
    path: &std::path::Path,
    limit: usize,
) -> std::io::Result<Option<Vec<u8>>> {
    use std::io::Read;

    let (file, metadata) = crate::path_security::open_regular_file(path)?;
    if metadata.len() > limit as u64 {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    file.take((limit as u64).saturating_add(1)).read_to_end(&mut bytes)?;
    Ok((bytes.len() <= limit).then_some(bytes))
}

#[cfg(test)]
mod tests {
    use super::read_regular_file_bounded;
    use std::fs;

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
