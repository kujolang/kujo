//! Windows NT handle-relative publication. Every component is resolved by the
//! kernel relative to a directory handle, including the destination of a rename.

use cap_std::{ambient_authority, fs::Dir};
use fs_at::os::windows::{FileExt, OpenOptionsExt};
use fs_at::OpenOptions;
use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::os::windows::{ffi::OsStrExt, fs::MetadataExt, io::AsRawHandle};
use windows_sys::{
    Wdk::Storage::FileSystem::{
        FileRenameInformation, NtSetInformationFile, FILE_DIRECTORY_FILE, FILE_NON_DIRECTORY_FILE,
        FILE_OPEN_REPARSE_POINT, FILE_RENAME_INFORMATION,
    },
    Win32::{
        Foundation::{RtlNtStatusToDosError, GENERIC_WRITE, OBJ_CASE_INSENSITIVE},
        Storage::FileSystem::{
            DELETE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_LIST_DIRECTORY,
            FILE_READ_ATTRIBUTES, FILE_TRAVERSE,
        },
        System::IO::IO_STATUS_BLOCK,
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
    let wide: Vec<u16> = name.encode_wide().collect();
    let length = size_of::<FILE_RENAME_INFORMATION>() + size_of_val(wide.as_slice());
    let mut storage = vec![0usize; length.div_ceil(size_of::<usize>())];
    let info = storage.as_mut_ptr().cast::<FILE_RENAME_INFORMATION>();
    let mut status = IO_STATUS_BLOCK::default();
    // SAFETY: the synchronous operation borrows both handles. The zeroed
    // usize storage is aligned for FILE_RENAME_INFORMATION and includes the
    // entire UTF-16 component after its variable-length FileName offset.
    let result = unsafe {
        (*info).Anonymous.ReplaceIfExists = overwrite;
        (*info).RootDirectory = directory.as_raw_handle();
        (*info).FileNameLength = size_of_val(wide.as_slice()) as u32;
        std::ptr::copy_nonoverlapping(
            wide.as_ptr(),
            std::ptr::addr_of_mut!((*info).FileName).cast::<u16>(),
            wide.len(),
        );
        NtSetInformationFile(
            file.as_raw_handle(),
            &mut status,
            info.cast(),
            length as u32,
            FileRenameInformation,
        )
    };
    if result < 0 {
        // SAFETY: status conversion accepts any NTSTATUS without dereferencing pointers.
        return Err(io::Error::from_raw_os_error(unsafe { RtlNtStatusToDosError(result) } as i32));
    }
    Ok(())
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
        for fail in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let result = root.path().join("result");
            let moved = root.path().join("moved");
            let mut replacement = None;
            let outcome = write(
                root.path().to_str().unwrap(),
                &[OsStr::new("result")],
                false,
                |stage| {
                    if stage == "before_publish" {
                        let temporary =
                            fs::read_dir(root.path()).unwrap().next().unwrap().unwrap().path();
                        fs::rename(&temporary, &moved).unwrap();
                        fs::write(&temporary, b"replacement").unwrap();
                        replacement = Some(temporary);
                        if fail {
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
