//! Windows NT handle-relative publication. Every component is resolved by the
//! kernel relative to a directory handle, including the destination of a rename.

#![forbid(unsafe_code)]

use arcforge_platform_fs::{publish_open_file, replace_open_file};
use cap_std::{ambient_authority, fs::Dir};
use fs_at::os::windows::{FileExt, OpenOptionsExt};
use fs_at::OpenOptions;
use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::os::windows::fs::MetadataExt;
use windows_sys::{
    Wdk::Storage::FileSystem::{
        FILE_DIRECTORY_FILE, FILE_NON_DIRECTORY_FILE, FILE_OPEN_REPARSE_POINT,
    },
    Win32::{
        Foundation::{GENERIC_WRITE, OBJ_CASE_INSENSITIVE},
        Storage::FileSystem::{
            DELETE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_LIST_DIRECTORY,
            FILE_READ_ATTRIBUTES, FILE_TRAVERSE,
        },
    },
};

// fs_at supplies synchronous access and SYNCHRONIZE. Explicitly open reparse
// entries themselves so metadata checks never inspect a redirected target.
fn entry_options(access: u32, kind: u32) -> OpenOptions {
    let mut options = OpenOptions::default();
    options
        .desired_access(FILE_READ_ATTRIBUTES | access)
        .object_attributes(OBJ_CASE_INSENSITIVE)
        .create_options(FILE_OPEN_REPARSE_POINT | kind);
    options
}

fn publish(file: &File, directory: &File, name: &OsStr, overwrite: bool) -> io::Result<()> {
    // Preserve object identity even if a concurrent rename has replaced the
    // staging name. The Kujo entry point receives a UTF-8 relative path.
    if overwrite {
        let name = name.to_str().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "expected a UTF-8 filename")
        })?;
        replace_open_file(file, directory, name)
    } else {
        publish_open_file(file, directory, name)
    }
}

