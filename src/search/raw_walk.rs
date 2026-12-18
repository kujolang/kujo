//! Bounded Linux traversal for prepared literal searches.
use ignore::{overrides::Override, DirectoryRules};
use std::ffi::{CStr, OsStr};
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
    let (overrides, parents) = if options.ignore && (options.ignore_dot || options.ignore_vcs) {
        let (builder, diagnostics) =
            prepare_walk(std::slice::from_ref(&file.path), options).map_err(io::Error::other)?;
        for error in diagnostics {
            if callback(Err(error))?.is_break() {
                return Ok(());
            }
        }
        let (rules, error) = builder.directory_rules(&file.path);
        if let Some(error) = error {
            if callback(Err(WalkDiagnostic::traversal_error(error, false)))?.is_break() {
                return Ok(());
            }
        }
        (None, Some(rules))
    } else {
        let cwd = std::env::current_dir()
            .map_err(|error| io::Error::other(format!("cannot get current directory: {error}")))?;
        (prepare_overrides(&cwd, options).map_err(io::Error::other)?, None)
    };
    let stdout = stdout_stat();
    let _ = descend(
        file,
        options,
        overrides.as_ref(),
        parents.as_ref(),
        stdout.as_ref(),
        None,
        0,
        &|| false,
        &mut callback,
    )?;
    Ok(())
}

pub(super) fn stdout_stat() -> Option<Stat> {
    fstat(io::stdout())
        .ok()
        .filter(|stat| FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile)
}

// A directory job keeps the descriptor with the worker enumerating it.
// Require enough independent subtrees to keep file-heavy flat roots on
// the ordinary work-stealing path. This sample never selects files.
pub(super) fn wide_root(root: &Path, threads: usize, hidden: bool) -> bool {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let Ok(fd) = openat(CWD, root, flags, Mode::empty()) else { return false };
    // Sampling only needs the borrowed name and d_type. Unknown types
    // contribute no evidence of width: the actual walk resolves them.
    let mut buffer = [MaybeUninit::uninit(); 4096];
    let mut entries = RawDir::new(&fd, &mut buffer);
    let mut directories = 0;
    let mut seen = 0;
    while seen < 64 {
        let Some(Ok(entry)) = entries.next() else { break };
        let name = entry.file_name().to_bytes();
        if matches!(name, b"." | b"..") {
            continue;
        }
        seen += 1;
        if entry.file_type() == FileType::Directory && (hidden || !name.starts_with(b".")) {
            directories += 1;
            if directories >= threads.saturating_mul(2) {
                return true;
            }
        }
    }
    false
}

#[test]
fn root_sample_counts_only_visible_directories() -> io::Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    for name in ["first", "second", "third", ".hidden"] {
        std::fs::create_dir(root.join(name))?;
    }
    std::fs::write(root.join("ordinary"), b"")?;
    std::os::unix::fs::symlink(root.join("first"), root.join("alias"))?;
    assert!(!wide_root(root, 2, false));
    assert!(wide_root(root, 2, true));
    assert!(!wide_root(&root.join("ordinary"), 1, true));
    Ok(())
}

