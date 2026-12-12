use crate::runtime_limits::{read_regular_file_bounded, BoundedWriter, MAX_FILE_IO_BYTES};
use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};

const LOCK_NAME: &str = ".kujo-kv.lock";

pub(super) fn get(path: &Path, key: &str) -> Result<Option<String>, String> {
    let store = Store::open(path, false)?;
    Ok(store.read()?.remove(key))
}

pub(super) fn set(path: &Path, key: &str, value: &str) -> Result<bool, String> {
    let store = Store::open(path, true)?;
    let _lock = store.lock().map_err(|error| store.error("lock", error))?;
    let mut entries = store.read()?;
    entries.insert(key.to_owned(), value.to_owned());
    store.write(&entries).map_err(|error| store.error("write", error))?;
    Ok(true)
}

struct Store {
    path: PathBuf,
}

impl Store {
    fn open(path: &Path, create_parent: bool) -> Result<Self, String> {
        let resolved = (|| -> io::Result<PathBuf> {
            match path.canonicalize() {
                Ok(path) => Ok(path),
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    // A missing store starts empty. An existing, broken link is
                    // an error so it cannot be replaced with a different store.
                    match fs::symlink_metadata(path) {
                        Err(error) if error.kind() == ErrorKind::NotFound => {}
                        Err(error) => return Err(error),
                        Ok(_) => return Err(error),
                    }
                    let parent = path
                        .parent()
                        .filter(|parent| !parent.as_os_str().is_empty())
                        .unwrap_or_else(|| Path::new("."));
                    if create_parent {
                        fs::create_dir_all(parent)?;
                    }
                    let name =
                        path.file_name().ok_or_else(|| io::Error::other("missing filename"))?;
                    Ok(parent.join(name))
                }
                Err(error) => Err(error),
            }
        })()
        .map_err(|error| format!("Failed to resolve kv store '{}': {error}", path.display()))?;
        if resolved.file_name().is_none_or(|name| name.eq_ignore_ascii_case(LOCK_NAME)) {
            return Err(format!("Invalid kv store path '{}'", path.display()));
        }
        Ok(Self { path: resolved })
    }

    fn lock(&self) -> io::Result<File> {
        let directory =
            cap_std::fs::Dir::open_ambient_dir(self.directory(), cap_std::ambient_authority())?;
        let mut options = cap_std::fs::OpenOptions::new();
        options.read(true).write(true).create(true).follow(FollowSymlinks::No).nonblock(true);
        let file = directory.open_with(LOCK_NAME, &options)?.into_std();
        if !file.metadata()?.is_file() {
            return Err(io::Error::other("kv lock must be a regular file"));
        }
        fs2::FileExt::lock_exclusive(&file)?;
        Ok(file)
    }

    fn read(&self) -> Result<BTreeMap<String, String>, String> {
        let bytes = match read_regular_file_bounded(&self.path, MAX_FILE_IO_BYTES) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                return Err(self.error("read", format!("exceeds {MAX_FILE_IO_BYTES} bytes")))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(error) => return Err(self.error("read", error)),
        };
        let text = std::str::from_utf8(&bytes).map_err(|error| self.error("read", error))?;
        if text.trim().is_empty() {
            return Ok(BTreeMap::new());
        }
        serde_json::from_str(text).map_err(|error| self.error("parse", error))
    }

    fn write(&self, entries: &BTreeMap<String, String>) -> io::Result<()> {
        let mut options = cap_std::fs::OpenOptions::new();
        options.write(true).follow(FollowSymlinks::No).nonblock(true);
        let existing = match cap_std::fs::File::open_ambient_with(
            &self.path,
            &options,
            cap_std::ambient_authority(),
        ) {
            Ok(file) => {
                let metadata = file.into_std().metadata()?;
                if !metadata.is_file() {
                    return Err(io::Error::other("kv store must be a regular file"));
                }
                Some(metadata.permissions())
            }
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        let mut staged =
            tempfile::Builder::new().prefix(".kujo-kv-").tempfile_in(self.directory())?;
        {
            let mut buffer = BufWriter::new(staged.as_file_mut());
            let writer = BoundedWriter::new(&mut buffer, MAX_FILE_IO_BYTES as u64);
            serde_json::to_writer_pretty(writer, entries).map_err(io::Error::other)?;
            buffer.flush()?;
        }
        if let Some(permissions) = existing {
            staged.as_file().set_permissions(permissions)?;
        }
        staged.as_file().sync_all()?;
        staged.persist(&self.path).map_err(|error| error.error)?;
        Ok(())
    }

    fn directory(&self) -> &Path {
        self.path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
    }

    fn error(&self, action: &str, error: impl std::fmt::Display) -> String {
        format!("Failed to {action} kv store '{}': {error}", self.path.display())
    }
}

#[cfg(test)]
mod tests {
    use super::{get, set};
    use crate::runtime_limits::MAX_FILE_IO_BYTES;
    use std::fs;
    use std::sync::Barrier;

    #[test]
    fn concurrent_transactions_preserve_all_keys_and_valid_snapshots() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store.json");
        assert_eq!(get(&path, "missing").unwrap(), None);
        let start = Barrier::new(9);
        std::thread::scope(|scope| {
            for writer in 0..8 {
                let path = &path;
                let start = &start;
                scope.spawn(move || {
                    start.wait();
                    for item in 0..10 {
                        let key = format!("{writer}:{item}");
                        assert!(set(path, &key, "value").unwrap());
                        assert_eq!(get(path, &key).unwrap().as_deref(), Some("value"));
                    }
                });
            }
            start.wait();
        });
        let store = super::Store::open(&path, false).unwrap().read().unwrap();
        assert_eq!(store.len(), 80);
        assert!(store.values().all(|value| value == "value"));
    }

    #[test]
    fn rejected_payload_and_invalid_store_leave_existing_bytes_intact() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store.json");
        let original = b"{\"key\":\"original\"}";
        fs::write(&path, original).unwrap();
        let oversized = "x".repeat(MAX_FILE_IO_BYTES);
        assert!(set(&path, "new", &oversized).unwrap_err().contains("output byte limit"));
        assert_eq!(fs::read(&path).unwrap(), original);

        fs::write(&path, &oversized).unwrap();
        assert!(set(&path, "new", "value").is_err());
        assert_eq!(fs::read(&path).unwrap(), oversized.as_bytes());
    }
}