pub(super) fn write(
    root: &str,
    components: &[&OsStr],
    overwrite: bool,
    mut hook: impl FnMut(&str),
    write_payload: impl FnOnce(&mut File) -> Result<(), String>,
) -> Result<(), String> {
    let error = |stage: &str, e: io::Error| format!("write_file_atomic_beneath[{stage}]: {e}");
    let mut directory = Dir::open_ambient_dir(root, ambient_authority())
        .map_err(|e| error("root_open_failed", e))?
        .into_std_file();
    for component in &components[..components.len() - 1] {
        let next = entry_options(FILE_LIST_DIRECTORY | FILE_TRAVERSE, FILE_DIRECTORY_FILE)
            .file_attributes(FILE_ATTRIBUTE_DIRECTORY)
            .create(true)
            .open_at(&directory, component)
            .map_err(|e| error("component_rejected", e))?;
        let metadata = next.metadata().map_err(|e| error("component_metadata_failed", e))?;
        if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err("write_file_atomic_beneath[component_rejected]: reparse parent".into());
        }
        directory = next;
    }
    hook("parent_opened");
    let temporary = format!(".kujo-beneath-{}.tmp", uuid::Uuid::new_v4());
    let mut file = entry_options(GENERIC_WRITE | DELETE, FILE_NON_DIRECTORY_FILE)
        .create_new(true)
        .open_at(&directory, &temporary)
        .map_err(|e| error("temporary_create_failed", e))?;
    let result = (|| {
        write_payload(&mut file)?;
        file.sync_all().map_err(|e| error("sync_failed", e))?;
        hook("before_publish");
        let target = components[components.len() - 1];
        match entry_options(0, FILE_NON_DIRECTORY_FILE).open_at(&directory, target) {
            Ok(existing) => {
                let metadata =
                    existing.metadata().map_err(|e| error("target_metadata_failed", e))?;
                if !metadata.is_file()
                    || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
                {
                    return Err(
                        "write_file_atomic_beneath[target_rejected]: not a regular file".into()
                    );
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(error("target_rejected", e)),
        }
        publish(&file, &directory, target, overwrite).map_err(|e| error("publish_failed", e))
    })();
    if let Err(original) = result {
        if let Err((_, cleanup)) = file.delete_by_handle() {
            return Err(format!(
                "write_file_atomic_beneath[cleanup_failed]: {cleanup}; original: {original}"
            ));
        }
        return Err(original);
    }
    Ok(())
}

use bcode_confined_fs::{Dir as SnapshotDir, RenameMode};
use windows_permissions::{
    constants::{SeObjectType::SE_FILE_OBJECT, SecurityInformation},
    wrappers::{
        ConvertSecurityDescriptorToStringSecurityDescriptor as sddl, GetSecurityInfo,
        SetSecurityInfo,
    },
    LocalBox, SecurityDescriptor,
};
use windows_sys::Win32::Storage::FileSystem::{READ_CONTROL, WRITE_DAC};

fn private_policy() -> io::Result<LocalBox<SecurityDescriptor>> {
    "D:P(A;;FA;;;OW)".parse()
}

fn verify_private(file: &File) -> io::Result<()> {
    let actual = GetSecurityInfo(file, SE_FILE_OBJECT, SecurityInformation::Dacl)?;
    verify_policy(&actual)
}

fn verify_policy(actual: &SecurityDescriptor) -> io::Result<()> {
    // Windows may retain the auto-inheritance bookkeeping flag (AI) when
    // protecting an existing DACL. Require P and exactly one explicit owner
    // rights ACE in either case. Never accept inherited or additional ACEs.
    let actual = sddl(actual, SecurityInformation::Dacl)?;
    let expected = private_policy()?;
    if actual == sddl(&expected, SecurityInformation::Dacl)? {
        return Ok(());
    }
    let protected: LocalBox<SecurityDescriptor> = "D:PAI(A;;FA;;;OW)".parse()?;
    if actual == sddl(&protected, SecurityInformation::Dacl)? {
        return Ok(());
    }
    Err(io::Error::new(io::ErrorKind::PermissionDenied, "expected protected owner-only snapshot"))
}

#[test]
fn snapshot_policy_requires_protection_and_exactly_one_owner_grant() {
    for (descriptor, allowed) in [
        ("D:P(A;;FA;;;OW)", true),
        ("D:PAI(A;;FA;;;OW)", true),
        ("D:(A;;FA;;;OW)", false),
        ("D:P(A;;FA;;;OW)(A;;FR;;;WD)", false),
        ("D:P(A;ID;FA;;;OW)", false),
        ("D:P(A;;FA;;;WD)", false),
    ] {
        let policy: LocalBox<SecurityDescriptor> = descriptor.parse().unwrap();
        assert_eq!(verify_policy(&policy).is_ok(), allowed, "{descriptor}");
    }
}

struct RemoveDirectory(File);

impl Drop for RemoveDirectory {
    fn drop(&mut self) {
        let _ = arcforge_platform_fs::remove_open_item(&self.0);
    }
}

// Keep the source name inside a private directory. Both sides of the POSIX
// rename stay relative to open directories, even if their parents move.
pub(super) struct PrivateSnapshot {
    file: Option<File>,
    staging: SnapshotDir,
    _cleanup: RemoveDirectory,
    parent: SnapshotDir,
}

impl PrivateSnapshot {
    pub(super) fn new(directory: &std::path::Path) -> io::Result<Self> {
        let parent = SnapshotDir::open_following_links(directory)?;
        let name = format!(".kujo-snapshot-{}", uuid::Uuid::new_v4());
        let name = OsStr::new(&name);
        parent.create_private_dir(name)?;
        let staging = parent.open_dir(name)?;
        if !staging.is_private()? {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let removal = entry_options(DELETE, FILE_DIRECTORY_FILE).open_at(parent.as_file(), name)?;
        if arcforge_platform_fs::input_file_identity(&removal)?
            != arcforge_platform_fs::input_file_identity(staging.as_file())?
        {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let cleanup = RemoveDirectory(removal);
        let file = entry_options(
            GENERIC_WRITE | DELETE | READ_CONTROL | WRITE_DAC,
            FILE_NON_DIRECTORY_FILE,
        )
        .create_new(true)
        .open_at(staging.as_file(), "snapshot")?;
        let mut next = Self { file: Some(file), staging, _cleanup: cleanup, parent };
        let policy = private_policy()?;
        let acl = policy.dacl().ok_or(io::ErrorKind::PermissionDenied)?;
        SetSecurityInfo(
            next.as_file_mut(),
            SE_FILE_OBJECT,
            SecurityInformation::Dacl | SecurityInformation::ProtectedDacl,
            None,
            None,
            Some(acl),
            None,
        )?;
        verify_private(next.as_file_mut())?;
        Ok(next)
    }

    pub(super) fn as_file_mut(&mut self) -> &mut File {
        self.file.as_mut().expect("unpublished snapshot")
    }

    pub(super) fn publish(mut self, name: &OsStr) -> io::Result<()> {
        self.staging.rename(OsStr::new("snapshot"), &self.parent, name, RenameMode::Replace)?;
        drop(self.file.take());
        Ok(())
    }
}

impl Drop for PrivateSnapshot {
    fn drop(&mut self) {
        if let Some(file) = self.file.take() {
            let _ = file.delete_by_handle();
        }
    }
}

#[test]
fn concurrent_snapshots_retain_private_acl_after_every_round() {
    use std::io::{Read, Write};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("private.json");
    for round in 0u8..4 {
        let barrier = std::sync::Barrier::new(4);
        std::thread::scope(|scope| {
            for writer in 0u8..4 {
                let parent = root.path();
                let barrier = &barrier;
                scope.spawn(move || {
                    // Synchronize before fallible work so an I/O error cannot
                    // strand another writer behind the barrier.
                    barrier.wait();
                    let mut next = PrivateSnapshot::new(parent).unwrap();
                    next.as_file_mut().write_all(&[4 * round + writer; 1024]).unwrap();
                    next.publish(OsStr::new("private.json")).unwrap();
                });
            }
        });
        let mut published = File::open(&path).unwrap();
        verify_private(&published).expect("the published file must retain its protected DACL");
        let mut bytes = Vec::new();
        published.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes.len(), 1024);
        assert_eq!(bytes[0] / 4, round);
        assert!(bytes.iter().all(|&byte| byte == bytes[0]));
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }
    root.close().unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn publication_and_cleanup_follow_the_original_temporary_handle() {
        for (overwrite, collision) in [(false, false), (false, true), (true, true)] {
            let fail = collision && !overwrite;
            let root = tempfile::tempdir().unwrap();
            let result = root.path().join("result");
            let moved = root.path().join("moved");
            let mut replacement = None;
            let outcome = write(
                root.path().to_str().unwrap(),
                &[OsStr::new("result")],
                overwrite,
                |stage| {
                    if stage == "before_publish" {
                        let temporary =
                            fs::read_dir(root.path()).unwrap().next().unwrap().unwrap().path();
                        fs::rename(&temporary, &moved).unwrap();
                        fs::write(&temporary, b"replacement").unwrap();
                        replacement = Some(temporary);
                        if collision {
                            fs::write(&result, b"existing").unwrap();
                        }
                    }
                },
                |file| {
                    use std::io::Write;
                    file.write_all(b"original").map_err(|error| error.to_string())
                },
            );
            assert_eq!(outcome.is_err(), fail);
            assert_eq!(fs::read(result).unwrap(), if fail { b"existing" } else { b"original" });
            assert_eq!(fs::read(replacement.unwrap()).unwrap(), b"replacement");
            assert!(!moved.exists());
        }
    }
}