pub(super) fn visit_subtree(
    file: &mut SearchFile,
    options: &WalkOptions,
    parents: Option<&DirectoryRules>,
    stdout: Option<&Stat>,
    stopped: &impl Fn() -> bool,
    mut callback: impl FnMut(Entry<'_>) -> io::Result<Visit>,
) -> io::Result<Visit> {
    descend(file, options, None, parents, stdout, None, 1, stopped, &mut callback)
}

fn report_rule_error(
    error: Option<ignore::Error>,
    callback: &mut impl FnMut(Entry<'_>) -> io::Result<Visit>,
) -> io::Result<Visit> {
    match error {
        None => Ok(ControlFlow::Continue(())),
        Some(error) => callback(Err(WalkDiagnostic { message: error.to_string(), ignore: true })),
    }
}

#[allow(clippy::too_many_arguments)]
fn descend(
    file: &mut SearchFile,
    options: &WalkOptions,
    overrides: Option<&Override>,
    parents: Option<&DirectoryRules>,
    stdout: Option<&Stat>,
    relative: Option<(&std::os::fd::OwnedFd, &CStr)>,
    depth: usize,
    stopped: &impl Fn() -> bool,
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
        let walk = if let Some(parents) = parents {
            // Do not load ignore files through a replacement link at the
            // continuation boundary.
            match file.path.symlink_metadata() {
                Ok(info) if info.is_dir() => {}
                Ok(_) => return Ok(ControlFlow::Continue(())),
                Err(error) => {
                    return callback(Err(directory_error(
                        &file.path, error, options.terse_io_errors,
                    )))
                }
            }
            let (rules, error) = parents.child(&file.path, None, false);
            if report_rule_error(error, callback)?.is_break() {
                return Ok(ControlFlow::Break(()));
            }
            rules.descendants(&builder, 6)
        } else {
            builder.build_descendants(6)
        };
        for entry in walk {
            if stopped() || termination_status().is_some() {
                return Ok(ControlFlow::Break(()));
            }
            if let Ok(entry) = &entry {
                if report_rule_error(entry.error().cloned(), callback)?.is_break() {
                    return Ok(ControlFlow::Break(()));
                }
            }
            let state = match entry {
                Ok(entry) if entry.file_type().is_some_and(|kind| kind.is_file()) => {
                    let entry =
                        SearchFile { path: entry.into_path(), explicit: false, stdin: false };
                    visit_file(&entry, stdout, CWD, entry.path.as_path(), callback)?
                }
                Ok(_) => continue,
                Err(error) => {
                    callback(Err(WalkDiagnostic::traversal_error(error, options.terse_io_errors)))?
                }
            };
            if state.is_break() {
                return Ok(state);
            }
        }
        return Ok(ControlFlow::Continue(()));
    }
    let nofollow = if depth == 0 { OFlags::empty() } else { OFlags::NOFOLLOW };
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | nofollow;
    // Only pin rule-free children. Rule discovery must use the same path
    // as the directory open, and overlong paths must still fail as before.
    let opened = match relative {
        Some((parent, name)) if parents.is_none()
            && file.path.as_os_str().len() < libc::PATH_MAX as usize =>
        {
            openat(parent, name, flags, Mode::empty())
        }
        _ => openat(CWD, file.path.as_path(), flags, Mode::empty()),
    };
    let descriptor = match opened {
        Ok(descriptor) => descriptor,
        Err(error) => {
            return callback(Err(directory_error(
                &file.path,
                error.into(),
                options.terse_io_errors,
            )))
        }
    };
    let mut buffer = [MaybeUninit::uninit(); 4096];
    let mut directory = RawDir::new(&descriptor, &mut buffer);
    // Keep at most 64 names in one packed allocation. Even when the
    // preview is incomplete, replay each consumed entry exactly once.
    let mut packed = Vec::new();
    let mut preview = Vec::new();
    let mut complete = false;
    let mut listing_error = None;
    let rules = if let Some(parents) = parents {
        packed.reserve(1024);
        preview.reserve(64);
        while preview.len() < 64 {
            match directory.next() {
                None => {
                    complete = true;
                    break;
                }
                Some(Err(rustix::io::Errno::INTR)) => continue,
                Some(Err(error)) => {
                    listing_error = Some(error);
                    break;
                }
                Some(Ok(entry)) => {
                    let name = entry.file_name();
                    if matches!(name.to_bytes(), b"." | b"..") {
                        continue;
                    }
                    let start = packed.len();
                    packed.extend_from_slice(name.to_bytes_with_nul());
                    preview.push((start..packed.len(), entry.file_type()));
                }
            }
        }
        let mut names = [OsStr::new(""); 64];
        for (slot, (range, _)) in names.iter_mut().zip(&preview) {
            *slot = OsStr::from_bytes(&packed[range.start..range.end - 1]);
        }
        let (rules, error) =
            parents.child(&file.path, complete.then_some(&names[..preview.len()]), depth != 0);
        if report_rule_error(error, callback)?.is_break() {
            return Ok(ControlFlow::Break(()));
        }
        Some(rules)
    } else {
        None
    };
    let mut replay = preview.into_iter();
    loop {
        if stopped() || termination_status().is_some() {
            return Ok(ControlFlow::Break(()));
        }
        let live;
        let (leaf, kind) = if let Some((range, kind)) = replay.next() {
            (CStr::from_bytes_with_nul(&packed[range]).expect("directory name"), kind)
        } else if let Some(error) = listing_error.take() {
            return callback(Err(directory_error(
                &file.path,
                error.into(),
                options.terse_io_errors,
            )));
        } else if complete {
            break;
        } else {
            match directory.next() {
                None => break,
                Some(Ok(entry)) => {
                    live = entry;
                    (live.file_name(), live.file_type())
                }
                Some(Err(rustix::io::Errno::INTR)) => continue,
                Some(Err(error)) => {
                    return callback(Err(directory_error(
                        &file.path,
                        error.into(),
                        options.terse_io_errors,
                    )))
                }
            }
        };
        let name = leaf.to_bytes();
        if name == b"."
            || name == b".."
            || (rules.is_none() && overrides.is_none() && !options.hidden && name.starts_with(b"."))
        {
            continue;
        }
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
                let skip = rules.as_ref().is_some_and(|rules| {
                    rules.skips(&file.path, is_dir, !options.hidden && name.starts_with(b"."))
                }) || overrides.is_some_and(|rules| {
                    let decision = rules.matched(&file.path, is_dir);
                    decision.is_ignore()
                        || (decision.is_none() && !options.hidden && name.starts_with(b"."))
                });
                if skip {
                    Ok(ControlFlow::Continue(()))
                } else if is_dir {
                    descend(
                        file,
                        options,
                        overrides,
                        rules.as_ref(),
                        stdout,
                        Some((&descriptor, leaf)),
                        depth + 1,
                        stopped,
                        callback,
                    )
                } else {
                    visit_file(file, stdout, &descriptor, leaf, callback)
                }
            }
            Ok(None) => Ok(ControlFlow::Continue(())),
            Err(error) => {
                callback(Err(directory_error(&file.path, error, options.terse_io_errors)))
            }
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
        // A second lookup by the display path could see a different
        // parent after a rename. Never suppress a failed descriptor open.
        Err(error) => Err(error),
    };
    callback(Ok((file, input)))
}

