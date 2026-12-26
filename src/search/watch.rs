//! A foreground Linux search session. The listener sends candidate names
//! only. Every client opens and searches those files again, including on a hit.
use super::args::Config;
use super::walk::WalkOptions;
use rustix::event::{poll, PollFd, PollFlags, Timespec};
use rustix::fs::inotify::{self, WatchFlags as Flags};
use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

const MAX_BYTES: usize = 1024 * 1024;
const MAX_FILES: usize = 32768;
const TIMEOUT: Duration = Duration::from_secs(1);

pub(super) struct Watch {
    events: OwnedFd,
    names: Mutex<Option<Vec<u8>>>,
    endpoint: PathBuf,
    key: [u8; 32],
}

fn unsupported() -> io::Error {
    io::Error::other(
        "grep watch requires a stable, self-contained directory tree and a private cache",
    )
}

fn identity(config: &Config, walk: &WalkOptions, dir: &fs::File) -> Option<(PathBuf, [u8; 32])> {
    let root = &config.roots[0];
    if !walk.ignore_files.is_empty()
        || !walk.globs.is_empty()
        || !walk.type_changes.is_empty()
        || walk.max_filesize.is_some()
        || !walk.require_git
        || root.is_symlink()
        || !root.is_dir()
    {
        return None;
    }
    let absolute = root.canonicalize().ok()?;
    // External ignore sources are outside the watch set. Check their
    // absence on every client, including after a repository is initialized.
    for ancestor in absolute.ancestors().skip(1) {
        for name in [".git", ".gitignore", ".ignore", ".rgignore", ".jj"] {
            if !matches!(ancestor.join(name).symlink_metadata(), Err(e) if e.kind()==io::ErrorKind::NotFound)
            {
                return None;
            }
        }
    }
    let mut hash = Sha256::new();
    hash.update(b"kujo-watch-v1");
    hash.update(env!("CARGO_PKG_VERSION"));
    let meta = absolute.metadata().ok()?;
    hash.update(meta.dev().to_le_bytes());
    hash.update(meta.ino().to_le_bytes());
    hash.update((absolute.as_os_str().len() as u64).to_le_bytes());
    hash.update(absolute.as_os_str().as_bytes());
    hash.update(format!("{config:?}{walk:?}"));
    let key: [u8; 32] = hash.finalize().into();
    let tag = u64::from_le_bytes(key[..8].try_into().unwrap());
    Some((PathBuf::from(format!("/proc/self/fd/{}/query-{tag:016x}.sock", dir.as_raw_fd())), key))
}

impl Watch {
    pub(super) fn start(config: &Config, walk: &WalkOptions, dir: &fs::File) -> io::Result<Self> {
        let (endpoint, key) = identity(config, walk, dir).ok_or_else(unsupported)?;
        let events = inotify::init(inotify::CreateFlags::CLOEXEC | inotify::CreateFlags::NONBLOCK)?;
        let root = &config.roots[0];
        let dev = root.metadata()?.dev();
        let mut stack = vec![root.clone()];
        let mut count = 0;
        while let Some(path) = stack.pop() {
            inotify::add_watch(
                &events,
                &path,
                Flags::ONLYDIR
                    | Flags::DONT_FOLLOW
                    | Flags::MODIFY
                    | Flags::ATTRIB
                    | Flags::CLOSE_WRITE
                    | Flags::MOVE
                    | Flags::CREATE
                    | Flags::DELETE
                    | Flags::DELETE_SELF
                    | Flags::MOVE_SELF,
            )?;
            for entry in fs::read_dir(&path)? {
                let entry = entry?;
                count += 1;
                if count > MAX_FILES || entry.file_name() == ".git" || entry.file_name() == ".jj" {
                    return Err(unsupported());
                }
                let m = entry.metadata()?;
                if m.dev() != dev {
                    return Err(unsupported());
                }
                if m.is_dir() {
                    stack.push(entry.path());
                } else if !m.is_file() || m.nlink() != 1 {
                    return Err(unsupported());
                }
            }
        }
        Ok(Self { events, names: Mutex::new(Some(Vec::new())), endpoint, key })
    }

    pub(super) fn include(&self, path: &Path) {
        let mut names = self.names.lock().unwrap();
        if let Some(data) = names.as_mut() {
            let bytes = path.as_os_str().as_bytes();
            if data.len() + bytes.len() + 1 > MAX_BYTES {
                *names = None;
            } else {
                data.extend_from_slice(bytes);
                data.push(0);
            }
        }
    }

