use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

pub(crate) enum SourceReadError {
    Io(io::Error),
    TooLarge { bytes: usize, lower_bound: bool },
}

pub(crate) fn read_source(path: &Path, limit: usize) -> Result<String, SourceReadError> {
    let file = File::open(path).map_err(SourceReadError::Io)?;
    let known_size = file
        .metadata()
        .ok()
        .filter(|metadata| metadata.is_file())
        .map_or(0, |metadata| usize::try_from(metadata.len()).unwrap_or(usize::MAX));
    if known_size > limit {
        return Err(SourceReadError::TooLarge { bytes: known_size, lower_bound: false });
    }

    let mut bytes = Vec::with_capacity(known_size.saturating_add(usize::from(known_size > 0)));
    file.take((limit as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(SourceReadError::Io)?;
    if bytes.len() > limit {
        return Err(SourceReadError::TooLarge { bytes: bytes.len(), lower_bound: true });
    }
    String::from_utf8(bytes).map_err(|_| {
        SourceReadError::Io(io::Error::new(
            io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        ))
    })
}

pub(crate) fn size_message(bytes: usize, limit: usize, lower_bound: bool) -> String {
    if lower_bound {
        format!("Source size (at least {bytes} bytes) exceeds maximum allowed {limit} bytes")
    } else {
        format!("Source size {bytes} bytes exceeds maximum allowed {limit} bytes")
    }
}
