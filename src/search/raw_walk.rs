//! Streaming Linux traversal for the rule-free serial search.
use ignore::overrides::Override;
use std::fs::File;
use std::io;
use std::mem::MaybeUninit;
use std::ops::ControlFlow;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::Path;

use rustix::fs::{fstat, openat, FileType, Mode, OFlags, RawDir, Stat, CWD};

use super::input::termination_status;
use super::walk::{prepare_overrides, prepare_walk, SearchFile, WalkDiagnostic, WalkOptions};

type Visit = ControlFlow<()>;
type Entry<'a> = Result<(&'a SearchFile, io::Result<File>), WalkDiagnostic>;

pub(super) fn visit(
    file: &mut SearchFile,
    options: &WalkOptions,
    mut callback: impl FnMut(Entry<'_>) -> io::Result<Visit>,
) -> io::Result<()> {
    let cwd = std::env::current_dir()
        .map_err(|error| io::Error::other(format!("cannot get current directory: {error}")))?;
    let overrides = prepare_overrides(&cwd, options).map_err(io::Error::other)?;
    let stdout = fstat(io::stdout())
        .ok()
        .filter(|stat| FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile);
    let _ = descend(file, options, overrides.as_ref(), stdout.as_ref(), 0, &mut callback)?;
    Ok(())
}

fn descend(
    file: &mut SearchFile,
    options: &WalkOptions,
    overrides: Option<&Override>,
    stdout: Option<&Stat>,
    depth: usize,
    callback: &mut impl FnMut(Entry<'_>) -> io::Result<Visit>,
) -> io::Result<Visit> {
    if depth == 4 {
        // Keep the ordinary ten-directory budget, including live ancestors.
        // A replaced subtree is never treated as an explicit file or link.
        let (builder, diagnostics) =
            prepare_walk(std::slice::from_ref(&file.path), options).map_err(io::Error::other)?;
        for error in diagnostics {
            if callback(Err(error))?.is_break() {
                return Ok(ControlFlow::Break(()));
            }
        }
        for entry in builder.build_descendants(6) {
            if termination_status().is_some() {
                return Ok(ControlFlow::Break(()));
            }
            let state = match entry {
                Ok(entry) if entry.file_type().is_some_and(|kind| kind.is_file()) => {
                    let entry =
                        SearchFile { path: entry.into_path(), explicit: false, stdin: false };
                    visit_file(&entry, stdout, CWD, entry.path.as_path(), callback)?
                }
                Ok(_) => continue,
                Err(error) => callback(Err(WalkDiagnostic::traversal_error(error, false)))?,
            };
            if state.is_break() {
                return Ok(state);
            }
        }
        return Ok(ControlFlow::Continue(()));
    }
    let nofollow = if depth == 0 { OFlags::empty() } else { OFlags::NOFOLLOW };
    let descriptor = match openat(
        CWD,
        file.path.as_path(),
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | nofollow,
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
        if name == b"."
            || name == b".."
            || (overrides.is_none() && !options.hidden && name.starts_with(b"."))
        {
            continue;
        }
        let kind = entry.file_type();
        if !matches!(kind, FileType::Directory | FileType::RegularFile | FileType::Unknown) {
            continue;
        }
        let parent_len = file.path.as_os_str().len();
        file.path.push(std::ffi::OsStr::from_bytes(name));
        let directory = match kind {
            FileType::Directory => Ok(Some(true)),
            FileType::RegularFile => Ok(Some(false)),
            _ => std::fs::symlink_metadata(&file.path)
                .map(|info| (info.is_file() || info.is_dir()).then_some(info.is_dir())),
        };
        let state = match directory {
            Ok(Some(is_dir)) => {
                let skip = overrides.is_some_and(|rules| {
                    let decision = rules.matched(&file.path, is_dir);
                    decision.is_ignore()
                        || (decision.is_none() && !options.hidden && name.starts_with(b"."))
                });
                if skip {
                    Ok(ControlFlow::Continue(()))
                } else if is_dir {
                    descend(file, options, overrides, stdout, depth + 1, callback)
                } else {
                    visit_file(file, stdout, &descriptor, entry.file_name(), callback)
                }
            }
            Ok(None) => Ok(ControlFlow::Continue(())),
            Err(error) => callback(Err(directory_error(&file.path, error))),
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
    parent: impl std::os::fd::AsFd,
    name: impl rustix::path::Arg,
    callback: &mut impl FnMut(Entry<'_>) -> io::Result<Visit>,
) -> io::Result<Visit> {
    // Use the live enumeration descriptor for the leaf, including if its
    // parent is renamed. Keep full-path length errors consistent with open.
    let opened = if file.path.as_os_str().len() >= libc::PATH_MAX as usize {
        crate::path_security::open_regular_at(CWD, file.path.as_path(), true)
    } else {
        crate::path_security::open_regular_at(parent, name, true)
    };
    let input = match opened {
        Ok((_, stat))
            if stdout.is_some_and(|out| stat.st_ino == out.st_ino && stat.st_dev == out.st_dev) =>
        {
            return Ok(ControlFlow::Continue(()))
        }
        Ok((input, _)) => Ok(input),
        // A write-only output file may be impossible to open for reading.
        Err(_)
            if stdout.is_some_and(|out| {
                use std::os::unix::fs::MetadataExt;
                file.path
                    .metadata()
                    .is_ok_and(|info| info.ino() == out.st_ino && info.dev() == out.st_dev)
            }) =>
        {
            return Ok(ControlFlow::Continue(()))
        }
        Err(error) => Err(error),
    };
    callback(Ok((file, input)))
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
        let (entry, input) = entry.unwrap();
        input.unwrap();
        let path = &entry.path;
        assert!(path.as_os_str().as_bytes().starts_with(root.as_os_str().as_bytes()));
        seen += 1;
        Ok(ControlFlow::Continue(()))
    })
    .unwrap();
    assert_eq!(seen, 3);
    assert_eq!(file.path.as_os_str(), root.as_os_str());
}

#[cfg(test)]
#[test]
fn descendants_keep_hidden_link_and_descriptor_rules() {
    use std::fs;
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let mut parent = tmp.path().to_owned();
    let mut expected = Vec::new();
    for _ in 0..24 {
        parent.push("child");
        fs::create_dir(&parent).unwrap();
        fs::write(parent.join(".hidden"), b"ignore").unwrap();
        fs::write(parent.join("visible"), b"keep").unwrap();
        symlink(tmp.path(), parent.join("link")).unwrap();
        expected.push(parent.join("visible"));
    }
    let mut file = SearchFile { path: tmp.path().to_owned(), explicit: false, stdin: false };
    let options = WalkOptions { ignore: false, ..Default::default() };
    let mut seen = Vec::new();
    visit(&mut file, &options, |entry| {
        let (entry, input) = entry.unwrap();
        input.unwrap();
        assert!(!entry.explicit);
        seen.push(entry.path.clone());
        Ok(ControlFlow::Continue(()))
    })
    .unwrap();
    seen.sort();
    expected.sort();
    assert_eq!(seen, expected);
    for replacement in ["link", "visible"] {
        file.path = parent.join(replacement);
        assert!(descend(&mut file, &options, None, None, 4, &mut |_| {
            panic!("a replacement at the fallback boundary must not be searched")
        })
        .unwrap()
        .is_continue());
    }
}

#[cfg(test)]
#[test]
fn leaf_open_pins_parent_checks_stdout_and_rejects_replaced_links() {
    use std::fs;
    use std::io::Read;
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let parent = tmp.path().join("parent");
    let moved = tmp.path().join("moved");
    fs::create_dir(&parent).unwrap();
    let file = SearchFile { path: parent.join("item"), explicit: false, stdin: false };
    fs::write(&file.path, b"original").unwrap();
    let directory = File::open(&parent).unwrap();
    fs::rename(&parent, &moved).unwrap();
    fs::create_dir(&parent).unwrap();
    fs::write(&file.path, b"replacement").unwrap();
    let mut result = Vec::new();
    let state = visit_file(&file, None, &directory, "item", &mut |entry| {
        entry.unwrap().1.unwrap().read_to_end(&mut result)?;
        Ok(ControlFlow::Continue(()))
    })
    .unwrap();
    assert!(state.is_continue());
    assert_eq!(result, b"original");
    fs::hard_link(moved.join("item"), moved.join("alias")).unwrap();
    let stdout = fstat(File::open(moved.join("alias")).unwrap()).unwrap();
    assert!(visit_file(&file, Some(&stdout), &directory, "item", &mut |_| {
        panic!("stdout must be excluded by device and inode")
    })
    .unwrap()
    .is_continue());
    fs::remove_file(moved.join("item")).unwrap();
    symlink(&file.path, moved.join("item")).unwrap();
    let state = visit_file(&file, None, &directory, "item", &mut |entry| {
        assert_eq!(entry.unwrap().1.unwrap_err().raw_os_error(), Some(libc::ELOOP));
        Ok(ControlFlow::Break(()))
    })
    .unwrap();
    assert!(state.is_break());
}
