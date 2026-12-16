//! Streaming Linux traversal for the rule-free serial search experiment.
use std::io;
use std::mem::MaybeUninit;
use std::ops::ControlFlow;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use rustix::fs::{fstat, openat, FileType, Mode, OFlags, RawDir, Stat, CWD};

use super::input::termination_status;
use super::walk::{walk, SearchFile, WalkDiagnostic, WalkOptions};

type Visit = ControlFlow<()>;

pub(super) fn visit(
    file: &mut SearchFile,
    options: &WalkOptions,
    mut callback: impl FnMut(Result<&SearchFile, WalkDiagnostic>) -> io::Result<Visit>,
) -> io::Result<()> {
    std::env::current_dir()
        .map_err(|error| io::Error::other(format!("cannot get current directory: {error}")))?;
    let stdout = fstat(io::stdout())
        .ok()
        .filter(|stat| FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile);
    let _ = descend(file, options, stdout.as_ref(), 0, &mut callback)?;
    Ok(())
}

fn descend(
    file: &mut SearchFile,
    options: &WalkOptions,
    stdout: Option<&Stat>,
    depth: usize,
    callback: &mut impl FnMut(Result<&SearchFile, WalkDiagnostic>) -> io::Result<Visit>,
) -> io::Result<Visit> {
    if depth == 16 {
        // Bound both descriptor and directory-buffer usage. Hand deeper trees
        // back to the walker with its existing open-descriptor policy.
        for entry in walk(std::slice::from_ref(&file.path), options).map_err(io::Error::other)? {
            if termination_status().is_some() {
                return Ok(ControlFlow::Break(()));
            }
            let state = match entry {
                Ok(entry) => callback(Ok(&entry))?,
                Err(error) => callback(Err(error))?,
            };
            if state.is_break() {
                return Ok(state);
            }
        }
        return Ok(ControlFlow::Continue(()));
    }
    let descriptor = match openat(
        CWD,
        file.path.as_path(),
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    ) {
        Ok(descriptor) => descriptor,
        Err(error) => return callback(Err(directory_error(&file.path, error.into()))),
    };
    let mut buffer = [MaybeUninit::uninit(); 4096];
    let mut directory = RawDir::new(&descriptor, &mut buffer);
    while let Some(entry) = directory.next() {
        if termination_status().is_some() {
            return Ok(ControlFlow::Break(()));
        }
        let entry = match entry {
            Ok(entry) => entry,
            Err(rustix::io::Errno::INTR) => continue,
            Err(error) => return callback(Err(directory_error(&file.path, error.into()))),
        };
        let name = entry.file_name().to_bytes();
        if name == b"." || name == b".." || (!options.hidden && name.starts_with(b".")) {
            continue;
        }
        let kind = entry.file_type();
        if !matches!(kind, FileType::Directory | FileType::RegularFile | FileType::Unknown) {
            continue;
        }
        let parent_len = file.path.as_os_str().len();
        file.path.push(std::ffi::OsStr::from_bytes(name));
        let state = match kind {
            FileType::Directory => descend(file, options, stdout, depth + 1, callback),
            FileType::RegularFile => visit_file(file, stdout, entry.ino(), callback),
            FileType::Unknown => match std::fs::symlink_metadata(&file.path) {
                Ok(metadata) if metadata.is_dir() => {
                    descend(file, options, stdout, depth + 1, callback)
                }
                Ok(metadata) if metadata.is_file() => {
                    visit_file(file, stdout, metadata.ino(), callback)
                }
                Ok(_) => Ok(ControlFlow::Continue(())),
                Err(error) => callback(Err(directory_error(&file.path, error))),
            },
            _ => unreachable!(),
        };
        // PathBuf::pop normalizes trailing separators and dot components.
        // Keep the exact root spelling for every sibling and reuse storage.
        let mut bytes = std::mem::take(&mut file.path).into_os_string().into_vec();
        bytes.truncate(parent_len);
        file.path = std::ffi::OsString::from_vec(bytes).into();
        let state = state?;
        if state.is_break() {
            return Ok(state);
        }
    }
    Ok(ControlFlow::Continue(()))
}

fn visit_file(
    file: &SearchFile,
    stdout: Option<&Stat>,
    inode: u64,
    callback: &mut impl FnMut(Result<&SearchFile, WalkDiagnostic>) -> io::Result<Visit>,
) -> io::Result<Visit> {
    if let Some(stdout) = stdout.filter(|stat| stat.st_ino == inode) {
        match std::fs::metadata(&file.path) {
            Ok(info) if info.ino() == inode && info.dev() == stdout.st_dev => {
                return Ok(ControlFlow::Continue(()));
            }
            Ok(_) => {}
            Err(error) => {
                return callback(Err(WalkDiagnostic {
                    message: format!("{}: {error}", file.path.display()),
                    ignore: false,
                }));
            }
        }
    }
    // The ordinary scanner opens the full pathname and validates the resulting
    // file descriptor. The raw traversal supplies no authorization or file-type hint.
    callback(Ok(file))
}

fn directory_error(path: &Path, error: io::Error) -> WalkDiagnostic {
    WalkDiagnostic {
        message: format!(
            "{}: IO error for operation on {}: {error}",
            path.display(),
            path.display()
        ),
        ignore: false,
    }
}

#[cfg(test)]
#[test]
fn preserve_root_spelling_across_siblings() {
    let tmp = tempfile::tempdir().unwrap();
    for name in ["first", "second", "third"] {
        std::fs::write(tmp.path().join(name), b"content").unwrap();
    }
    let root = tmp.path().join(".//");
    let mut file = SearchFile { path: root.clone(), explicit: false, stdin: false };
    let mut seen = 0;
    visit(&mut file, &WalkOptions::default(), |entry| {
        let path = &entry.unwrap().path;
        assert!(path.as_os_str().as_bytes().starts_with(root.as_os_str().as_bytes()));
        seen += 1;
        Ok(ControlFlow::Continue(()))
    })
    .unwrap();
    assert_eq!(seen, 3);
    assert_eq!(file.path.as_os_str(), root.as_os_str());
}