    pub(super) fn serve(self) -> io::Result<()> {
        let names = self.names.into_inner().unwrap().ok_or_else(unsupported)?;
        // Start larger inputs first to reduce idle time on the final files.
        let mut by_size: Vec<_> = names
            .split_inclusive(|&byte| byte == 0)
            .map(|name| {
                let path = OsStr::from_bytes(&name[..name.len() - 1]);
                (std::cmp::Reverse(fs::metadata(path).map_or(0, |m| m.len())), name)
            })
            .collect();
        by_size.sort_unstable_by_key(|entry| entry.0);
        let names: Vec<u8> =
            by_size.into_iter().flat_map(|(_, name)| name.iter().copied()).collect();
        let listener = UnixListener::bind(&self.endpoint)?;
        let result = (|| {
            listener.set_nonblocking(true)?;
            eprintln!("kujo grep: watching until a change or 120 seconds of inactivity");
            loop {
                let mut fds = [
                    PollFd::new(&self.events, PollFlags::IN),
                    PollFd::new(&listener, PollFlags::IN),
                ];
                if poll(&mut fds, Some(&Timespec { tv_sec: 120, tv_nsec: 0 }))? == 0
                    || !fds[0].revents().is_empty()
                {
                    return Ok(());
                }
                let (mut stream, _) = listener.accept()?;
                // An overflow, lost watch, or any change invalidates the entire set.
                if poll(&mut fds[..1], Some(&Timespec { tv_sec: 0, tv_nsec: 0 }))? != 0 {
                    return Ok(());
                }
                stream.set_write_timeout(Some(TIMEOUT))?;
                let _ = stream
                    .write_all(&self.key)
                    .and_then(|_| stream.write_all(&(names.len() as u64).to_le_bytes()))
                    .and_then(|_| stream.write_all(&names));
            }
        })();
        let _ = fs::remove_file(self.endpoint);
        result
    }
}

pub(super) fn candidates(
    config: &Config,
    walk: &WalkOptions,
    dir: &fs::File,
) -> Option<Vec<PathBuf>> {
    let (endpoint, key) = identity(config, walk, dir)?;
    let mut stream = UnixStream::connect(endpoint).ok()?;
    stream.set_read_timeout(Some(TIMEOUT)).ok()?;
    let mut header = [0; 40];
    stream.read_exact(&mut header).ok()?;
    let length = u64::from_le_bytes(header[32..].try_into().ok()?);
    if header[..32] != key || length > MAX_BYTES as u64 {
        return None;
    }
    let mut data = vec![0; length as usize];
    stream.read_exact(&mut data).ok()?;
    let root = &config.roots[0];
    let mut files = Vec::new();
    for name in data.split_inclusive(|&b| b == 0) {
        let path = PathBuf::from(OsStr::from_bytes(name.strip_suffix(&[0])?));
        let relative = path.strip_prefix(root).ok()?;
        if files.len() >= MAX_FILES
            || relative.as_os_str().is_empty()
            || !relative.components().all(|c| matches!(c, std::path::Component::Normal(_)))
        {
            return None;
        }
        files.push(path);
    }
    Some(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_new_files_invalidate_even_an_empty_candidate_list() {
        let temp = tempfile::tempdir_in("/tmp").unwrap();
        let tree = temp.path().join("tree");
        fs::create_dir(&tree).unwrap();
        let existing = tree.join("existing");
        fs::write(&existing, b"no match").unwrap();
        let dir = fs::File::open(temp.path()).unwrap();
        let config = Config {
            roots: vec![tree.clone()],
            patterns: vec!["needle".into()],
            ..Default::default()
        };
        let walk = WalkOptions::default();
        for path in [existing, tree.join("new")] {
            let watch = Watch::start(&config, &walk, &dir).unwrap();
            fs::write(path, b"needle").unwrap();
            let endpoint = watch.endpoint.clone();
            let fds = &mut [PollFd::new(&watch.events, PollFlags::IN)];
            assert_eq!(poll(fds, Some(&Timespec { tv_sec: 1, tv_nsec: 0 })).unwrap(), 1);
            watch.serve().unwrap();
            assert!(!endpoint.exists());
            assert!(candidates(&config, &walk, &dir).is_none());
        }
    }
}
