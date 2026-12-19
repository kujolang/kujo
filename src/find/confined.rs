//! Descriptor-relative discovery. Emitted paths are labels, never I/O authority.

use super::{Budget, Candidate, Diagnostic, ErrorCode, Event, Filter, Kind, Options};
use cap_fs_ext::{DirExt, MetadataExt};
use cap_std::{
    ambient_authority,
    fs::{Dir, FileType, Metadata, ReadDir},
};
use ignore::overrides::{Override, OverrideBuilder};
use std::{
    ffi::{OsStr, OsString},
    io,
    path::{Component, Path, PathBuf},
    sync::Arc,
};

const MAX_DEPTH: usize = 256;

pub(super) struct Walker {
    anchor: Dir,
    anchor_path: PathBuf,
    roots: std::vec::IntoIter<PathBuf>,
    stack: Vec<Frame>,
    pending: Option<OsString>,
    filter: Filter,
    excluded: Override,
    budget: Arc<Budget>,
    max_depth: usize,
}

struct Frame {
    dir: Dir,
    entries: ReadDir,
    path: PathBuf,
    device: Option<u64>,
}

impl Walker {
    pub(super) fn new(options: Options, budget: Arc<Budget>) -> Result<Self, Diagnostic> {
        if options.follow {
            return Err(Diagnostic::invalid("confined discovery requires follow=false"));
        }
        let max_depth = options.max_depth.unwrap_or(MAX_DEPTH);
        if max_depth > MAX_DEPTH {
            return Err(Diagnostic::invalid("confined discovery limits depth to 256"));
        }
        let anchor_path = options.confined_to.as_deref().expect("confined walker requires anchor");
        let anchor_path = std::path::absolute(anchor_path)
            .map_err(|err| Diagnostic::from_io(err, anchor_path))?;
        let anchor = Dir::open_ambient_dir(&anchor_path, ambient_authority())
            .map_err(|err| Diagnostic::from_io(err, &anchor_path))?;

        let roots = options
            .roots
            .iter()
            .map(|root| {
                let path = if root.is_absolute() { root.clone() } else { anchor_path.join(root) };
                let relative = path.strip_prefix(&anchor_path).map_err(|_| {
                    Diagnostic::new(ErrorCode::OutsideRoot, "search root leaves confinement")
                        .at(&path)
                })?;
                // Validate each explicit root, including rejection of link components.
                // Later opens still start from the held anchor and repeat the checks.
                open_root(&anchor, relative).map_err(|err| root_diagnostic(err, &path))?;
                Ok(relative.to_owned())
            })
            .collect::<Result<Vec<_>, Diagnostic>>()?;
        let mut exclusions = OverrideBuilder::new(anchor_path.join(&roots[0]));
        for pattern in &options.exclusions {
            exclusions.add(&format!("!{pattern}")).map_err(Diagnostic::invalid)?;
        }
        let excluded = exclusions.build().map_err(Diagnostic::invalid)?;
        Ok(Self {
            roots: roots.into_iter(),
            anchor,
            anchor_path,
            stack: Vec::new(),
            pending: None,
            filter: Filter::compile(options)?,
            excluded,
            budget,
            max_depth,
        })
    }

    fn push_root(&mut self, root: &Path) -> Result<(), Diagnostic> {
        let path = self.anchor_path.join(root);
        let dir = open_root(&self.anchor, root).map_err(|err| root_diagnostic(err, &path))?;
        let device = self
            .filter
            .options
            .one_file_system
            .then(|| dir.dir_metadata().map(|metadata| metadata.dev()))
            .transpose()
            .map_err(|err| Diagnostic::from_io(err, &path))?;
        self.stack.push(Frame::new(dir, path, device)?);
        Ok(())
    }

    fn push_child(&mut self, name: &OsStr) -> Result<(), Diagnostic> {
        let parent = self.stack.last().expect("pending child must have a parent");
        let path = parent.path.join(name);
        if let Some(dir) = open_child(&parent.dir, name, parent.device)
            .map_err(|err| Diagnostic::from_io(err, &path))?
        {
            self.stack.push(Frame::new(dir, path, parent.device)?);
        }
        Ok(())
    }
}

impl Frame {
    fn new(dir: Dir, path: PathBuf, device: Option<u64>) -> Result<Self, Diagnostic> {
        let entries = dir.entries().map_err(|err| Diagnostic::from_io(err, &path))?;
        Ok(Self { dir, entries, path, device })
    }
}

impl Iterator for Walker {
    type Item = Event;