fn directory_error(path: &Path, error: io::Error, terse: bool) -> WalkDiagnostic {
    if terse {
        return WalkDiagnostic { message: format!("{}: {error}", path.display()), ignore: false };
    }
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
    std::fs::write(tmp.path().join(OsStr::from_bytes(b"raw-\xff")), b"content").unwrap();
    let root = tmp.path().join(".//");
    let mut file = SearchFile { path: root.clone(), explicit: false, stdin: false };
    let mut seen = 0;
    visit(&mut file, &WalkOptions::default(), |entry| {
        let (entry, input) = entry.unwrap();
        input.unwrap();
        let path = &entry.path;
        assert_eq!(path.as_os_str(), root.join(path.file_name().unwrap()).as_os_str());
        seen += 1;
        Ok(ControlFlow::Continue(()))
    })
    .unwrap();
    assert_eq!(seen, 4);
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
        assert!(descend(&mut file, &options, None, None, None, None, 4, &|| false, &mut |_| {
            panic!("a replacement at the fallback boundary must not be searched")
        })
        .unwrap()
        .is_continue());
    }
}

#[cfg(test)]
#[test]
fn missing_subtree_keeps_parallel_diagnostics() {
    let dir = tempfile::tempdir().unwrap();
    let mut file = SearchFile { path: dir.path().join("gone"), explicit: false, stdin: false };
    let options = WalkOptions { terse_io_errors: true, ..Default::default() };
    let (builder, _) = prepare_walk(&[dir.path().to_owned()], &options).unwrap();
    let (parents, _) = builder.directory_rules(dir.path());
    let mut errors = Vec::new();
    let _ = descend(&mut file, &options, None, Some(&parents), None, None, 4, &|| false, &mut |entry| {
        let Err(error) = entry else { panic!("missing directory yielded a file") };
        errors.push(error.message);
        Ok(ControlFlow::Continue(()))
    }).unwrap();
    assert_eq!(errors.len(), 1);
    assert!(!errors[0].contains("IO error for operation"));
    assert!(errors[0].starts_with(&format!("{}: ", file.path.display())));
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
    let replacement = fstat(File::open(&file.path).unwrap()).unwrap();
    let state = visit_file(&file, Some(&replacement), &directory, "item", &mut |entry| {
        assert_eq!(entry.unwrap().1.unwrap_err().raw_os_error(), Some(libc::ELOOP));
        Ok(ControlFlow::Break(()))
    })
    .unwrap();
    assert!(state.is_break());
}

#[cfg(test)]
#[test]
fn inherited_rules_and_diagnostics_survive_the_depth_boundary() {
    use std::fs;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let deep = root.join("a/b/c/d/e/f");
    fs::create_dir_all(&deep).unwrap();
    fs::write(root.join(".ignore"), b"*.tmp\n").unwrap();
    fs::write(deep.join(".ignore"), b"!keep.tmp\n[z-a]\n").unwrap();
    fs::write(deep.join("keep.tmp"), b"found").unwrap();
    fs::write(deep.join("skip.tmp"), b"ignored").unwrap();
    let mut file = SearchFile { path: root.to_owned(), explicit: false, stdin: false };
    let mut files = Vec::new();
    let mut errors = Vec::new();
    let options = WalkOptions { ignore_parent: false, ..Default::default() };
    visit(&mut file, &options, |entry| {
        match entry {
            Ok((entry, input)) => {
                input.unwrap();
                files.push(entry.path.clone());
            }
            Err(error) => errors.push(error),
        }
        Ok(ControlFlow::Continue(()))
    })
    .unwrap();
    assert_eq!(files, [deep.join("keep.tmp")]);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].ignore && errors[0].message.contains(".ignore"));
    let (builder, _) = prepare_walk(&[root.to_owned()], &options).unwrap();
    let (parents, _) = builder.directory_rules(root);
    file.path = root.join("replacement");
    std::os::unix::fs::symlink(&deep, &file.path).unwrap();
    assert!(descend(
        &mut file,
        &options,
        None,
        Some(&parents),
        None,
        None,
        4,
        &|| false,
        &mut |_| panic!("a replaced directory must not expose its rules")
    )
    .unwrap()
    .is_continue());
}
