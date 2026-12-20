//! Atomic same-directory replacement for generated caches and AI cassettes.
//! The caller serializes a complete record before publication. This is a
//! visibility contract, not a crash-durability guarantee.
use std::fs::File;
use std::io;
use std::path::Path;

#[cfg(windows)]
use super::confined_write_windows::PrivateSnapshot as Staging;
#[cfg(not(windows))]
type Staging = tempfile::NamedTempFile;

pub(crate) struct Snapshot<'a> {
    staging: Staging,
    destination: &'a Path,
}

impl<'a> Snapshot<'a> {
    pub(crate) fn new(directory: &Path, destination: &'a Path) -> io::Result<Self> {
        if destination.parent() != Some(directory) || destination.file_name().is_none() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "expected a sibling snapshot"));
        }
        #[cfg(windows)]
        let staging = Staging::new(directory)?;
        #[cfg(not(windows))]
        let staging = tempfile::Builder::new().prefix(".kujo-snapshot-").tempfile_in(directory)?;
        Ok(Self { staging, destination })
    }

    pub(crate) fn file(&mut self) -> &mut File {
        self.staging.as_file_mut()
    }

    pub(crate) fn publish(self) -> io::Result<()> {
        #[cfg(windows)]
        {
            self.staging.publish(self.destination.file_name().expect("snapshot name validated"))
        }
        #[cfg(not(windows))]
        {
            self.staging.persist(self.destination).map(|_| ()).map_err(|e| e.error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::{Read, Write};

    #[test]
    fn readers_keep_complete_versions_through_replacement_and_failure() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("snapshot β.json");
        let mut readers = vec![];
        for i in 1..=8 {
            let mut next = Snapshot::new(root.path(), &path).unwrap();
            next.file().write_all(&vec![i; 1024]).unwrap();
            if i > 1 {
                assert_eq!(fs::read(&path).unwrap(), vec![i - 1; 1024]);
            } else {
                assert!(!path.exists());
            }
            next.publish().unwrap();
            readers.push(File::open(&path).unwrap());
        }
        let mut aborted = Snapshot::new(root.path(), &path).unwrap();
        aborted.file().write_all(b"unfinished").unwrap();
        drop(aborted);
        for (i, mut reader) in readers.into_iter().enumerate() {
            let mut bytes = vec![];
            reader.read_to_end(&mut bytes).unwrap();
            assert_eq!(bytes, vec![i as u8 + 1; 1024]);
        }
        assert_eq!(fs::read(&path).unwrap(), vec![8; 1024]);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
        assert!(Snapshot::new(root.path(), &root.path().join("nested/file")).is_err());
        root.close().unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn readonly_snapshot_is_not_replaced_or_unlinked() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("readonly.json");
        fs::write(&path, b"old").unwrap();
        let original = fs::metadata(&path).unwrap().permissions();
        let mut readonly = original.clone();
        readonly.set_readonly(true);
        fs::set_permissions(&path, readonly).unwrap();
        let mut next = Snapshot::new(root.path(), &path).unwrap();
        next.file().write_all(b"new").unwrap();
        let publication = next.publish();
        fs::set_permissions(&path, original).unwrap();
        assert!(publication.is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }
}