    fn next(&mut self) -> Option<Event> {
        loop {
            if self.max_depth == 0 || self.budget.step_serial() {
                return None;
            }
            if let Some(name) = self.pending.take() {
                if let Err(error) = self.push_child(&name) {
                    return Some(Err(error));
                }
            }
            let depth = self.stack.len();
            let Some(frame) = self.stack.last_mut() else {
                let root = self.roots.next()?;
                if let Err(error) = self.push_root(&root) {
                    return Some(Err(error));
                }
                continue;
            };
            let Some(entry) = frame.entries.next() else {
                self.stack.pop();
                continue;
            };
            let entry = match entry {
                Ok(entry) => entry,
                Err(err) => return Some(Err(Diagnostic::from_io(err, &frame.path))),
            };
            let name = entry.file_name();
            let path = frame.path.join(&name);
            // Inspect the entry relative to the already-open parent. The name may
            // have changed since readdir, so never use it as an ambient path.
            let metadata = match frame.dir.symlink_metadata(&name) {
                Ok(metadata) => metadata,
                Err(err) => return Some(Err(Diagnostic::from_io(err, &path))),
            };
            let kind = kind(&metadata);
            if self.excluded.matched(&path, kind == Kind::Directory).is_ignore()
                || !self.filter.options.hidden && is_hidden(&name, &metadata)
            {
                continue;
            }
            if kind == Kind::Directory && depth < self.max_depth {
                self.pending = Some(name.clone());
            }
            let candidate = ConfinedEntry { parent: frame, name, path, metadata };
            match self.filter.select_candidate(candidate, depth, kind, kind == Kind::Symlink) {
                Ok(Some(entry)) => return Some(Ok(entry)),
                Ok(None) => {}
                Err(error) => return Some(Err(error)),
            }
        }
    }
}

fn root_diagnostic(err: io::Error, path: &Path) -> Diagnostic {
    Diagnostic::new(ErrorCode::OutsideRoot, err).at(path)
}

fn open_root(anchor: &Dir, relative: &Path) -> io::Result<Dir> {
    let mut opened = anchor.try_clone()?;
    for part in relative.components() {
        match part {
            Component::CurDir => {}
            Component::Normal(name) => {
                opened = open_child(&opened, name, None)?.expect("no device filter on roots");
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid confined root component",
                ));
            }
        }
    }
    Ok(opened)
}

fn open_child(parent: &Dir, name: &OsStr, device: Option<u64>) -> io::Result<Option<Dir>> {
    // One component per no-follow operation, including explicit root paths.
    let dir = parent.open_dir_nofollow(name)?;
    #[cfg(not(windows))]
    let metadata = device.map(|_| dir.dir_metadata()).transpose()?;
    #[cfg(windows)]
    let metadata = {
        let metadata = dir.dir_metadata()?;
        if is_reparse(&metadata) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "reparse point in confined traversal",
            ));
        }
        Some(metadata)
    };
    if device.zip(metadata.as_ref()).is_some_and(|(dev, metadata)| dev != metadata.dev()) {
        return Ok(None);
    }
    Ok(Some(dir))
}

struct ConfinedEntry<'a> {
    parent: &'a Frame,
    name: OsString,
    path: PathBuf,
    metadata: Metadata,
}

impl Candidate for ConfinedEntry<'_> {
    fn path(&self) -> &Path {
        &self.path
    }

    fn into_path(self) -> PathBuf {
        self.path
    }

    fn metadata(&self) -> Result<Metadata, Diagnostic> {
        Ok(self.metadata.clone())
    }

    fn is_empty_dir(&self) -> Result<bool, Diagnostic> {
        open_child(&self.parent.dir, &self.name, self.parent.device)
            .and_then(|dir| match dir {
                Some(dir) => dir.entries()?.next().transpose().map(|first| first.is_none()),
                None => Ok(false),
            })
            .map_err(|err| Diagnostic::from_io(err, &self.path))
    }

    fn is_executable(&self, kind: Kind) -> bool {
        if kind == Kind::Symlink {
            return false;
        }
        #[cfg(unix)]
        {
            use cap_std::fs::MetadataExt;
            // Check the captured no-follow metadata, never access a raced name.
            self.metadata.mode() & 0o111 != 0
        }
        #[cfg(not(unix))]
        super::is_executable(kind, Path::new(&self.name))
    }
}

fn kind(metadata: &Metadata) -> Kind {
    let ty: FileType = metadata.file_type();
    #[cfg(windows)]
    if is_reparse(metadata) {
        return Kind::Symlink;
    }
    if ty.is_file() {
        return Kind::File;
    }
    if ty.is_dir() {
        return Kind::Directory;
    }
    if ty.is_symlink() {
        return Kind::Symlink;
    }
    #[cfg(unix)]
    {
        use cap_std::fs::FileTypeExt;
        if ty.is_socket() {
            return Kind::Socket;
        }
        if ty.is_fifo() {
            return Kind::Pipe;
        }
        if ty.is_block_device() {
            return Kind::BlockDevice;
        }
        if ty.is_char_device() {
            return Kind::CharDevice;
        }
    }
    Kind::Other
}

fn is_hidden(name: &OsStr, _metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use cap_std::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_HIDDEN;
        if _metadata.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0 {
            return true;
        }
    }
    name.as_encoded_bytes().starts_with(b".")
}

#[cfg(windows)]
fn is_reparse(metadata: &Metadata) -> bool {
    use cap_std::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}
