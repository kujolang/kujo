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
