use std::{
    cmp::Ordering,
    ffi::OsStr,
    fs::{self, FileType, Metadata},
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering},
    sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError},
};

use {
    crossbeam_deque::{Steal as StealerResult, Stealer, Worker as Deque},
    same_file::Handle,
    walkdir::WalkDir,
};

#[cfg(target_os = "linux")]
use crate::dir::LinuxLeafRules;

use crate::{
    Error, PartialErrorBuilder,
    dir::{Ignore, IgnoreBuilder},
    gitignore::GitignoreBuilder,
    incremental::{IncrementalIgnore, IncrementalIgnoreOptions},
    overrides::Override,
    types::Types,
};

/// The ignore stack for an external, no-follow directory enumerator.
/// File metadata, hidden names and traversal limits remain with the caller.
#[derive(Clone, Debug)]
pub struct DirectoryRules(Ignore);

impl DirectoryRules {
    /// Descend using a complete preview when available. Incomplete listings
    /// and names with ambiguous case folding require normal file probes.
    pub fn child(
        &self, path: &Path, names: Option<&[&OsStr]>, reuse: bool,
    ) -> (Self, Option<Error>) {
        let (rules, error) = match names {
            Some(names) if self.0.can_use_entry_names(names) =>
                self.0.add_child_with_entry_names(path, names.iter().copied(), reuse),
            _ => self.0.add_child(path),
        };
        (Self(rules), error)
    }

    /// Apply precedence and hidden-name filtering as in matched_dir_entry.
    pub fn skips(&self, path: &Path, is_dir: bool, hidden: bool) -> bool {
        let decision = self.0.matched(path, is_dir);
        decision.is_ignore() || (decision.is_none() && hidden)
    }

    /// Continue a walk below this directory without rediscovering ancestors.
    pub fn descendants(&self, builder: &WalkBuilder, max_open: usize) -> Walk {
        let mut walk = builder.build_descendants(max_open);
        walk.ig_root = self.0.clone();
        walk.ig = self.0.clone();
        walk
    }
}

/// A directory entry with a possible error attached.
///
/// The error typically refers to a problem parsing ignore files in a
/// particular directory.
#[derive(Clone, Debug)]
pub struct DirEntry {
    dent: DirEntryInner,
    err: Option<Error>,
}

impl DirEntry {
    /// The full path that this entry represents.
    pub fn path(&self) -> &Path {
        self.dent.path()
    }

    /// The full path that this entry represents.
    /// Analogous to [`DirEntry::path`], but moves ownership of the path.
    pub fn into_path(self) -> PathBuf {
        self.dent.into_path()
    }

    /// Whether this entry corresponds to a symbolic link or not.
    pub fn path_is_symlink(&self) -> bool {
        self.dent.path_is_symlink()
    }

    /// Returns true if and only if this entry corresponds to stdin.
    ///
    /// i.e., The entry has depth 0 and its file name is `-`.
    pub fn is_stdin(&self) -> bool {
        self.dent.is_stdin()
    }

    /// Return the metadata for the file that this entry points to.
    pub fn metadata(&self) -> Result<Metadata, Error> {
        self.dent.metadata()
    }

    /// Return the file type for the file that this entry points to.
    ///
    /// This entry doesn't have a file type if it corresponds to stdin.
    pub fn file_type(&self) -> Option<FileType> {
        self.dent.file_type()
    }

    /// Return the Linux type supplied by the directory record, when available.
    #[cfg(target_os = "linux")]
    pub fn linux_file_type(&self) -> Option<rustix::fs::FileType> {
        match &self.dent {
            DirEntryInner::Raw(DirEntryRaw { ty: EntryType::Linux(kind), .. }) => Some(*kind),
            _ => None,
        }
    }

    /// Return the file name of this entry.
    ///
    /// If this entry has no file name (e.g., `/`), then the full path is
    /// returned.
    pub fn file_name(&self) -> &OsStr {
        self.dent.file_name()
    }

    /// Returns the depth at which this entry was created relative to the root.
    pub fn depth(&self) -> usize {
        self.dent.depth()
    }

    /// Returns the underlying inode number if one exists.
    ///
    /// If this entry doesn't have an inode number, then `None` is returned.
    #[cfg(unix)]
    pub fn ino(&self) -> Option<u64> {
        self.dent.ino()
    }

    /// Returns an error, if one exists, associated with processing this entry.
    ///
    /// An example of an error is one that occurred while parsing an ignore
    /// file. Errors related to traversing a directory tree itself are reported
    /// as part of yielding the directory entry, and not with this method.
    pub fn error(&self) -> Option<&Error> {
        self.err.as_ref()
    }

    /// Returns true if and only if this entry points to a directory.
    pub(crate) fn is_dir(&self) -> bool {
        self.dent.is_dir()
    }

    fn new_stdin() -> DirEntry {
        DirEntry { dent: DirEntryInner::Stdin, err: None }
    }

    fn new_walkdir(dent: walkdir::DirEntry, err: Option<Error>) -> DirEntry {
        DirEntry { dent: DirEntryInner::Walkdir(dent, 0), err }
    }

    fn new_raw(dent: DirEntryRaw, err: Option<Error>) -> DirEntry {
        DirEntry { dent: DirEntryInner::Raw(dent), err }
    }
}

/// DirEntryInner is the implementation of DirEntry.
///
/// It specifically represents three distinct sources of directory entries:
///
/// 1. From the walkdir crate.
/// 2. Special entries that represent things like stdin.
/// 3. From a path.
///
/// Specifically, (3) has to essentially re-create the DirEntry implementation
/// from WalkDir.
#[derive(Clone, Debug)]
enum DirEntryInner {
    Stdin,
    Walkdir(walkdir::DirEntry, usize),
    Raw(DirEntryRaw),
}

impl DirEntryInner {
    fn path(&self) -> &Path {
        use self::DirEntryInner::*;
        match *self {
            Stdin => Path::new("<stdin>"),
            Walkdir(ref x, _) => x.path(),
            Raw(ref x) => x.path(),
        }
    }

    fn into_path(self) -> PathBuf {
        use self::DirEntryInner::*;
        match self {
            Stdin => PathBuf::from("<stdin>"),
            Walkdir(x, _) => x.into_path(),
            Raw(x) => x.into_path(),
        }
    }

    fn path_is_symlink(&self) -> bool {
        use self::DirEntryInner::*;
        match *self {
            Stdin => false,
            Walkdir(ref x, _) => x.path_is_symlink(),
            Raw(ref x) => x.path_is_symlink(),
        }
    }

    fn is_stdin(&self) -> bool {
        match *self {
            DirEntryInner::Stdin => true,
            _ => false,
        }
    }

    fn metadata(&self) -> Result<Metadata, Error> {
        use self::DirEntryInner::*;
        match *self {
            Stdin => {
                let err = Error::Io(io::Error::new(
                    io::ErrorKind::Other,
                    "<stdin> has no metadata",
                ));
                Err(err.with_path("<stdin>"))
            }
            Walkdir(ref x, offset) => x.metadata().map_err(|err| {
                Error::Io(io::Error::from(err))
                    .with_depth(x.depth() + offset)
                    .with_path(x.path())
            }),
            Raw(ref x) => x.metadata(),
        }
    }

    fn file_type(&self) -> Option<FileType> {
        use self::DirEntryInner::*;
        match *self {
            Stdin => None,
            Walkdir(ref x, _) => Some(x.file_type()),
            Raw(ref x) => x.file_type(),
        }
    }

    fn file_name(&self) -> &OsStr {
        use self::DirEntryInner::*;
        match *self {
            Stdin => OsStr::new("<stdin>"),
            Walkdir(ref x, _) => x.file_name(),
            Raw(ref x) => x.file_name(),
        }
    }

    fn depth(&self) -> usize {
        use self::DirEntryInner::*;
        match *self {
            Stdin => 0,
            Walkdir(ref x, offset) => x.depth() + offset,
            Raw(ref x) => x.depth(),
        }
    }

    #[cfg(unix)]
    fn ino(&self) -> Option<u64> {
        use self::DirEntryInner::*;
        use walkdir::DirEntryExt;
        match *self {
            Stdin => None,
            Walkdir(ref x, _) => Some(x.ino()),
            Raw(ref x) => Some(x.ino()),
        }
    }

    /// Returns true if and only if this entry points to a directory.
    fn is_dir(&self) -> bool {
        match self {
            Self::Raw(entry) => entry.ty.is_dir(),
            _ => self.file_type().is_some_and(|kind| kind.is_dir()),
        }
    }
}

#[derive(Clone, Copy)]
enum EntryType {
    Std(FileType),
    #[cfg(target_os = "linux")]
    Linux(rustix::fs::FileType),
}

impl EntryType {
    fn is_dir(self) -> bool {
        match self {
            Self::Std(kind) => kind.is_dir(),
            #[cfg(target_os = "linux")]
            Self::Linux(kind) => kind == rustix::fs::FileType::Directory,
        }
    }

    fn is_symlink(self) -> bool {
        match self {
            Self::Std(kind) => kind.is_symlink(),
            #[cfg(target_os = "linux")]
            Self::Linux(kind) => kind == rustix::fs::FileType::Symlink,
        }
    }
}

/// DirEntryRaw is essentially copied from the walkdir crate so that we can
/// build `DirEntry`s from whole cloth in the parallel iterator.
#[derive(Clone)]
struct DirEntryRaw {
    /// The path as reported by the `fs::ReadDir` iterator (even if it's a
    /// symbolic link).
    path: PathBuf,
    /// The file type. Necessary for recursive iteration, so store it.
    ty: EntryType,
    /// Is set when this entry was created from a symbolic link and the user
    /// expects the iterator to follow symbolic links.
    follow_link: bool,
    /// The depth at which this entry was generated relative to the root.
    depth: usize,
    /// The underlying inode number (Unix only).
    #[cfg(unix)]
    ino: u64,
    /// The underlying metadata (Windows only). We store this on Windows
    /// because this comes for free while reading a directory.
    #[cfg(windows)]
    metadata: fs::Metadata,
}

impl std::fmt::Debug for DirEntryRaw {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Leaving out FileType because it doesn't have a debug impl
        // in Rust 1.9. We could add it if we really wanted to by manually
        // querying each possibly file type. Meh. ---AG
        f.debug_struct("DirEntryRaw")
            .field("path", &self.path)
            .field("follow_link", &self.follow_link)
            .field("depth", &self.depth)
            .finish()
    }
}

impl DirEntryRaw {
    fn path(&self) -> &Path {
        &self.path
    }

    fn into_path(self) -> PathBuf {
        self.path
    }

    fn path_is_symlink(&self) -> bool {
        self.ty.is_symlink() || self.follow_link
    }

    fn metadata(&self) -> Result<Metadata, Error> {
        self.metadata_internal()
    }

    #[cfg(windows)]
    fn metadata_internal(&self) -> Result<fs::Metadata, Error> {
        if self.follow_link {
            fs::metadata(&self.path)
        } else {
            Ok(self.metadata.clone())
        }
        .map_err(|err| Error::Io(io::Error::from(err)).with_path(&self.path))
    }

    #[cfg(not(windows))]
    fn metadata_internal(&self) -> Result<fs::Metadata, Error> {
        if self.follow_link {
            fs::metadata(&self.path)
        } else {
            fs::symlink_metadata(&self.path)
        }
        .map_err(|err| {
            Error::Io(err).with_depth(self.depth).with_path(&self.path)
        })
    }

    fn file_type(&self) -> Option<FileType> {
        match self.ty {
            EntryType::Std(kind) => Some(kind),
            #[cfg(target_os = "linux")]
            EntryType::Linux(_) => self.metadata_internal().ok().map(|meta| meta.file_type()),
        }
    }

    fn file_name(&self) -> &OsStr {
        self.path.file_name().unwrap_or_else(|| self.path.as_os_str())
    }

    fn depth(&self) -> usize {
        self.depth
    }

    #[cfg(unix)]
    fn ino(&self) -> u64 {
        self.ino
    }

    fn from_entry(
        depth: usize,
        ent: &fs::DirEntry,
    ) -> Result<DirEntryRaw, Error> {
        let ty = ent.file_type().map_err(|err| {
            let err = Error::Io(err).with_depth(depth).with_path(ent.path());
            Error::WithDepth { depth, err: Box::new(err) }
        })?;
        DirEntryRaw::from_entry_os(depth, ent, ty)
    }

    #[cfg(windows)]
    fn from_entry_os(
        depth: usize,
        ent: &fs::DirEntry,
        ty: fs::FileType,
    ) -> Result<DirEntryRaw, Error> {
        let md = ent.metadata().map_err(|err| {
            let err = Error::Io(err).with_depth(depth).with_path(ent.path());
            Error::WithDepth { depth, err: Box::new(err) }
        })?;
        Ok(DirEntryRaw {
            path: ent.path(),
            ty: EntryType::Std(ty),
            follow_link: false,
            depth,
            metadata: md,
        })
    }

    #[cfg(unix)]
    fn from_entry_os(
        depth: usize,
        ent: &fs::DirEntry,
        ty: fs::FileType,
    ) -> Result<DirEntryRaw, Error> {
        use std::os::unix::fs::DirEntryExt;

        Ok(DirEntryRaw {
            path: ent.path(),
            ty: EntryType::Std(ty),
            follow_link: false,
            depth,
            ino: ent.ino(),
        })
    }

    // Placeholder implementation to allow compiling on non-standard platforms
    // (e.g. wasm32).
    #[cfg(not(any(windows, unix)))]
    fn from_entry_os(
        depth: usize,
        ent: &fs::DirEntry,
        ty: fs::FileType,
    ) -> Result<DirEntryRaw, Error> {
        Err(Error::Io(io::Error::new(
            io::ErrorKind::Other,
            "unsupported platform",
        )))
    }

    #[cfg(windows)]
    fn from_path(
        depth: usize,
        pb: PathBuf,
        link: bool,
    ) -> Result<DirEntryRaw, Error> {
        let md = fs::metadata(&pb)
            .map_err(|err| Error::Io(err).with_depth(depth).with_path(&pb))?;
        Ok(DirEntryRaw {
            path: pb,
            ty: EntryType::Std(md.file_type()),
            follow_link: link,
            depth,
            metadata: md,
        })
    }

    #[cfg(unix)]
    fn from_path(
        depth: usize,
        pb: PathBuf,
        link: bool,
    ) -> Result<DirEntryRaw, Error> {
        use std::os::unix::fs::MetadataExt;

        let md = fs::metadata(&pb)
            .map_err(|err| Error::Io(err).with_depth(depth).with_path(&pb))?;
        Ok(DirEntryRaw {
            path: pb,
            ty: EntryType::Std(md.file_type()),
            follow_link: link,
            depth,
            ino: md.ino(),
        })
    }

    /// Builds an entry for `path` without following it if it is a symlink.
    ///
    /// Unlike `from_path`, this succeeds for a symlink whose target doesn't
    /// exist.
    fn from_symlink(depth: usize, path: &Path) -> Result<DirEntryRaw, Error> {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;

        let md = fs::symlink_metadata(path)
            .map_err(|err| Error::Io(err).with_depth(depth).with_path(path))?;
        Ok(DirEntryRaw {
            path: path.to_path_buf(),
            ty: EntryType::Std(md.file_type()),
            follow_link: false,
            depth,
            #[cfg(unix)]
            ino: md.ino(),
            #[cfg(windows)]
            metadata: md,
        })
    }

    // Placeholder implementation to allow compiling on non-standard platforms
    // (e.g. wasm32).
    #[cfg(not(any(windows, unix)))]
    fn from_path(
        depth: usize,
        pb: PathBuf,
        link: bool,
    ) -> Result<DirEntryRaw, Error> {
        Err(Error::Io(io::Error::new(
            io::ErrorKind::Other,
            "unsupported platform",
        )))
    }
}

/// WalkBuilder builds a recursive directory iterator.
///
/// The builder supports a large number of configurable options. This includes
/// specific glob overrides, file type matching, toggling whether hidden
/// files are ignored or not, and of course, support for respecting gitignore
/// files.
///
/// By default, all ignore files found are respected. This includes `.ignore`,
/// `.gitignore`, `.git/info/exclude` and even your global gitignore
/// globs, usually found in `$XDG_CONFIG_HOME/git/ignore`.
///
/// Some standard recursive directory options are also supported, such as
/// limiting the recursive depth or whether to follow symbolic links (disabled
/// by default).
///
/// # Ignore rules
///
/// There are many rules that influence whether a particular file or directory
/// is skipped by this iterator. Those rules are documented here. Note that
/// the rules assume a default configuration.
///
/// * First, glob overrides are checked. If a path matches a glob override,
/// then matching stops. The path is then only skipped if the glob that matched
/// the path is an ignore glob. (An override glob is a whitelist glob unless it
/// starts with a `!`, in which case it is an ignore glob.)
/// * Second, ignore files are checked. Ignore files currently only come from
/// git ignore files (`.gitignore`, `.git/info/exclude` and the configured
/// global gitignore file), plain `.ignore` files, which have the same format
/// as gitignore files, or explicitly added ignore files. The precedence order
/// is: `.ignore`, `.gitignore`, `.git/info/exclude`, global gitignore and
/// finally explicitly added ignore files. Note that precedence between
/// different types of ignore files is not impacted by the directory hierarchy;
/// any `.ignore` file overrides all `.gitignore` files. Within each precedence
/// level, more nested ignore files have a higher precedence than less nested
/// ignore files.
/// * Third, if the previous step yields an ignore match, then all matching
/// is stopped and the path is skipped. If it yields a whitelist match, then
/// matching continues. A whitelist match can be overridden by a later matcher.
/// * Fourth, unless the path is a directory, the file type matcher is run on
/// the path. As above, if it yields an ignore match, then all matching is
/// stopped and the path is skipped. If it yields a whitelist match, then
/// matching continues.
/// * Fifth, if the path hasn't been whitelisted and it is hidden, then the
/// path is skipped.
/// * Sixth, unless the path is a directory, the size of the file is compared
/// against the max filesize limit. If it exceeds the limit, it is skipped.
/// * Seventh, if the path has made it this far then it is yielded in the
/// iterator.
#[derive(Clone)]
pub struct WalkBuilder {
    preview_ignore_names: bool,
    paths: Vec<PathBuf>,
    ig_builder: IgnoreBuilder,
    max_depth: Option<usize>,
    min_depth: Option<usize>,
    max_filesize: Option<u64>,
    follow_links: bool,
    same_file_system: bool,
    sorter: Option<Sorter>,
    threads: usize,
    skip: Option<Arc<Handle>>,
    filter: Option<Filter>,
    stop: Option<Stop>,
    keep_broken_links: bool,
    streaming: bool,
    /// The directory that gitignores should be interpreted relative to.
    ///
    /// Usually this is the directory containing the gitignore file. But in
    /// some cases, like for global gitignores or for gitignores specified
    /// explicitly, this should generally be set to the current working
    /// directory. This is only used for global gitignores or "explicit"
    /// gitignores.
    ///
    /// When `None`, the CWD is fetched from `std::env::current_dir()`. If
    /// that fails, then global gitignores are ignored (an error is logged).
    global_gitignores_relative_to:
        OnceLock<Result<PathBuf, Arc<std::io::Error>>>,
}

#[derive(Clone)]
enum Sorter {
    ByName(Arc<dyn Fn(&OsStr, &OsStr) -> Ordering + Send + Sync + 'static>),
    ByPath(Arc<dyn Fn(&Path, &Path) -> Ordering + Send + Sync + 'static>),
}

#[derive(Clone)]
struct Filter(Arc<dyn Fn(&DirEntry) -> bool + Send + Sync + 'static>);

type Stop = Arc<dyn Fn() -> bool + Send + Sync + 'static>;

impl std::fmt::Debug for WalkBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WalkBuilder")
            .field("paths", &self.paths)
            .field("ig_builder", &self.ig_builder)
            .field("max_depth", &self.max_depth)
            .field("min_depth", &self.min_depth)
            .field("max_filesize", &self.max_filesize)
            .field("follow_links", &self.follow_links)
            .field("same_file_system", &self.same_file_system)
            .field("sorter", &"<...>")
            .field("threads", &self.threads)
            .field("skip", &self.skip)
            .field("filter", &"<...>")
            .field(
                "global_gitignores_relative_to",
                &self.global_gitignores_relative_to,
            )
            .finish()
    }
}

impl WalkBuilder {
    /// Create a new builder for a recursive directory iterator for the
    /// directory given.
    ///
    /// Note that if you want to traverse multiple different directories, it
    /// is better to call `add` on this builder than to create multiple
    /// `Walk` values.
    pub fn new<P: AsRef<Path>>(path: P) -> WalkBuilder {
        WalkBuilder::from_iter([path])
    }

    /// Create an empty builder to which paths can be added.
    ///
    /// Note that if you call `build` on this instance before calling `add`
    /// on it, it will return exactly zero items during iteration.
    pub fn empty() -> WalkBuilder {
        WalkBuilder {
            paths: vec![],
            ig_builder: IgnoreBuilder::new(),
            max_depth: None,
            min_depth: None,
            max_filesize: None,
            follow_links: false,
            same_file_system: false,
            sorter: None,
            threads: 0,
            skip: None,
            filter: None,
            stop: None,
            preview_ignore_names: false,
            keep_broken_links: false,
            streaming: false,
            global_gitignores_relative_to: OnceLock::new(),
        }
    }

    /// Create a new builder for a recursive directory iterator from the
    /// sequence of paths.
    ///
    /// Note that if the iterator is empty, this is the same as
    /// `WalkBuilder::empty`.
    pub fn from_iter<P: AsRef<Path>, I: IntoIterator<Item = P>>(
        paths: I,
    ) -> WalkBuilder {
        let mut builder = WalkBuilder::empty();
        for path in paths.into_iter() {
            builder.add(path);
        }
        builder
    }

    /// Preview complete serial listings before probing ignore files.
    pub fn preview_directory_ignore_names(&mut self, yes: bool) -> &mut Self {
        self.preview_ignore_names = yes;
        self
    }

    /// Resolve parent rules once for an externally enumerated root.
    pub fn directory_rules(&self, root: &Path) -> (DirectoryRules, Option<Error>) {
        let (rules, error) = self.build_ignore().add_parents(root);
        (DirectoryRules(rules), error)
    }

    /// Build a new `Walk` iterator.
    pub fn build(&self) -> Walk {
        self.build_inner(None)
    }

    /// Continue an existing no-follow traversal below a discovered child.
    /// The child itself is not an explicit search root. Reserve descriptors
    /// for the caller's live ancestors.
    pub fn build_descendants(&self, max_open: usize) -> Walk {
        self.build_inner(Some(max_open))
    }

    fn build_inner(&self, descendant_limit: Option<usize>) -> Walk {
        let follow_links = self.follow_links;
        let max_depth = self.max_depth;
        let min_depth = self.min_depth;
        let sorter = self.sorter.clone();
        let ig_root = self.build_ignore();
        let scoped = ig_root.has_any_ignore_rules();
        let its = self
            .paths
            .iter()
            .map(move |p| {
                if p == Path::new("-") {
                    (p.to_path_buf(), None)
                } else {
                    let mut wd = WalkDir::new(p);
                    if let Some(limit) = descendant_limit {
                        wd = wd.follow_root_links(false).max_open(limit).min_depth(1);
                    } else {
                        wd = wd.follow_links(follow_links || p.is_file());
                    }
                    wd = wd.same_file_system(self.same_file_system);
                    if let Some(max_depth) = max_depth {
                        wd = wd.max_depth(max_depth);
                    }
                    if let Some(min_depth) = min_depth {
                        wd = wd.min_depth(min_depth);
                    }
                    if let Some(ref sorter) = sorter {
                        match sorter.clone() {
                            Sorter::ByName(cmp) => {
                                wd = wd.sort_by(move |a, b| {
                                    cmp(a.file_name(), b.file_name())
                                });
                            }
                            Sorter::ByPath(cmp) => {
                                wd = wd.sort_by(move |a, b| {
                                    cmp(a.path(), b.path())
                                });
                            }
                        }
                    }
                    (p.to_path_buf(), Some(WalkEventIter::new(wd, scoped)))
                }
            })
            .collect::<Vec<_>>()
            .into_iter();
        Walk {
            descendants: descendant_limit.is_some(),
            preview_ignore_entries: cfg!(unix) && self.preview_ignore_names && !follow_links
                && self.sorter.is_none() && !log::log_enabled!(log::Level::Debug),
            its,
            it: None,
            ignore_path: PathBuf::new(),
            scoped,
            ig_root: ig_root.clone(),
            ig: ig_root.clone(),
            max_depth: self.max_depth,
            max_filesize: self.max_filesize,
            skip: self.skip.clone(),
            filter: self.filter.clone(),
            stop: self.stop.clone(),
            keep_broken_links: self.keep_broken_links,
        }
    }

    /// Build matchers for checking paths against ignore files without
    /// recursively walking the configured roots.
    ///
    /// The returned matchers use the path-based filtering configuration
    /// on this builder, including glob overrides, file type selections,
    /// parent ignore files, `.ignore`, `.gitignore`, global Git
    /// ignore files, explicitly added ignore files and custom ignore
    /// file names. For example, ripgrep configures `.rgignore` via
    /// [`WalkBuilder::add_custom_ignore_filename`]. Minimum and maximum depth
    /// limits, maximum file size and hidden-file filtering are also applied.
    /// Other options that only control traversal or require a directory entry,
    /// such as custom entry predicates, are not applied.
    ///
    /// One matcher is returned for each configured path, in the same order as
    /// the paths were added to this builder. Each matcher accepts paths
    /// relative to its own [`IncrementalIgnore::root`]. The matcher for the
    /// special `-` path representing standard input always returns a non-match
    /// for all inputs.
    ///
    /// Ignore matchers are loaded lazily and cached by directory.
    /// Thus, the first query may read ignore files from the root and
    /// its parents, while later queries reuse the compiled matchers.
    /// Errors encountered while loading ignore files are returned by
    /// [`IncrementalIgnore::matched_with_errors`]. Once an ignore file has
    /// been loaded, changes to it are not observed. Build new matchers to
    /// reload changed ignore files.
    ///
    /// Matchers built together share the builder's base ignore configuration
    /// and compiled parent matchers.
    pub fn build_matchers(&self) -> Vec<IncrementalIgnore> {
        let ignore = self.build_ignore();
        let options = IncrementalIgnoreOptions {
            min_depth: self.min_depth,
            max_depth: self.max_depth,
            max_filesize: self.max_filesize,
            hidden: self.ig_builder.is_hidden(),
            follow_links: self.follow_links,
        };
        self.paths
            .iter()
            .map(move |path| {
                IncrementalIgnore::new(
                    path.clone(),
                    ignore.clone(),
                    options.clone(),
                )
            })
            .collect()
    }

    /// Poll during traversal, including when an entry is later ignored.
    /// The predicate may be called concurrently and must remain true once stopped.
    pub fn stop_when(&mut self, stop: impl Fn() -> bool + Send + Sync + 'static) -> &mut Self {
        self.stop = Some(Arc::new(stop));
        self
    }

    /// Return dangling symlinks as symlink entries when following links.
    pub fn keep_broken_links(&mut self, enabled: bool) -> &mut Self {
        self.keep_broken_links = enabled;
        self
    }

    /// Stream parallel entries from readdir and bound each worker's queued work.
    /// When a queue grows, the worker descends inline up to the configured
    /// depth limit. Streaming limits the traversal to at most 256 levels.
    pub fn parallel_streaming(&mut self, streaming: bool) -> &mut Self {
        self.streaming = streaming;
        self
    }

    /// Build a new `WalkParallel` iterator.
    ///
    /// Note that this *doesn't* return something that implements `Iterator`.
    /// Instead, the returned value must be run with a closure. e.g.,
    /// `builder.build_parallel().run(|| |path| { println!("{path:?}"); WalkState::Continue })`.
    pub fn build_parallel(&self) -> WalkParallel {
        let ig_root = self.build_ignore();
        WalkParallel {
            paths: self.paths.clone().into_iter(),
            ig_root,
            max_depth: if self.streaming {
                Some(self.max_depth.unwrap_or(256).min(256))
            } else {
                self.max_depth
            },
            min_depth: self.min_depth,
            max_filesize: self.max_filesize,
            follow_links: self.follow_links,
            same_file_system: self.same_file_system,
            threads: self.threads,
            skip: self.skip.clone(),
            filter: self.filter.clone(),
            stop: self.stop.clone(),
            keep_broken_links: self.keep_broken_links,
            #[cfg(target_os = "linux")]
            serial_frontier: None,
            #[cfg(target_os = "linux")]
            leaf_filter: None,
            #[cfg(target_os = "linux")]
            leaf_type_mask: u16::MAX,
            #[cfg(target_os = "linux")]
            skip_directory_output: false,
            #[cfg(target_os = "linux")]
            leaf_parts: false,
            #[cfg(target_os = "linux")]
            batch_workers: false,
            #[cfg(target_os = "linux")]
            seed_workers: false,
            streaming: self.streaming,
        }
    }

    /// Add a file path to the iterator.
    ///
    /// Each additional file path added is traversed recursively. This should
    /// be preferred over building multiple `Walk` iterators since this
    /// enables reusing resources across iteration.
    pub fn add<P: AsRef<Path>>(&mut self, path: P) -> &mut WalkBuilder {
        self.paths.push(path.as_ref().to_path_buf());
        self
    }

    /// The maximum depth to recurse.
    ///
    /// The default, `None`, imposes no depth restriction.
    pub fn max_depth(&mut self, depth: Option<usize>) -> &mut WalkBuilder {
        self.max_depth = depth;
        if self.min_depth.is_some()
            && self.max_depth.is_some()
            && self.max_depth < self.min_depth
        {
            self.max_depth = self.min_depth;
        }
        self
    }

    /// The minimum depth to recurse.
    ///
    /// The default, `None`, imposes no minimum depth restriction.
    pub fn min_depth(&mut self, depth: Option<usize>) -> &mut WalkBuilder {
        self.min_depth = depth;
        if self.max_depth.is_some()
            && self.min_depth.is_some()
            && self.min_depth > self.max_depth
        {
            self.min_depth = self.max_depth;
        }
        self
    }

    /// Whether to follow symbolic links or not.
    pub fn follow_links(&mut self, yes: bool) -> &mut WalkBuilder {
        self.follow_links = yes;
        // Loop detection needs the ancestors of the root, which is the same
        // chain `add_parents` builds. Keep it alive even with ignore files
        // disabled.
        self.ig_builder.follow_links(yes);
        self
    }

    /// Whether to ignore files above the specified limit.
    pub fn max_filesize(&mut self, filesize: Option<u64>) -> &mut WalkBuilder {
        self.max_filesize = filesize;
        self
    }

    /// The number of threads to use for traversal.
    ///
    /// Note that this only has an effect when using `build_parallel`.
    ///
    /// The default setting is `0`, which chooses the number of threads
    /// automatically using heuristics.
    pub fn threads(&mut self, n: usize) -> &mut WalkBuilder {
        self.threads = n;
        self.ig_builder.pool_capacity(n);
        self
    }

    /// Add a global ignore file to the matcher.
    ///
    /// This has lower precedence than all other sources of ignore rules.
    ///
    /// # Errors
    ///
    /// If there was a problem adding the ignore file, then an error is
    /// returned. Note that the error may indicate *partial* failure. For
    /// example, if an ignore file contains an invalid glob, all other globs
    /// are still applied.
    ///
    /// An error will also occur if this walker could not get the current
    /// working directory (and `WalkBuilder::current_dir` isn't set).
    pub fn add_ignore<P: AsRef<Path>>(&mut self, path: P) -> Option<Error> {
        let path = path.as_ref();
        let Some(cwd) = self.get_or_set_current_dir() else {
            let err = std::io::Error::other(format!(
                "CWD is not known, ignoring global gitignore {}",
                path.display()
            ));
            return Some(err.into());
        };
        let mut builder = GitignoreBuilder::new(cwd);
        let mut errs = PartialErrorBuilder::default();
        errs.maybe_push(builder.add(path));
        match builder.build() {
            Ok(gi) => {
                self.ig_builder.add_ignore(gi);
            }
            Err(err) => {
                errs.push(err);
            }
        }
        errs.into_error_option()
    }

    /// Add a custom ignore file name
    ///
    /// These ignore files have higher precedence than all other ignore files.
    ///
    /// When specifying multiple names, earlier names have lower precedence than
    /// later names.
    pub fn add_custom_ignore_filename<S: AsRef<OsStr>>(
        &mut self,
        file_name: S,
    ) -> &mut WalkBuilder {
        self.ig_builder.add_custom_ignore_filename(file_name);
        self
    }

    /// Add an override matcher.
    ///
    /// By default, no override matcher is used.
    ///
    /// This overrides any previous setting.
    pub fn overrides(&mut self, overrides: Override) -> &mut WalkBuilder {
        self.ig_builder.overrides(overrides);
        self
    }

    /// Add a file type matcher.
    ///
    /// By default, no file type matcher is used.
    ///
    /// This overrides any previous setting.
    pub fn types(&mut self, types: Types) -> &mut WalkBuilder {
        self.ig_builder.types(types);
        self
    }

    /// Enables all the standard ignore filters.
    ///
    /// This toggles, as a group, all the filters that are enabled by default:
    ///
    /// - [hidden()](#method.hidden)
    /// - [parents()](#method.parents)
    /// - [ignore()](#method.ignore)
    /// - [git_ignore()](#method.git_ignore)
    /// - [git_global()](#method.git_global)
    /// - [git_exclude()](#method.git_exclude)
    ///
    /// They may still be toggled individually after calling this function.
    ///
    /// This is (by definition) enabled by default.
    pub fn standard_filters(&mut self, yes: bool) -> &mut WalkBuilder {
        self.hidden(yes)
            .parents(yes)
            .ignore(yes)
            .git_ignore(yes)
            .git_global(yes)
            .git_exclude(yes)
    }

    /// Enables ignoring hidden files.
    ///
    /// This is enabled by default.
    pub fn hidden(&mut self, yes: bool) -> &mut WalkBuilder {
        self.ig_builder.hidden(yes);
        self
    }

    /// Enables reading ignore files from parent directories.
    ///
    /// If this is enabled, then .gitignore files in parent directories of each
    /// file path given are respected. Otherwise, they are ignored.
    ///
    /// This is enabled by default.
    pub fn parents(&mut self, yes: bool) -> &mut WalkBuilder {
        self.ig_builder.parents(yes);
        self
    }

    /// Enables reading `.ignore` files.
    ///
    /// `.ignore` files have the same semantics as `gitignore` files and are
    /// supported by search tools such as ripgrep and The Silver Searcher.
    ///
    /// This is enabled by default.
    pub fn ignore(&mut self, yes: bool) -> &mut WalkBuilder {
        self.ig_builder.ignore(yes);
        self
    }

    /// Enables reading a global gitignore file, whose path is specified in
    /// git's `core.excludesFile` config option.
    ///
    /// Git's config file location is `$HOME/.gitconfig`. If `$HOME/.gitconfig`
    /// does not exist or does not specify `core.excludesFile`, then
    /// `$XDG_CONFIG_HOME/git/ignore` is read. If `$XDG_CONFIG_HOME` is not
    /// set or is empty, then `$HOME/.config/git/ignore` is used instead.
    ///
    /// This is enabled by default.
    pub fn git_global(&mut self, yes: bool) -> &mut WalkBuilder {
        self.ig_builder.git_global(yes);
        self
    }

    /// Enables reading `.gitignore` files.
    ///
    /// `.gitignore` files have match semantics as described in the `gitignore`
    /// man page.
    ///
    /// This is enabled by default.
    pub fn git_ignore(&mut self, yes: bool) -> &mut WalkBuilder {
        self.ig_builder.git_ignore(yes);
        self
    }

    /// Enables reading `.git/info/exclude` files.
    ///
    /// `.git/info/exclude` files have match semantics as described in the
    /// `gitignore` man page.
    ///
    /// This is enabled by default.
    pub fn git_exclude(&mut self, yes: bool) -> &mut WalkBuilder {
        self.ig_builder.git_exclude(yes);
        self
    }

    /// Whether a git repository is required to apply git-related ignore
    /// rules (global rules, .gitignore and local exclude rules).
    ///
    /// When disabled, git-related ignore rules are applied even when searching
    /// outside a git repository.
    ///
    /// In particular, if this is `false` then `.gitignore` files will be read
    /// from parent directories above the git root directory containing `.git`,
    /// which is different from the git behavior.
    pub fn require_git(&mut self, yes: bool) -> &mut WalkBuilder {
        self.ig_builder.require_git(yes);
        self
    }

    /// Process ignore files case insensitively
    ///
    /// This is disabled by default.
    pub fn ignore_case_insensitive(&mut self, yes: bool) -> &mut WalkBuilder {
        self.ig_builder.ignore_case_insensitive(yes);
        self
    }

    /// Set a function for sorting directory entries by their path.
    ///
    /// If a compare function is set, the resulting iterator will return all
    /// paths in sorted order. The compare function will be called to compare
    /// entries from the same directory.
    ///
    /// This is like `sort_by_file_name`, except the comparator accepts
    /// a `&Path` instead of the base file name, which permits it to sort by
    /// more criteria.
    ///
    /// This method will override any previous sorter set by this method or
    /// by `sort_by_file_name`.
    ///
    /// Note that this is not used in the parallel iterator.
    pub fn sort_by_file_path<F>(&mut self, cmp: F) -> &mut WalkBuilder
    where
        F: Fn(&Path, &Path) -> Ordering + Send + Sync + 'static,
    {
        self.sorter = Some(Sorter::ByPath(Arc::new(cmp)));
        self
    }

    /// Set a function for sorting directory entries by file name.
    ///
    /// If a compare function is set, the resulting iterator will return all
    /// paths in sorted order. The compare function will be called to compare
    /// names from entries from the same directory using only the name of the
    /// entry.
    ///
    /// This method will override any previous sorter set by this method or
    /// by `sort_by_file_path`.
    ///
    /// Note that this is not used in the parallel iterator.
    pub fn sort_by_file_name<F>(&mut self, cmp: F) -> &mut WalkBuilder
    where
        F: Fn(&OsStr, &OsStr) -> Ordering + Send + Sync + 'static,
    {
        self.sorter = Some(Sorter::ByName(Arc::new(cmp)));
        self
    }

    /// Do not cross file system boundaries.
    ///
    /// When this option is enabled, directory traversal will not descend into
    /// directories that are on a different file system from the root path.
    ///
    /// Currently, this option is only supported on Unix and Windows. If this
    /// option is used on an unsupported platform, then directory traversal
    /// will immediately return an error and will not yield any entries.
    pub fn same_file_system(&mut self, yes: bool) -> &mut WalkBuilder {
        self.same_file_system = yes;
        self
    }

    /// Do not yield directory entries that are believed to correspond to
    /// stdout.
    ///
    /// This is useful when a command is invoked via shell redirection to a
    /// file that is also being read. For example, `grep -r foo ./ > results`
    /// might end up trying to search `results` even though it is also writing
    /// to it, which could cause an unbounded feedback loop. Setting this
    /// option prevents this from happening by skipping over the `results`
    /// file.
    ///
    /// This is disabled by default.
    pub fn skip_stdout(&mut self, yes: bool) -> &mut WalkBuilder {
        if yes {
            self.skip = stdout_handle().map(Arc::new);
        } else {
            self.skip = None;
        }
        self
    }

    /// Yields only entries which satisfy the given predicate and skips
    /// descending into directories that do not satisfy the given predicate.
    ///
    /// The predicate is applied to all entries. If the predicate is
    /// true, iteration carries on as normal. If the predicate is false, the
    /// entry is ignored and if it is a directory, it is not descended into.
    ///
    /// Note that the errors for reading entries that may not satisfy the
    /// predicate will still be yielded.
    ///
    /// Note also that only one filter predicate can be applied to a
    /// `WalkBuilder`. Calling this subsequent times overrides previous filter
    /// predicates.
    pub fn filter_entry<P>(&mut self, filter: P) -> &mut WalkBuilder
    where
        P: Fn(&DirEntry) -> bool + Send + Sync + 'static,
    {
        self.filter = Some(Filter(Arc::new(filter)));
        self
    }

    /// Enable subtree filtering for proven anchored parent rules.
    pub fn scoped_parent_ignores(&mut self, yes: bool) -> &mut WalkBuilder {
        self.ig_builder.scoped_parent_ignores(yes);
        self
    }

    /// Skip Git rules that cannot match outside an active repository.
    /// Use when inactive Git rule diagnostics are not requested.
    pub fn skip_inactive_git_rules(&mut self) {
        self.ig_builder.skip_inactive_git_rules();
    }

    /// Set the current working directory used for matching global gitignores.
    ///
    /// If this is not set, then this walker will attempt to discover the
    /// correct path from the environment's current working directory. If
    /// that fails, then global gitignore files will be ignored.
    ///
    /// Global gitignore files come from things like a user's git configuration
    /// or from gitignore files added via [`WalkBuilder::add_ignore`].
    pub fn current_dir(
        &mut self,
        cwd: impl Into<PathBuf>,
    ) -> &mut WalkBuilder {
        let cwd = cwd.into();
        self.ig_builder.current_dir(cwd.clone());
        if let Err(cwd) = self.global_gitignores_relative_to.set(Ok(cwd)) {
            // OK because `Err` from `set` implies a value exists.
            *self.global_gitignores_relative_to.get_mut().unwrap() = cwd;
        }
        self
    }

    /// Gets the currently configured CWD on this walk builder.
    ///
    /// This is "lazy." That is, we only ask for the CWD from the environment
    /// if `WalkBuilder::current_dir` hasn't been called yet. And we ensure
    /// that we only do it once.
    fn get_or_set_current_dir(&self) -> Option<&Path> {
        let result = self.global_gitignores_relative_to.get_or_init(|| {
            let result = std::env::current_dir().map_err(Arc::new);
            match result {
                Ok(ref path) => {
                    log::trace!(
                        "automatically discovered CWD: {}",
                        path.display()
                    );
                }
                Err(ref err) => {
                    log::debug!(
                        "failed to find CWD \
                         (global gitignores will be ignored): \
                         {err}"
                    );
                }
            }
            result
        });
        result.as_ref().ok().map(|path| &**path)
    }

    /// Build the root ignore matcher shared by all consumers of this builder.
    fn build_ignore(&self) -> Ignore {
        self.get_or_set_current_dir()
            .map(|cwd| self.ig_builder.build_with_cwd(Some(cwd.to_path_buf())))
            .unwrap_or_else(|| self.ig_builder.build())
    }
}

/// Walk is a recursive directory iterator over file paths in one or more
/// directories.
///
/// Only file and directory paths matching the rules are returned. By default,
/// ignore files like `.gitignore` are respected. The precise matching rules
/// and precedence is explained in the documentation for `WalkBuilder`.
pub struct Walk {
    descendants: bool,
    preview_ignore_entries: bool,
    its: std::vec::IntoIter<(PathBuf, Option<WalkEventIter>)>,
    it: Option<WalkEventIter>,
    ignore_path: PathBuf,
    ig_root: Ignore,
    ig: Ignore,
    scoped: bool,
    max_depth: Option<usize>,
    max_filesize: Option<u64>,
    skip: Option<Arc<Handle>>,
    filter: Option<Filter>,
    stop: Option<Stop>,
    keep_broken_links: bool,
}

impl Walk {
    /// Creates a new recursive directory iterator for the file path given.
    ///
    /// Note that this uses default settings, which include respecting
    /// `.gitignore` files. To configure the iterator, use `WalkBuilder`
    /// instead.
    pub fn new<P: AsRef<Path>>(path: P) -> Walk {
        WalkBuilder::new(path).build()
    }

    /// Create a new recursive directory iterator from the sequence of paths
    /// given.
    ///
    /// Note that if the provided iterator is empty, then `Walk` is guaranteed
    /// to yield zero entries.
    pub fn from_iter<P: AsRef<Path>, I: IntoIterator<Item = P>>(
        paths: I,
    ) -> Walk {
        WalkBuilder::from_iter(paths).build()
    }

    #[cfg(target_os = "linux")]
    fn from_frontier(path: &Path, ignore: Ignore, max_depth: Option<usize>) -> Self {
        let scoped = ignore.has_any_ignore_rules();
        let mut walkdir = WalkDir::new(path);
        if let Some(limit) = max_depth {
            walkdir = walkdir.max_depth(limit);
        }
        Self {
            descendants: false,
            preview_ignore_entries: false,
            its: Vec::new().into_iter(),
            it: Some(WalkEventIter::new(walkdir, scoped)),
            ignore_path: PathBuf::new(),
            ig_root: ignore.clone(),
            ig: ignore,
            scoped,
            max_depth,
            max_filesize: None,
            skip: None,
            filter: None,
            stop: None,
            keep_broken_links: false,
        }
    }

    fn skip_entry(&mut self, ent: &DirEntry) -> Result<bool, Error> {
        if ent.depth() == 0 {
            return Ok(false);
        }
        // We ensure that trivial skipping is done before any other potentially
        // expensive operations (stat, filesystem other) are done. This seems
        // like an obvious optimization but becomes critical when filesystem
        // operations even as simple as stat can result in significant
        // overheads; an example of this was a bespoke filesystem layer in
        // Windows that hosted files remotely and would download them on-demand
        // when particular filesystem operations occurred. Users of this system
        // who ensured correct file-type filters were being used could still
        // get unnecessary file access resulting in large downloads.
        if should_skip_entry(&self.ig, ent, &mut self.ignore_path) {
            return Ok(true);
        }
        if let Some(ref stdout) = self.skip {
            if path_equals(ent, stdout)? {
                return Ok(true);
            }
        }
        if self.max_filesize.is_some() && !ent.is_dir() {
            if skip_filesize(
                self.max_filesize.unwrap(),
                ent.path(),
                &ent.metadata().ok(),
            ) {
                return Ok(true);
            }
        }
        if let Some(Filter(filter)) = &self.filter {
            if !filter(ent) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl Iterator for Walk {
    type Item = Result<DirEntry, Error>;

    #[inline(always)]
    fn next(&mut self) -> Option<Result<DirEntry, Error>> {
        loop {
            if self.stop.as_ref().is_some_and(|stop| stop()) {
                self.it = None;
                self.its = Vec::new().into_iter();
                return None;
            }
            let ev = match self.it.as_mut().and_then(|it| it.next()) {
                Some(ev) => ev,
                None => {
                    match self.its.next() {
                        None => return None,
                        Some((_, None)) => {
                            return Some(Ok(DirEntry::new_stdin()));
                        }
                        Some((path, Some(it))) => {
                            self.it = Some(it);
                            if self.scoped && !self.descendants && path.is_dir() {
                                let (ig, err) = self.ig_root.add_parents(path);
                                self.ig = ig;
                                if let Some(err) = err {
                                    return Some(Err(err));
                                }
                            } else {
                                self.ig = self.ig_root.clone();
                            }
                        }
                    }
                    continue;
                }
            };
            match ev {
                Err(err) => {
                    // Like the parallel walker, don't report a symlink that
                    // can't be followed if the ignore rules skip it. Root
                    // paths are never skipped.
                    if err.depth() > 0 && err.loop_ancestor().is_none() {
                        let link = err.path().and_then(|path| {
                            DirEntryRaw::from_symlink(err.depth(), path).ok()
                        });
                        if let Some(link) = link {
                            let link = DirEntry::new_raw(link, None);
                            if link.path_is_symlink() {
                                if should_skip_entry(&self.ig, &link, &mut self.ignore_path) {
                                    continue;
                                }
                                if self.keep_broken_links
                                    && err.io_error().is_some_and(|cause| {
                                        cause.kind() == std::io::ErrorKind::NotFound
                                    })
                                {
                                    match self.skip_entry(&link) {
                                        Ok(false) => return Some(Ok(link)),
                                        Ok(true) => continue,
                                        Err(err) => return Some(Err(err)),
                                    }
                                }
                            }
                        }
                    }
                    return Some(Err(Error::from_walkdir(err)));
                }
                Ok(WalkEvent::Exit) => {
                    if self.scoped {
                        self.ig = self.ig.parent().unwrap();
                    }
                }
                Ok(WalkEvent::Dir(ent)) => {
                    let mut ent = DirEntry::new_walkdir(ent, None);
                    let should_skip = match self.skip_entry(&ent) {
                        Err(err) => return Some(Err(err)),
                        Ok(should_skip) => should_skip,
                    };
                    if should_skip {
                        self.it.as_mut().unwrap().it.skip_current_dir();
                        // Still need to push this on the stack because
                        // we'll get a WalkEvent::Exit event for this dir.
                        // Its ignore files cannot apply to any visited entry.
                        if self.scoped {
                            let (igtmp, _) = self.ig.add_child_with_entries(ent.path(), &[]);
                            self.ig = igtmp;
                        }
                        continue;
                    }
                    if self.scoped {
                        let preview = if self.preview_ignore_entries && self.max_depth != Some(ent.depth()) {
                            self.it.as_mut().and_then(|walker| {
                                walker.it.preview_directory_entries(ent.depth(), 64)
                            })
                        } else {
                            None
                        };
                        let (igtmp, err) = if self.max_depth == Some(ent.depth()) {
                            self.ig.add_child_with_entries(ent.path(), &[])
                        } else if let Some(entries) = preview.filter(|list| {
                            list.iter().all(Result::is_ok) && self.ig.can_use_entry_names(
                                list.iter().flatten().map(walkdir::DirEntry::file_name),
                            )
                        }) {
                            self.ig.add_child_with_entry_names(
                                ent.path(), entries.iter().flatten().map(walkdir::DirEntry::file_name), false,
                            )
                        } else {
                            self.ig.add_child(ent.path())
                        };
                        self.ig = igtmp;
                        ent.err = err;
                    }
                    return Some(Ok(ent));
                }
                Ok(WalkEvent::File(ent)) => {
                    let ent = DirEntry::new_walkdir(ent, None);
                    let should_skip = match self.skip_entry(&ent) {
                        Err(err) => return Some(Err(err)),
                        Ok(should_skip) => should_skip,
                    };
                    if should_skip {
                        continue;
                    }
                    return Some(Ok(ent));
                }
            }
        }
    }
}

impl std::iter::FusedIterator for Walk {}

/// WalkEventIter transforms a WalkDir iterator into an iterator that more
/// accurately describes the directory tree. Namely, it emits events that are
/// one of three types: directory, file or "exit." An "exit" event means that
/// the entire contents of a directory have been enumerated.
struct WalkEventIter {
    scoped: bool,
    depth: usize,
    it: walkdir::IntoIter,
    next: Option<Result<walkdir::DirEntry, walkdir::Error>>,
}

#[derive(Debug)]
enum WalkEvent {
    Dir(walkdir::DirEntry),
    File(walkdir::DirEntry),
    Exit,
}

impl WalkEventIter {
    fn new(it: WalkDir, scoped: bool) -> WalkEventIter {
        WalkEventIter { scoped, depth: 0, it: it.into_iter(), next: None }
    }
}

impl Iterator for WalkEventIter {
    type Item = walkdir::Result<WalkEvent>;

    #[inline(always)]
    fn next(&mut self) -> Option<walkdir::Result<WalkEvent>> {
        if !self.scoped {
            return self.it.next().map(|result| result.map(|entry| {
                if walkdir_is_dir(&entry) { WalkEvent::Dir(entry) } else { WalkEvent::File(entry) }
            }));
        }
        let dent = self.next.take().or_else(|| self.it.next());
        let depth = match dent {
            None => 0,
            Some(Ok(ref dent)) => dent.depth(),
            Some(Err(ref err)) => err.depth(),
        };
        if depth < self.depth {
            self.depth -= 1;
            self.next = dent;
            return Some(Ok(WalkEvent::Exit));
        }
        self.depth = depth;
        match dent {
            None => None,
            Some(Err(err)) => Some(Err(err)),
            Some(Ok(dent)) => {
                if walkdir_is_dir(&dent) {
                    self.depth += 1;
                    Some(Ok(WalkEvent::Dir(dent)))
                } else {
                    Some(Ok(WalkEvent::File(dent)))
                }
            }
        }
    }
}

/// WalkState is used in the parallel recursive directory iterator to indicate
/// whether walking should continue as normal, skip descending into a
/// particular directory or quit the walk entirely.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WalkState {
    /// Continue walking as normal.
    Continue,
    /// If the directory entry given is a directory, don't descend into it.
    /// In all other cases, this has no effect.
    Skip,
    /// Quit the entire iterator as soon as possible.
    ///
    /// Note that this is an inherently asynchronous action. It is possible
    /// for more entries to be yielded even after instructing the iterator
    /// to quit.
    Quit,
}

impl WalkState {
    fn is_continue(&self) -> bool {
        *self == WalkState::Continue
    }

    fn is_quit(&self) -> bool {
        *self == WalkState::Quit
    }
}

/// A builder for constructing a visitor when using [`WalkParallel::visit`].
/// The builder will be called for each thread started by `WalkParallel`. The
/// visitor returned from each builder is then called for every directory
/// entry.
pub trait ParallelVisitorBuilder<'s> {
    /// Create per-thread `ParallelVisitor`s for `WalkParallel`.
    fn build(&mut self) -> Box<dyn ParallelVisitor + 's>;
}

impl<'a, 's, P: ParallelVisitorBuilder<'s>> ParallelVisitorBuilder<'s>
    for &'a mut P
{
    fn build(&mut self) -> Box<dyn ParallelVisitor + 's> {
        (**self).build()
    }
}

/// Receives files and directories for the current thread.
///
/// Setup for the traversal can be implemented as part of
/// [`ParallelVisitorBuilder::build`]. Teardown when traversal finishes can be
/// implemented by implementing the `Drop` trait on your traversal type.
pub trait ParallelVisitor: Send {
    /// Opt into a bounded preview when the root has no directory rules.
    fn preview_streaming_root(&self) -> bool { false }

    /// Inspect names and types before publishing the children of a root.
    fn buffered_root(&mut self, _entries: &mut dyn Iterator<Item = (&OsStr, FileType)>) {}

    /// Optionally take over a no-follow directory immediately below a root.
    /// Rules include all ancestors, but not the directory itself. Returning
    /// None keeps the ordinary visit, including its ignore-file diagnostics.
    fn visit_boundary(&mut self, _path: &Path, _parents: DirectoryRules) -> Option<WalkState> {
        None
    }
    /// Receives files and directories for the current thread. This is called
    /// once for every directory entry visited by traversal.
    fn visit(&mut self, entry: Result<DirEntry, Error>) -> WalkState;

    /// Receive a streaming leaf and release its path storage for the next
    /// record when the caller can process it without retaining the entry.
    fn visit_reusable_leaf(&mut self, entry: DirEntry) -> (WalkState, Option<PathBuf>) {
        (self.visit(Ok(entry)), None)
    }

    /// Streaming visitors may return the directory path after processing
    /// the entry. Visitors retaining ownership use the normal callback.
    #[cfg(target_os = "linux")]
    fn visit_linux_directory(&mut self, entry: DirEntry) -> (WalkState, Option<PathBuf>) {
        (self.visit(Ok(entry)), None)
    }

    /// Process a directory by reference. Returning None requests the
    /// ordinary owned callback instead, with no prior visitor effects.
    #[cfg(target_os = "linux")]
    fn visit_borrowed_linux_directory(&mut self, _entry: &DirEntry) -> Option<WalkState> {
        None
    }

    /// Receive a known leaf after the walker has applied its path policy.
    /// Returning `None` requests the normal visitor with a complete path.
    #[cfg(target_os = "linux")]
    fn visit_linux_leaf_parts(
        &mut self,
        _directory_prefix: &[u8],
        _basename: &std::ffi::CStr,
        _kind: rustix::fs::FileType,
        _depth: usize,
        _parent: rustix::fd::BorrowedFd<'_>,
    ) -> Option<WalkState> {
        None
    }

    /// Receive a Linux leaf with its open parent and native basename.
    #[cfg(target_os = "linux")]
    fn visit_linux_leaf(
        &mut self,
        entry: DirEntry,
        _parent: rustix::fd::BorrowedFd<'_>,
        _name: &std::ffi::CStr,
    ) -> (WalkState, Option<PathBuf>) {
        self.visit_reusable_leaf(entry)
    }
}

struct FnBuilder<F> {
    builder: F,
}

impl<'s, F: FnMut() -> FnVisitor<'s>> ParallelVisitorBuilder<'s>
    for FnBuilder<F>
{
    fn build(&mut self) -> Box<dyn ParallelVisitor + 's> {
        let visitor = (self.builder)();
        Box::new(FnVisitorImp { visitor })
    }
}

type FnVisitor<'s> =
    Box<dyn FnMut(Result<DirEntry, Error>) -> WalkState + Send + 's>;

struct FnVisitorImp<'s> {
    visitor: FnVisitor<'s>,
}

impl<'s> ParallelVisitor for FnVisitorImp<'s> {
    fn visit(&mut self, entry: Result<DirEntry, Error>) -> WalkState {
        (self.visitor)(entry)
    }
}

/// WalkParallel is a parallel recursive directory iterator over files paths
/// in one or more directories.
///
/// Only file and directory paths matching the rules are returned. By default,
/// ignore files like `.gitignore` are respected. The precise matching rules
/// and precedence is explained in the documentation for `WalkBuilder`.
///
/// Unlike `Walk`, this uses multiple threads for traversing a directory.
pub struct WalkParallel {
    paths: std::vec::IntoIter<PathBuf>,
    ig_root: Ignore,
    max_filesize: Option<u64>,
    max_depth: Option<usize>,
    min_depth: Option<usize>,
    follow_links: bool,
    same_file_system: bool,
    threads: usize,
    skip: Option<Arc<Handle>>,
    filter: Option<Filter>,
    stop: Option<Stop>,
    keep_broken_links: bool,
    #[cfg(target_os = "linux")]
    serial_frontier: Option<Option<usize>>,
    #[cfg(target_os = "linux")]
    leaf_filter: Option<LinuxLeafFilter>,
    #[cfg(target_os = "linux")]
    leaf_type_mask: u16,
    #[cfg(target_os = "linux")]
    skip_directory_output: bool,
    #[cfg(target_os = "linux")]
    leaf_parts: bool,
    #[cfg(target_os = "linux")]
    batch_workers: bool,
    #[cfg(target_os = "linux")]
    seed_workers: bool,
    streaming: bool,
}

#[cfg(target_os = "linux")]
type LinuxLeafFilter = Arc<dyn Fn(&OsStr, rustix::fs::FileType) -> bool + Send + Sync>;

#[cfg(target_os = "linux")]
#[inline]
fn linux_leaf_type_bit(kind: rustix::fs::FileType) -> u16 {
    // Linux stores the file type in bits 12 through 15 of the inode mode.
    1 << (kind.as_raw_mode() >> 12)
}

impl WalkParallel {
    /// Use the streaming walker for a plain serial search, falling back to the
    /// lazy serial walker before the streaming depth limit would omit entries.
    #[cfg(target_os = "linux")]
    pub fn linux_serial_frontier(&mut self, max_depth: Option<usize>) {
        // Followed links and mount boundaries depend on traversal state that
        // cannot be reconstructed from a single directory at the frontier.
        if self.threads == 1 && self.streaming && !self.follow_links && !self.same_file_system
            && self.max_filesize.is_none() && self.skip.is_none() && self.filter.is_none()
            && self.stop.is_none()
        {
            self.serial_frontier = Some(max_depth);
        }
    }

    /// Reject known Linux leaves before constructing an owned path. Directories,
    /// links being followed, and entries of unknown type always reach normal
    /// traversal and its diagnostics.
    #[cfg(target_os = "linux")]
    pub fn filter_linux_leaves(
        &mut self,
        filter: impl Fn(&OsStr, rustix::fs::FileType) -> bool + Send + Sync + 'static,
    ) {
        self.leaf_filter = Some(Arc::new(filter));
    }

    /// Keep known Linux leaves whose type is in the provided set.
    /// Directories, followed links, and unknown entries use normal traversal.
    #[cfg(target_os = "linux")]
    pub fn filter_linux_leaf_types(
        &mut self,
        types: impl IntoIterator<Item = rustix::fs::FileType>,
    ) {
        self.leaf_type_mask = types
            .into_iter()
            .map(linux_leaf_type_bit)
            .fold(0, |mask, bit| mask | bit);
    }

    /// A terminal consumer that cannot emit directories may opt out of
    /// directory callbacks. Traversal, rule loading and errors are unchanged.
    #[cfg(target_os = "linux")]
    pub fn linux_skip_directory_output(&mut self) {
        self.skip_directory_output = true;
    }

    /// Allow a leaf visitor to consume the directory prefix and name as slices.
    #[cfg(target_os = "linux")]
    pub fn linux_leaf_parts(&mut self) {
        self.leaf_parts = true;
    }

    /// For unordered streaming searches, distribute buffered root directories
    /// before scanning leaves. Workers with empty queues may also share
    /// completed listings that contain only regular files.
    #[cfg(target_os = "linux")]
    pub fn linux_seed_workers(&mut self) {
        self.seed_workers = true;
    }

    /// Defer peers for streaming consumers that can process small branches
    /// entirely on the caller. Other visitors retain immediate branching.
    #[cfg(target_os = "linux")]
    pub fn linux_batch_workers(&mut self) {
        self.batch_workers = true;
    }

    /// Execute the parallel recursive directory iterator. `mkf` is called
    /// for each thread used for iteration. The function produced by `mkf`
    /// is then in turn called for each visited file path.
    pub fn run<'s, F>(self, mkf: F)
    where
        F: FnMut() -> FnVisitor<'s>,
    {
        self.visit(&mut FnBuilder { builder: mkf })
    }

    /// Run one worker on the caller as this scheduler already does.
    pub fn visit_with_caller(self, builder: &mut dyn ParallelVisitorBuilder<'_>) {
        self.visit(builder);
    }

    /// Run one worker on the caller using a closure builder.
    pub fn run_with_caller<'s, F>(self, mkf: F)
    where F: FnMut() -> FnVisitor<'s> {
        self.run(mkf);
    }

    /// Execute the parallel recursive directory iterator using a custom
    /// visitor.
    ///
    /// The builder given is used to construct a visitor for every thread
    /// used by this traversal. The visitor returned from each builder is then
    /// called for every directory entry seen by that thread.
    ///
    /// Typically, creating a custom visitor is useful if you need to perform
    /// some kind of cleanup once traversal is finished. This can be achieved
    /// by implementing `Drop` for your builder (or for your visitor, if you
    /// want to execute cleanup for every thread that is launched).
    ///
    /// For example, each visitor might build up a data structure of results
    /// corresponding to the directory entries seen for each thread. Since each
    /// visitor runs on only one thread, this build-up can be done without
    /// synchronization. Then, once traversal is complete, all of the results
    /// can be merged together into a single data structure.
    pub fn visit(mut self, builder: &mut dyn ParallelVisitorBuilder<'_>) {
        let threads = self.threads();
        let mut stack = vec![];
        {
            let mut visitor = builder.build();
            let mut paths = Vec::new().into_iter();
            std::mem::swap(&mut paths, &mut self.paths);
            // Send the initial set of root paths to the pool of workers. Note
            // that we only send directories. For files, we send to them the
            // callback directly.
            for path in paths {
                let (dent, root_device) = if path == Path::new("-") {
                    (DirEntry::new_stdin(), None)
                } else {
                    let root_device = if !self.same_file_system {
                        None
                    } else {
                        match device_num(&path) {
                            Ok(root_device) => Some(root_device),
                            Err(err) => {
                                let err = Error::Io(err).with_path(path);
                                if visitor.visit(Err(err)).is_quit() {
                                    return;
                                }
                                continue;
                            }
                        }
                    };
                    match DirEntryRaw::from_path(0, path, self.streaming) {
                        Ok(dent) => {
                            (DirEntry::new_raw(dent, None), root_device)
                        }
                        Err(err) => {
                            if visitor.visit(Err(err)).is_quit() {
                                return;
                            }
                            continue;
                        }
                    }
                };
                stack.push(Work {
                    dent,
                    #[cfg(target_os = "linux")]
                    shared: None,
                    ignore: self.ig_root.clone(),
                    root_device,
                });
            }
            // ... but there's no need to start workers if we don't need them.
            if stack.is_empty() {
                return;
            }
        }
        let mut make_worker = |stack, wake: Arc<WorkerWake>, notify_batch| Worker {
            #[cfg(target_os = "linux")]
            linux_buffers: LinuxDirectoryBuffers {
                large_page: self.leaf_parts,
                ..Default::default()
            },
            #[cfg(target_os = "linux")]
            directory_paths: Vec::new(),
            #[cfg(target_os = "linux")]
            share_leaves: self.seed_workers && self.leaf_parts && !self.batch_workers,
            ignore_path: PathBuf::new(),
            visitor: builder.build(),
            stack,
            wake,
            pending_notifications: 0,
            initial_notifications: 0,
            notify_batch,
            max_depth: self.max_depth,
            min_depth: self.min_depth,
            max_filesize: self.max_filesize,
            follow_links: self.follow_links,
            skip: self.skip.clone(),
            filter: self.filter.clone(),
            stop: self.stop.clone(),
            keep_broken_links: self.keep_broken_links,
            #[cfg(target_os = "linux")]
            serial_frontier: self.serial_frontier,
            #[cfg(target_os = "linux")]
            leaf_filter: self.leaf_filter.clone(),
            #[cfg(target_os = "linux")]
            leaf_type_mask: self.leaf_type_mask,
            #[cfg(target_os = "linux")]
            skip_directory_output: self.skip_directory_output,
            #[cfg(target_os = "linux")]
            leaf_parts: self.leaf_parts,
            streaming: self.streaming,
        };
        if threads == 1 {
            stack.reverse();
            let current = make_worker(WorkerStack::Serial(stack), Arc::new(WorkerWake::new(1)), 1);
            current.run();
            return;
        }
        #[cfg(target_os = "linux")]
        let notify_batch = if self.streaming && self.leaf_parts { 32 } else { 1 };
        #[cfg(not(target_os = "linux"))]
        let notify_batch = 1;
        #[cfg(target_os = "linux")]
        if self.streaming && self.leaf_parts && stack.len() == 1 {
            let caller = make_worker(WorkerStack::Serial(stack), Arc::new(WorkerWake::new(1)), 1);
            std::thread::scope(|scope| {
                let batch = self.batch_workers.then_some(threads);
                let seed = if self.seed_workers && batch.is_none() { threads.min(16) + 1 } else { 0 };
                caller.bootstrap(batch, seed, &mut |caller| {
                    let WorkerStack::Serial(pending) =
                        std::mem::replace(&mut caller.stack, WorkerStack::Serial(Vec::new()))
                    else {
                        unreachable!("bootstrap uses a serial stack");
                    };
                    let wake = Arc::new(WorkerWake::new(threads));
                    let mut stacks = Stack::new_for_each_thread(threads, pending);
                    caller.stack = WorkerStack::Parallel(stacks.swap_remove(0));
                    caller.wake = wake.clone();
                    caller.notify_batch = notify_batch;
                    caller.initial_notifications = 8;
                    let workers = stacks
                        .into_iter()
                        .map(|stack| {
                            make_worker(WorkerStack::Parallel(stack), wake.clone(), notify_batch)
                        })
                        .collect::<Vec<_>>();
                    for worker in workers {
                        worker.spawn(scope);
                    }
                });
            });
            return;
        }
        let wake = Arc::new(WorkerWake::new(threads));
        // Prepare every visitor before starting threads. A panic in the
        // builder must not strand workers waiting for peers.
        let mut workers = Stack::new_for_each_thread(threads, stack)
            .into_iter()
            .map(|stack| make_worker(WorkerStack::Parallel(stack), wake.clone(), notify_batch))
            .collect::<Vec<_>>();
        let current = workers.pop().unwrap();
        std::thread::scope(|scope| {
            for worker in workers {
                worker.spawn(scope);
            }
            current.run();
        });
    }

    fn threads(&self) -> usize {
        if self.threads == 0 {
            std::thread::available_parallelism()
                .map_or(1, |n| n.get())
                .min(12)
        } else {
            self.threads
        }
    }
}

/// A unit of work for each worker to process.
///
/// A directory to descend into, or a share of an already visited listing.
#[derive(Clone)]
struct Work {
    #[cfg(target_os = "linux")]
    shared: Option<Arc<SharedLeaves>>,
    /// The directory entry.
    dent: DirEntry,
    /// Any ignore matchers that have been built for this directory's parents.
    ignore: Ignore,
    /// The root device number. When present, only files with the same device
    /// number should be considered.
    root_device: Option<u64>,
}

#[cfg(target_os = "linux")]
type LinuxRecord = (std::ops::Range<usize>, rustix::fs::FileType, u64);

/// The original directory handle stays alive until the last worker finishes.
/// The listing is immutable. Only the next unclaimed record index changes.
#[cfg(target_os = "linux")]
struct SharedLeaves {
    fd: rustix::fd::OwnedFd,
    names: Vec<u8>,
    prefix: Vec<LinuxRecord>,
    next: AtomicUsize,
}

#[derive(Default)]
struct ReadDirResult {
    entries: Vec<fs::DirEntry>,
    errors: Vec<Error>,
}

impl Work {
    /// Returns true if and only if this work item is a directory.
    fn is_dir(&self) -> bool {
        self.dent.is_dir()
    }

    /// Returns true if and only if this work item is a symlink.
    fn is_symlink(&self) -> bool {
        match &self.dent.dent {
            DirEntryInner::Raw(entry) => entry.ty.is_symlink(),
            _ => self.dent.file_type().is_some_and(|kind| kind.is_symlink()),
        }
    }

    /// Adds ignore rules for parent directories.
    ///
    /// Note that this only applies to entries at depth 0. On all other
    /// entries, this is a no-op.
    fn add_parents(&mut self) -> Option<Error> {
        if self.dent.depth() > 0 {
            return None;
        }
        // At depth 0, the path of this entry is a root path, so we can
        // use it directly to add parent ignore rules.
        let (ig, err) = self.ignore.add_parents(self.dent.path());
        self.ignore = ig;
        err
    }

    /// Adds ignore rules for this directory without reading its contents.
    fn add_streaming_ignore(&mut self, follow_links: bool) {
        let (ig, err) = if follow_links {
            // The loop detector needs all ancestors even when rules are disabled.
            self.ignore.add_child(self.dent.path())
        } else if self.ignore.has_any_ignore_rules() {
            self.ignore.add_child_with_possible_reuse(self.dent.path())
        } else {
            return;
        };
        self.ignore = ig;
        self.dent.err = err;
    }

    #[cfg(target_os = "linux")]
    fn open_listing(&self, origin: Option<LinuxEntryOrigin<'_>>)
        -> rustix::io::Result<rustix::fd::OwnedFd>
    {
        use rustix::fs::{Mode, OFlags, open, openat};
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        if let Some(origin) = origin {
            openat(origin.parent, origin.basename, flags | OFlags::NOFOLLOW, Mode::empty())
        } else {
            open(self.dent.path(), flags, Mode::empty())
        }
    }

    // Before delivering any records, lend the listing's descriptor slot
    // to the ignore loader. Never apply the resulting rules to a replacement.
    #[cfg(target_os = "linux")]
    #[cold]
    #[inline(never)]
    fn retry_listing(
        &mut self,
        fd: rustix::fd::OwnedFd,
        origin: Option<LinuxEntryOrigin<'_>>,
        follow_links: bool,
    ) -> Result<rustix::fd::OwnedFd, Error> {
        use rustix::fs::fstat;
        let before = fstat(&fd).map_err(|err| Error::Io(err.into()))?;
        drop(fd);
        self.add_streaming_ignore(follow_links);
        if self.dent.err.as_ref().is_some_and(Error::descriptor_exhausted) {
            return Err(self.dent.err.take().unwrap());
        }
        let fd = self.open_listing(origin).map_err(|err| Error::Io(err.into()))?;
        let after = fstat(&fd).map_err(|err| Error::Io(err.into()))?;
        if (before.st_dev, before.st_ino) != (after.st_dev, after.st_ino) {
            return Err(Error::Io(rustix::io::Errno::STALE.into()));
        }
        Ok(fd)
    }

    fn add_ignore(&mut self) {
        let (ig, err) = self.ignore.add_child(self.dent.path());
        self.ignore = ig;
        self.dent.err = err;
    }

    /// Reads the directory contents of this work item and adds ignore
    /// rules for this directory.
    ///
    /// If there was a problem with reading the directory contents, then
    /// an error is returned. If there was a problem reading the ignore
    /// rules for this directory, then the error is attached to this
    /// work item's directory entry.
    fn read_dir(&mut self) -> Result<ReadDirResult, Error> {
        let readdir = match fs::read_dir(self.dent.path()) {
            Ok(readdir) => readdir,
            Err(err) => {
                let err = Error::from(err)
                    .with_path(self.dent.path())
                    .with_depth(self.dent.depth());
                return Err(err);
            }
        };
        // Actually descend into the directory and read its contents
        let mut result = ReadDirResult::default();
        for entry in readdir {
            match entry {
                Ok(entry) => result.entries.push(entry),
                Err(err) => result.errors.push(
                    Error::from(err)
                        .with_path(self.dent.path())
                        .with_depth(self.dent.depth() + 1),
                ),
            }
        }
        let (ig, err) = self
            .ignore
            .add_child_with_entries(self.dent.path(), &result.entries);
        self.ignore = ig;
        self.dent.err = err;
        Ok(result)
    }
}

/// A work-stealing stack.
#[derive(Debug)]
struct Stack {
    /// This thread's index.
    index: usize,
    /// The thread-local stack.
    deque: Deque<Work>,
    /// The work stealers.
    stealers: Arc<[Stealer<Work>]>,
}

impl Stack {
    /// Create a work-stealing stack for each thread. The given messages
    /// correspond to the initial paths to start the search at. They will
    /// be distributed automatically to each stack in a round-robin fashion.
    fn new_for_each_thread(threads: usize, init: Vec<Work>) -> Vec<Stack> {
        // Using new_lifo() ensures each worker operates depth-first, not
        // breadth-first. We do depth-first because a breadth first traversal
        // on wide directories with a lot of gitignores is disastrous (for
        // example, searching a directory tree containing all of crates.io).
        let deques: Vec<Deque<Work>> = std::iter::repeat_with(Deque::new_lifo)
            .take(threads)
            .collect();
        let stealers = Arc::<[Stealer<Work>]>::from(
            deques.iter().map(Deque::stealer).collect::<Vec<_>>(),
        );
        let stacks: Vec<Stack> = deques
            .into_iter()
            .enumerate()
            .map(|(index, deque)| Stack {
                index,
                deque,
                stealers: stealers.clone(),
            })
            .collect();
        // Distribute the initial messages, reverse the order to cancel out
        // the other reversal caused by the inherent LIFO processing of the
        // per-thread stacks which are filled here.
        init.into_iter()
            .rev()
            .zip(stacks.iter().cycle())
            .for_each(|(m, s)| s.push(m));
        stacks
    }

    /// Push a message.
    fn push(&self, msg: Work) {
        self.deque.push(msg);
    }

    /// Pop a message.
    fn pop(&self) -> Option<Work> {
        self.deque.pop().or_else(|| self.steal())
    }

    /// Steal a message from another queue.
    fn steal(&self) -> Option<Work> {
        // For fairness, try to steal from index + 1, index + 2, ... len - 1,
        // then wrap around to 0, 1, ... index - 1.
        let (left, right) = self.stealers.split_at(self.index);
        // Don't steal from ourselves
        let right = &right[1..];

        loop {
            let mut retry = false;
            for stealer in right.iter().chain(left.iter()) {
                match stealer.steal_batch_and_pop(&self.deque) {
                    StealerResult::Success(work) => return Some(work),
                    StealerResult::Retry => retry = true,
                    StealerResult::Empty => {}
                }
            }
            if !retry {
                return None;
            }
        }
    }
}

/// Serial traversal keeps pending work in the same vector used for roots.
enum WorkerStack {
    Serial(Vec<Work>),
    Parallel(Stack),
}

impl WorkerStack {
    fn len(&self) -> usize {
        match self {
            Self::Serial(stack) => stack.len(),
            Self::Parallel(stack) => stack.deque.len(),
        }
    }

    fn push(&mut self, work: Work) {
        match self {
            Self::Serial(stack) => stack.push(work),
            Self::Parallel(stack) => stack.push(work),
        }
    }

    fn pop_local(&mut self) -> Option<Work> {
        match self {
            Self::Serial(stack) => stack.pop(),
            Self::Parallel(stack) => stack.deque.pop(),
        }
    }

    fn pop_or_steal(&mut self) -> Option<Work> {
        match self {
            Self::Serial(stack) => stack.pop(),
            Self::Parallel(stack) => stack.pop(),
        }
    }
}

// Every streaming record observes cancellation. Keep this read-mostly
// flag out of the cache line modified by queue publication and parking.
// The aligned wrapper also reserves its trailing padding within the Arc.
#[cfg_attr(all(target_os = "linux", target_arch = "x86_64"), repr(align(64)))]
struct StopFlag(AtomicBool);

/// Batch stealing and the transition to idle share a lock. A producer
/// only takes it to wake an idle worker.
struct WorkerWake {
    idle_lock: Mutex<()>,
    idle_count: AtomicUsize,
    available: Condvar,
    threads: usize,
    stopped: StopFlag,
}

impl WorkerWake {
    fn new(threads: usize) -> WorkerWake {
        WorkerWake {
            idle_lock: Mutex::new(()),
            idle_count: AtomicUsize::new(0),
            available: Condvar::new(),
            threads,
            stopped: StopFlag(AtomicBool::new(false)),
        }
    }

    fn lock(&self) -> MutexGuard<'_, ()> {
        self.idle_lock.lock().unwrap_or_else(PoisonError::into_inner)
    }

    // Caller holds the idle lock.
    fn stop(&self) {
        self.stopped.0.store(true, AtomicOrdering::Release);
        self.available.notify_all();
    }

    fn is_stopped(&self) -> bool {
        self.stopped.0.load(AtomicOrdering::Acquire)
    }
}

/// A worker is responsible for descending into directories, updating the
/// ignore matchers, producing new work and invoking the caller's callback.
///
/// Note that a worker is *both* a producer and a consumer.
#[cfg(target_os = "linux")]
#[derive(Default)]
struct LinuxDirectoryBuffers {
    large_page: bool,
    page: Vec<u8>,
    names: Vec<u8>,
    prefix: Vec<LinuxRecord>,
    leaf_path: PathBuf,
    directory_prefix: Vec<u8>,
}

/// A worker is responsible for descending into directories, updating the
/// ignore matchers, producing new work and invoking the caller's callback.
/// Note that a worker is *both* a producer and a consumer.
struct Worker<'s> {
    ignore_path: PathBuf,
    #[cfg(target_os = "linux")]
    linux_buffers: LinuxDirectoryBuffers,
    #[cfg(target_os = "linux")]
    directory_paths: Vec<PathBuf>,
    #[cfg(target_os = "linux")]
    share_leaves: bool,
    /// The caller's callback.
    visitor: Box<dyn ParallelVisitor + 's>,
    /// A work-stealing stack of work to do.
    ///
    /// We use a stack instead of a channel because a stack lets us visit
    /// directories in depth first order. This can substantially reduce peak
    /// memory usage by keeping both the number of file paths and gitignore
    /// matchers in memory lower.
    stack: WorkerStack,
    /// Coordinates sleeping workers and traversal completion.
    wake: Arc<WorkerWake>,
    /// Number of submissions since the last wakeup.
    pending_notifications: usize,
    /// Start distributing a new directory's work before collecting a larger batch.
    initial_notifications: usize,
    /// Notify a peer after this many submissions, or at the end of a directory.
    notify_batch: usize,
    /// The maximum depth of directories to descend. A value of `0` means no
    /// descension at all.
    max_depth: Option<usize>,
    /// The minimum depth of directories to descend.
    min_depth: Option<usize>,
    /// The maximum size a searched file can be (in bytes). If a file exceeds
    /// this size it will be skipped.
    max_filesize: Option<u64>,
    /// Whether to follow symbolic links or not. When this is enabled, loop
    /// detection is performed.
    follow_links: bool,
    /// A file handle to skip, currently is either `None` or stdout, if it's
    /// a file and it has been requested to skip files identical to stdout.
    skip: Option<Arc<Handle>>,
    /// A predicate applied to dir entries. If true, the entry and all
    /// children will be skipped.
    filter: Option<Filter>,
    stop: Option<Stop>,
    keep_broken_links: bool,
    #[cfg(target_os = "linux")]
    serial_frontier: Option<Option<usize>>,
    #[cfg(target_os = "linux")]
    leaf_filter: Option<LinuxLeafFilter>,
    #[cfg(target_os = "linux")]
    leaf_type_mask: u16,
    #[cfg(target_os = "linux")]
    skip_directory_output: bool,
    #[cfg(target_os = "linux")]
    leaf_parts: bool,
    streaming: bool,
}

/// The parent page keeps this descriptor open during an inline descent.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy)]
struct LinuxEntryOrigin<'a> {
    parent: rustix::fd::BorrowedFd<'a>,
    basename: &'a std::ffi::CStr,
}

struct ReusableLeaf<'a> {
    path: &'a mut PathBuf,
    #[cfg(target_os = "linux")]
    parent: rustix::fd::BorrowedFd<'a>,
    #[cfg(target_os = "linux")]
    name: &'a std::ffi::CStr,
}

// Let small walks finish without faulting in the thread and work-stealing
// machinery. Bound the delay independently for wide, dense and deep trees.
#[cfg(target_os = "linux")]
struct Bootstrap<'a, 's> {
    frontier: usize,
    seed: usize,
    remaining: usize,
    launch: &'a mut dyn FnMut(&mut Worker<'s>),
}

impl<'s> Worker<'s> {
    #[cfg(target_os = "linux")]
    fn bootstrap(mut self, threads: Option<usize>, seed: usize, launch: &mut dyn FnMut(&mut Self)) {
        self.wake_on_panic(|worker| {
            // A short queue can still hide expensive directory reads. Sample
            // elapsed time only between directories in the serial prefix,
            // never per record or in the steady-state worker loop.
            let mut timer = threads.map(|_| std::time::Instant::now());
            const RECORD_BUDGET: usize = 512;
            let mut bootstrap = Bootstrap {
                frontier: threads.unwrap_or(1).min(16) * 2,
                seed,
                remaining: RECORD_BUDGET,
                launch,
            };
            // A chain of single children has no parallel work to steal.
            // Every queued child consumes at least one record of the budget.
            let mut prefix = 0;
            let mut window_start = 0;
            while let Some(work) = worker.get_work() {
                prefix += 1;
                if worker.run_one(work, None, Some(&mut bootstrap)).is_quit() {
                    worker.quit_now();
                    return;
                }
                if worker.wake.threads == 1 {
                    // Startup faults and parent rules can dominate the first
                    // directory. When most records did not enqueue work,
                    // measure sibling waits from the end of root processing.
                    if prefix == 1 && timer.is_some()
                        && RECORD_BUDGET - bootstrap.remaining > 2 * worker.stack.len()
                    {
                        timer = Some(std::time::Instant::now());
                        window_start = prefix;
                    } else if timer.is_some_and(|start| {
                        start.elapsed() >= std::time::Duration::from_micros(150)
                    }) {
                        timer = None;
                        bootstrap.frontier = 2;
                        if worker.stack.len() >= 2 {
                            (bootstrap.launch)(worker);
                        }
                    } else if timer.is_some() && prefix - window_start == 2 {
                        // Several quick listings can cumulatively exceed
                        // the launch latency even with no slow reads.
                        timer = Some(std::time::Instant::now());
                        window_start = prefix;
                    } else if threads.is_none() && prefix == 4 && worker.stack.len() != 0 {
                        (bootstrap.launch)(worker);
                    }
                }
                if worker.wake.threads > 1 {
                    worker.run_loop();
                    return;
                }
            }
        });
    }

    fn spawn<'scope>(self, scope: &'scope std::thread::Scope<'scope, '_>)
    where
        's: 'scope,
    {
        let wake = self.wake.clone();
        if let Err(error) = std::thread::Builder::new().spawn_scoped(scope, move || self.run()) {
            // The idle count includes the missing worker. Wake every
            // peer before the scope starts joining.
            let _idle = wake.lock();
            wake.stop();
            panic!("failed to spawn traversal worker: {error}");
        }
    }

    fn wake_on_panic(&mut self, run: impl FnOnce(&mut Self)) {
        if let Err(panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(self))) {
            self.quit_now();
            std::panic::resume_unwind(panic);
        }
    }

    fn run(mut self) {
        self.wake_on_panic(Self::run_loop);
    }

    /// Delivers entries until the work queues are empty or the walk stops.
    fn run_loop(&mut self) {
        while let Some(work) = self.get_work() {
            if self.notify_batch > 1 {
                self.initial_notifications = 8;
            }
            #[cfg(target_os = "linux")]
            let pending = match &self.stack {
                WorkerStack::Serial(stack) if self.leaf_parts => Some(stack.len()),
                _ => None,
            };
            let state = self.run_one(
                work,
                #[cfg(target_os = "linux")]
                None,
                #[cfg(target_os = "linux")]
                None,
            );
            #[cfg(target_os = "linux")]
            if let (Some(pending), WorkerStack::Serial(stack)) = (pending, &mut self.stack) {
                // Consume sibling directories in the filesystem's enumeration
                // order while keeping a bounded depth-first stack.
                stack[pending..].reverse();
            }
            if state.is_quit() {
                self.quit_now();
            } else if self.notify_batch > 1 {
                self.notify_pending();
            }
        }
    }

    fn run_one(
        &mut self,
        mut work: Work,
        #[cfg(target_os = "linux")] origin: Option<LinuxEntryOrigin<'_>>,
        #[cfg(target_os = "linux")] launch: Option<&mut Bootstrap<'_, 's>>,
    ) -> WalkState {
        if self.streaming && self.stop.as_ref().is_some_and(|stop| stop()) {
            return WalkState::Quit;
        }
        #[cfg(target_os = "linux")]
        if work.shared.is_some() {
            return self.run_shared(work);
        }
        let should_visit = self
            .min_depth
            .map(|min_depth| work.dent.depth() >= min_depth)
            .unwrap_or(true);

        // If the work is not a directory, then we can just execute the
        // caller's callback immediately and move on.
        if work.is_symlink() || !work.is_dir() {
            return if should_visit {
                self.visitor.visit(Ok(work.dent))
            } else {
                WalkState::Continue
            };
        }
        if let Some(err) = work.add_parents() {
            let state = self.visitor.visit(Err(err));
            if state.is_quit() {
                return state;
            }
        }

        let descend = if let Some(root_device) = work.root_device {
            match is_same_file_system(root_device, work.dent.path()) {
                Ok(true) => true,
                Ok(false) => false,
                Err(err) => {
                    let state = self.visitor.visit(Err(err));
                    if state.is_quit() {
                        return state;
                    }
                    false
                }
            }
        } else {
            true
        };

        // Try to read the directory first before we transfer ownership
        // to the provided closure. Do not unwrap it immediately, though,
        // as we may receive an `Err` value e.g. in the case when we do not
        // have sufficient read permissions to list the directory.
        // In that case we still want to provide the closure with a valid
        // entry before passing the error value.
        let depth = work.dent.depth();
        if self.streaming {
            #[cfg(target_os = "linux")]
            if let Some(limit) = self.serial_frontier {
                if self.max_depth == Some(depth) && limit.is_none_or(|max| max > depth) {
                    return self.run_serial_frontier(&work, limit.map(|max| max - depth));
                }
            }
            let visit_children = descend && self.max_depth.is_none_or(|m| depth < m);
            #[cfg(target_os = "linux")]
            return self.run_linux_directory(work, should_visit, visit_children, origin, launch);
            #[cfg(not(target_os = "linux"))]
            return self.run_streaming_directory(work, should_visit, visit_children);
        }
        if should_visit && descend && !self.follow_links && depth == 1
            && self.max_depth.is_none()
        {
            if let Some(state) = self.visitor.visit_boundary(
                work.dent.path(), DirectoryRules(work.ignore.clone()),
            ) {
                return state;
            }
        }
        let readdir = if descend && self.max_depth.is_none_or(|m| depth < m) {
            Some(work.read_dir())
        } else {
            work.add_ignore();
            None
        };
        if should_visit {
            let state = self.visitor.visit(Ok(work.dent));
            if !state.is_continue() {
                return state;
            }
        }
        if !descend {
            return WalkState::Skip;
        }

        let readdir = match readdir {
            Some(readdir) => readdir,
            None => return WalkState::Skip,
        };
        let readdir = match readdir {
            Ok(readdir) => readdir,
            Err(err) => {
                return self.visitor.visit(Err(err));
            }
        };

        if depth == 0 && self.visitor.preview_streaming_root() {
            let preview: Vec<_> = readdir.entries.iter().take(64)
                .filter_map(|e| Some((e.file_name(), e.file_type().ok()?))).collect();
            self.visitor.buffered_root(&mut preview.iter().map(|(n, t)| (n.as_os_str(), *t)));
        }
        for result in readdir.entries {
            let state = self.generate_work(
                &work.ignore,
                depth + 1,
                work.root_device,
                result,
            );
            if state.is_quit() {
                return state;
            }
        }
        for err in readdir.errors {
            let state = self.visitor.visit(Err(err));
            if state.is_quit() {
                return state;
            }
        }
        WalkState::Continue
    }

    #[cfg(target_os = "linux")]
    fn run_serial_frontier(&mut self, work: &Work, remaining: Option<usize>) -> WalkState {
        let depth = work.dent.depth();
        let walk = Walk::from_frontier(work.dent.path(), work.ignore.clone(), remaining);
        for result in walk {
            let result = result.map(|mut entry| {
                if let DirEntryInner::Walkdir(_, offset) = &mut entry.dent {
                    *offset = depth;
                }
                entry
            });
            if !result.as_ref().is_ok_and(|entry| self.min_depth.is_some_and(|min| entry.depth() < min))
                && self.visitor.visit(result).is_quit()
            {
                return WalkState::Quit;
            }
        }
        WalkState::Continue
    }

    #[cfg(target_os = "linux")]
    fn run_shared(&mut self, work: Work) -> WalkState {
        use rustix::fd::AsFd;
        use std::{ffi::CStr, os::unix::ffi::OsStringExt};

        const CHUNK: usize = 4;
        let shared = work.shared.unwrap();
        let depth = work.dent.depth() + 1;
        let mut path = work.dent.into_path().into_os_string().into_vec();
        if !path.is_empty() && !path.ends_with(b"/") {
            path.push(b'/');
        }
        let hidden = work.ignore.leaf_hidden_only();
        let rules = if hidden.is_none() { work.ignore.linux_leaf_rules(&path) } else { None };
        let hidden = hidden.or_else(|| rules.as_ref().and_then(LinuxLeafRules::hidden_only));
        let mut leaf = PathBuf::new();
        loop {
            // Queue publication already made the listing visible. The counter
            // only assigns disjoint slices, even if no peer takes the work.
            let start = shared.next.fetch_add(CHUNK, AtomicOrdering::Relaxed);
            if start >= shared.prefix.len() {
                return WalkState::Continue;
            }
            for (index, ty, ino) in shared.prefix[start..].iter().take(CHUNK) {
                if self.wake.is_stopped() {
                    return WalkState::Quit;
                }
                let name = CStr::from_bytes_with_nul(&shared.names[index.clone()]).unwrap();
                let state = self.visit_linux_record(
                    &work.ignore, &mut path, depth, work.root_device, &mut leaf,
                    shared.fd.as_fd(), name, *ty, *ino, true, hidden, rules.as_ref(),
                );
                if state.is_quit() {
                    return state;
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    fn run_linux_directory(
        &mut self,
        work: Work,
        should_visit: bool,
        visit_children: bool,
        origin: Option<LinuxEntryOrigin<'_>>,
        launch: Option<&mut Bootstrap<'_, 's>>,
    ) -> WalkState {
        // An inline descent may need its own page. Reuse the page across
        // siblings when the worker is back at the same recursion level.
        let mut buffers = std::mem::take(&mut self.linux_buffers);
        let state = self.run_linux_directory_buffered(
            work, should_visit, visit_children, origin, &mut buffers, launch,
        );
        self.linux_buffers = buffers;
        state
    }

    #[cfg(target_os = "linux")]
    fn run_linux_directory_buffered(
        &mut self,
        mut work: Work,
        should_visit: bool,
        visit_children: bool,
        origin: Option<LinuxEntryOrigin<'_>>,
        buffers: &mut LinuxDirectoryBuffers,
        mut launch: Option<&mut Bootstrap<'_, 's>>,
    ) -> WalkState {
        use rustix::fs::RawDir;
        use std::{ffi::CStr, os::unix::ffi::OsStrExt};

        let depth = work.dent.depth();
        let fd = visit_children.then(|| work.open_listing(origin));
        let (mut fd, open_error) = match fd {
            Some(Ok(fd)) => (Some(fd), None),
            Some(Err(error)) => (None, Some(error)),
            None => (None, None),
        };

        // Stage a bounded prefix only when a complete listing can replace
        // individual probes for ignore files. Large dirs keep using probes.
        let LinuxDirectoryBuffers {
            large_page, page, names, prefix, leaf_path, directory_prefix,
        } = buffers;
        names.clear();
        prefix.clear();
        let mut entries = fd.as_ref().map(|fd| {
            // Reuse a larger read across ordinary queued listings. An
            // inline overflow descent still holds its parent's page, so
            // keep the smaller allocation at every recursive level.
            page.reserve(if *large_page { 32 * 1024 } else { 8192 });
            RawDir::new(fd, page.spare_capacity_mut())
        });
        let mut complete = false;
        let mut read_error = None;
        if let Some(cursor) = entries.as_mut() {
            if !self.follow_links && self.stop.is_none() && work.ignore.has_any_ignore_rules() {
                while prefix.len() < 128 && names.len() < 8192 {
                    if self.wake.is_stopped() {
                        return WalkState::Quit;
                    }
                    match cursor.next() {
                        Some(Ok(entry)) => {
                            let name = entry.file_name();
                            if name == c"." || name == c".." {
                                continue;
                            }
                            let start = names.len();
                            names.extend_from_slice(name.to_bytes_with_nul());
                            prefix.push((start..names.len(), entry.file_type(), entry.ino()));
                        }
                        Some(Err(rustix::io::Errno::INTR)) => continue,
                        Some(Err(error)) => {
                            read_error = Some(error);
                            break;
                        }
                        None => {
                            complete = true;
                            break;
                        }
                    }
                }
            }
            // Case-folding filesystems can resolve a differently spelled
            // name, so ambiguous directory entries require ordinary probes.
            let loaded = if complete && prefix.iter().all(|(index, _, _)| {
                let name = &names[index.start..index.end - 1];
                name.is_ascii()
                    && !(name.starts_with(b".") && name.iter().any(u8::is_ascii_uppercase))
            }) {
                Some(work.ignore.add_child_with_complete_names(
                    work.dent.path(),
                    prefix.iter().map(|(index, _, _)| {
                        OsStr::from_bytes(&names[index.start..index.end - 1])
                    }),
                ))
            } else if self.follow_links {
                Some(work.ignore.add_child(work.dent.path()))
            } else if work.ignore.has_any_ignore_rules() {
                Some(work.ignore.add_child_with_possible_reuse(work.dent.path()))
            } else {
                None
            };
            if let Some((ignore, error)) = loaded {
                if error.as_ref().is_some_and(Error::descriptor_exhausted) {
                    match work.retry_listing(fd.take().unwrap(), origin, self.follow_links) {
                        Ok(reopened) => {
                            fd = Some(reopened);
                            entries = fd.as_ref().map(|opened| {
                                RawDir::new(opened, page.spare_capacity_mut())
                            });
                            prefix.clear();
                            complete = false;
                            read_error = None;
                        }
                        Err(err) => return self.visitor.visit(Err(
                            err.with_path(work.dent.path()).with_depth(depth),
                        )),
                    }
                } else {
                    work.ignore = ignore;
                    work.dent.err = error;
                }
            }
        }
        // The CLI consumes a borrowed entry synchronously. Rotate that
        // entry's allocation into the active prefix and release the previous
        // scratch allocation to the child path pool. Owning visitors still
        // require a separate prefix before the entry leaves this worker.
        use std::os::unix::ffi::OsStringExt;
        let borrowed = if should_visit && !self.skip_directory_output {
            self.visitor.visit_borrowed_linux_directory(&work.dent)
        } else {
            Some(WalkState::Continue)
        };
        let directory_len = work.dent.path().as_os_str().len();
        if let Some(state) = borrowed {
            if !state.is_continue() {
                return state;
            }
            // Share only bounded, fully enumerated listings. Never queue a
            // second directory handle behind other pending work. A helper can
            // take four records at a time without moving the directory cursor.
            if self.share_leaves
                && complete
                && prefix.len() >= 32
                && self.wake.threads > 1
                && self.stack.len() == 0
                && self.max_filesize.is_none()
                && self.filter.is_none()
                && self.skip.is_none()
                && !log::log_enabled!(log::Level::Debug)
                && prefix.iter().all(|e| e.1 == rustix::fs::FileType::RegularFile)
            {
                work.shared = Some(Arc::new(SharedLeaves {
                    fd: fd.take().unwrap(),
                    names: std::mem::take(names),
                    prefix: std::mem::take(prefix),
                    next: AtomicUsize::new(0),
                }));
                for _ in 1..self.wake.threads.min(4) {
                    self.send(work.clone());
                }
                self.notify_pending();
                return self.run_shared(work);
            }
            let path = work.dent.into_path().into_os_string().into_vec();
            let spare = std::mem::replace(directory_prefix, path);
            if self.directory_paths.len() < 64 && (1..=4096).contains(&spare.capacity()) {
                self.directory_paths.push(PathBuf::from(std::ffi::OsString::from_vec(spare)));
            }
        } else {
            directory_prefix.clear();
            directory_prefix.extend_from_slice(work.dent.path().as_os_str().as_bytes());
            let (state, path) = self.visitor.visit_linux_directory(work.dent);
            if !state.is_continue() {
                return state;
            }
            if let Some(path) = path {
                if self.directory_paths.len() < 64 && path.capacity() <= 4096 {
                    self.directory_paths.push(path);
                }
            }
        }
        fn directory_path(prefix: &[u8], length: usize) -> &Path {
            Path::new(OsStr::from_bytes(&prefix[..length]))
        }

        if let Some(error) = open_error {
            return self.visitor.visit(Err(
                Error::Io(error.into())
                    .with_path(directory_path(directory_prefix, directory_len))
                    .with_depth(depth),
            ));
        }
        let (Some(mut entries), Some(fd)) = (entries, fd.as_ref()) else {
            return WalkState::Continue;
        };
        let parent = rustix::fd::AsFd::as_fd(fd);
        if !directory_prefix.is_empty() && !directory_prefix.ends_with(b"/") {
            directory_prefix.push(b'/');
        }

        let leaf_parts = self.leaf_parts
            && !log::log_enabled!(log::Level::Debug)
            && self.max_filesize.is_none()
            && self.filter.is_none()
            && self.skip.is_none();
        let hidden_only = leaf_parts.then(|| work.ignore.leaf_hidden_only()).flatten();
        let leaf_rules = if leaf_parts && hidden_only.is_none() {
            work.ignore.linux_leaf_rules(directory_prefix)
        } else {
            None
        };
        let hidden_only =
            hidden_only.or_else(|| leaf_rules.as_ref().and_then(LinuxLeafRules::hidden_only));

        // The first two children otherwise start the entire pool. On wide
        // roots, distribute one directory per worker plus a spare before
        // reading file contents. Only rearrange the already classified prefix.
        // Ignored children still pass through visit_linux_record. Limit the
        // wait to the staged directories even if some never reach the queue.
        if depth == 0 {
            if let Some(start) = launch.as_mut().filter(|s| s.seed > 0) {
                let target = start.seed;
                if prefix.iter().filter(|e| e.1 == rustix::fs::FileType::Directory)
                    .take(target).count() == target
                {
                    let mut next = 0;
                    for i in 0..prefix.len() {
                        if prefix[i].1 == rustix::fs::FileType::Directory {
                            prefix.swap(next, i);
                            next += 1;
                        }
                    }
                    start.frontier = target;
                    start.remaining = next;
                }
            }
        }
        let mut prefix = prefix.iter();
        loop {
            if self.wake.is_stopped() {
                return WalkState::Quit;
            }
            let raw;
            let (name, ty, ino) = if let Some((index, ty, ino)) = prefix.next() {
                (CStr::from_bytes_with_nul(&names[index.clone()]).unwrap(), *ty, *ino)
            } else {
                if let Some(error) = read_error {
                    return self.visitor.visit(Err(
                        Error::Io(error.into())
                            .with_path(directory_path(directory_prefix, directory_len))
                            .with_depth(depth + 1),
                    ));
                }
                if complete {
                    break;
                }
                let Some(result) = entries.next() else { break };
                if self.stop.as_ref().is_some_and(|stop| stop()) {
                    return WalkState::Quit;
                }
                raw = match result {
                    Ok(entry) => entry,
                    Err(rustix::io::Errno::INTR) => continue,
                    Err(error) => return self.visitor.visit(Err(
                        Error::Io(error.into())
                            .with_path(directory_path(directory_prefix, directory_len))
                            .with_depth(depth + 1),
                    )),
                };
                let name = raw.file_name();
                if name == c"." || name == c".." {
                    continue;
                }
                (name, raw.file_type(), raw.ino())
            };
            let state = self.visit_linux_record(
                &work.ignore, directory_prefix, depth + 1, work.root_device, leaf_path,
                parent, name, ty, ino, leaf_parts, hidden_only, leaf_rules.as_ref(),
            );
            if state.is_quit() {
                return state;
            }
            // Release the frontier while this directory is still being read.
            // The caller retains the descriptor, visitor and raw directory page.
            if let Some(start) = launch.take_if(|state| {
                state.remaining = state.remaining.saturating_sub(1);
                let pending = self.stack.len();
                pending >= state.frontier || (pending > 1 && state.remaining == 0)
            }) {
                (start.launch)(self);
            }
        }
        WalkState::Continue
    }

    #[cfg(target_os = "linux")]
    #[inline(always)]
    fn visit_linux_record(
        &mut self,
        ignore: &Ignore,
        directory_prefix: &mut Vec<u8>,
        depth: usize,
        root_device: Option<u64>,
        leaf_path: &mut PathBuf,
        parent: rustix::fd::BorrowedFd<'_>,
        basename: &std::ffi::CStr,
        ty: rustix::fs::FileType,
        ino: u64,
        leaf_parts: bool,
        hidden_only: Option<bool>,
        leaf_rules: Option<&LinuxLeafRules<'_>>,
    ) -> WalkState {
        use rustix::fs::FileType;
        use std::os::unix::ffi::OsStrExt;

        let name = basename.to_bytes();
        let os_name = OsStr::from_bytes(name);
        let reuse = ty != FileType::Directory
            && ty != FileType::Unknown
            && !(self.follow_links && ty == FileType::Symlink);
        if reuse
            && ((self.leaf_type_mask != u16::MAX
                && self.leaf_type_mask & linux_leaf_type_bit(ty) == 0)
                || self.leaf_filter.as_ref().is_some_and(|matches| !matches(os_name, ty)))
        {
            return WalkState::Continue;
        }
        if reuse && leaf_parts {
            let hidden = name.starts_with(b".");
            let skipped = if let Some(hide) = hidden_only {
                hide && hidden
            } else if let Some(skipped) =
                leaf_rules.and_then(|rules| rules.skips_basename(name, hidden))
            {
                skipped
            } else {
                let prefix_len = directory_prefix.len();
                directory_prefix.extend_from_slice(name);
                let path = Path::new(OsStr::from_bytes(directory_prefix));
                let skipped = match leaf_rules {
                    Some(rules) => rules.skips(directory_prefix, name, hidden, false),
                    None => ignore.skips_linux_leaf(path, hidden, &mut self.ignore_path),
                };
                directory_prefix.truncate(prefix_len);
                skipped
            };
            if skipped || self.min_depth.is_some_and(|minimum| depth < minimum) {
                return WalkState::Continue;
            }
            if let Some(state) =
                self.visitor.visit_linux_leaf_parts(directory_prefix, basename, ty, depth, parent)
            {
                return state;
            }
        }
        self.visit_linux_owned_entry(
            ignore, directory_prefix, depth, root_device, leaf_path, parent, basename, ty, ino, reuse, leaf_rules,
        )
    }

    #[cfg(target_os = "linux")]
    #[inline(never)]
    fn visit_linux_owned_entry(
        &mut self,
        ignore: &Ignore,
        directory_prefix: &[u8],
        depth: usize,
        root_device: Option<u64>,
        leaf_path: &mut PathBuf,
        parent: rustix::fd::BorrowedFd<'_>,
        basename: &std::ffi::CStr,
        ty: rustix::fs::FileType,
        ino: u64,
        reuse: bool,
        leaf_rules: Option<&LinuxLeafRules<'_>>,
    ) -> WalkState {
        use rustix::fs::FileType;
        use std::os::unix::ffi::OsStringExt;

        let name = basename.to_bytes();
        // Directory entries contain a single basename. Appending bytes to
        // the prepared prefix avoids parsing the same parent for each leaf.
        let mut path = if reuse {
            std::mem::take(leaf_path).into_os_string().into_vec()
        } else if ty == FileType::Directory {
            self.directory_paths.pop().unwrap_or_default().into_os_string().into_vec()
        } else {
            Vec::new()
        };
        path.clear();
        // Leave room for the separator when a directory becomes the prefix.
        path.reserve(directory_prefix.len() + name.len() + usize::from(ty == FileType::Directory));
        path.extend_from_slice(directory_prefix);
        path.extend_from_slice(name);
        let mut checked_directory = false;
        if ty == FileType::Directory {
            if let Some(skip) = leaf_rules.and_then(|rules| rules.skips_directory(&path, name)) {
                if skip {
                    if path.capacity() <= 4096 && self.directory_paths.len() < 64 {
                        self.directory_paths.push(PathBuf::from(std::ffi::OsString::from_vec(path)));
                    }
                    return WalkState::Continue;
                }
                checked_directory = true;
            }
        }
        let path = PathBuf::from(std::ffi::OsString::from_vec(path));
        let dent = if ty == FileType::Unknown {
            match DirEntryRaw::from_symlink(depth, &path) {
                Ok(dent) => dent,
                Err(err) => return self.visitor.visit(Err(err)),
            }
        } else {
            DirEntryRaw { path, ty: EntryType::Linux(ty), follow_link: false, depth, ino }
        };
        let leaf = reuse.then_some(ReusableLeaf { path: leaf_path, parent, name: basename });
        self.generate_entry(
            ignore, depth, root_device, dent, leaf, checked_directory,
            Some(LinuxEntryOrigin { parent, basename }),
        )
    }

    #[cfg(not(target_os = "linux"))]
    fn run_streaming_directory(
        &mut self,
        mut work: Work,
        should_visit: bool,
        visit_children: bool,
    ) -> WalkState {
        let depth = work.dent.depth();
        let entries = visit_children.then(|| fs::read_dir(work.dent.path()));
        if entries.as_ref().is_some_and(Result::is_ok) {
            work.add_streaming_ignore(self.follow_links);
        }
        // Retain a path only when an I/O diagnostic needs the directory name.
        let directory = work.dent.path().to_path_buf();
        if should_visit {
            let state = self.visitor.visit(Ok(work.dent));
            if !state.is_continue() {
                return state;
            }
        }
        let Some(entries) = entries else { return WalkState::Continue };
        let entries = match entries {
            Ok(entries) => entries,
            Err(err) => {
                return self
                    .visitor
                    .visit(Err(Error::from(err).with_path(directory).with_depth(depth)));
            }
        };
        for result in entries {
            if self.wake.is_stopped() || self.stop.as_ref().is_some_and(|stop| stop()) {
                return WalkState::Quit;
            }
            let state = match result {
                Ok(entry) => self.generate_work(&work.ignore, depth + 1, work.root_device, entry),
                Err(err) => self
                    .visitor
                    .visit(Err(Error::from(err).with_path(&directory).with_depth(depth + 1))),
            };
            if state.is_quit() {
                return state;
            }
        }
        WalkState::Continue
    }

    /// Decides whether to submit the given directory entry as a file to
    /// search.
    ///
    /// If the entry is a path that should be ignored, then this is a no-op.
    /// Otherwise, the entry is pushed on to the queue. (The actual execution
    /// of the callback happens in `run_one`.)
    ///
    /// If an error occurs while reading the entry, then it is sent to the
    /// caller's callback.
    ///
    /// `ig` is the `Ignore` matcher for the parent directory. `depth` should
    /// be the depth of this entry. `result` should be the item yielded by
    /// a directory iterator.
    fn generate_work(
        &mut self,
        ig: &Ignore,
        depth: usize,
        root_device: Option<u64>,
        fs_dent: fs::DirEntry,
    ) -> WalkState {
        match DirEntryRaw::from_entry(depth, &fs_dent) {
            Ok(dent) => self.generate_entry(
                ig, depth, root_device, dent, None, false,
                #[cfg(target_os = "linux")]
                None,
            ),
            Err(err) => self.visitor.visit(Err(err)),
        }
    }

    fn generate_entry(
        &mut self,
        ig: &Ignore,
        depth: usize,
        root_device: Option<u64>,
        raw: DirEntryRaw,
        reusable_leaf: Option<ReusableLeaf<'_>>,
        checked_directory: bool,
        #[cfg(target_os = "linux")] origin: Option<LinuxEntryOrigin<'_>>,
    ) -> WalkState {
        let is_symlink = raw.ty.is_symlink();
        let mut dent = DirEntry::new_raw(raw, None);
        if self.follow_links && is_symlink {
            let path = dent.path().to_path_buf();
            dent = match DirEntryRaw::from_path(depth, path, true) {
                Ok(dent) => DirEntry::new_raw(dent, None),
                Err(err)
                    if self.keep_broken_links
                        && err
                            .io_error()
                            .is_some_and(|cause| cause.kind() == std::io::ErrorKind::NotFound) =>
                {
                    dent
                }
                Err(err) => {
                    // The link can't be followed, but if the ignore rules
                    // match the link itself, it must not be reported.
                    if should_skip_entry(ig, &dent, &mut self.ignore_path) {
                        return WalkState::Continue;
                    }
                    return self.visitor.visit(Err(err));
                }
            };
            if dent.is_dir() {
                if let Err(err) = check_symlink_loop(ig, dent.path(), depth) {
                    return self.visitor.visit(Err(err));
                }
            }
        }
        // N.B. See analogous call in the single-threaded implementation about
        // why it's important for this to come before the checks below.
        if !checked_directory && should_skip_entry(ig, &dent, &mut self.ignore_path) {
            if let Some(leaf) = reusable_leaf {
                *leaf.path = dent.into_path();
            }
            return WalkState::Continue;
        }
        if let Some(ref stdout) = self.skip {
            let is_stdout = match path_equals(&dent, stdout) {
                Ok(is_stdout) => is_stdout,
                Err(err) => return self.visitor.visit(Err(err)),
            };
            if is_stdout {
                return WalkState::Continue;
            }
        }
        let should_skip_filesize =
            if self.max_filesize.is_some() && !dent.is_dir() {
                skip_filesize(
                    self.max_filesize.unwrap(),
                    dent.path(),
                    &dent.metadata().ok(),
                )
            } else {
                false
            };
        let should_skip_filtered =
            if let Some(Filter(predicate)) = &self.filter {
                !predicate(&dent)
            } else {
                false
            };
        if !should_skip_filesize && !should_skip_filtered {
            if self.streaming && !dent.is_dir() {
                if !self.min_depth.is_none_or(|min| depth >= min) {
                    return WalkState::Continue;
                }
                if let Some(leaf) = reusable_leaf {
                    #[cfg(target_os = "linux")]
                    let (state, path) =
                        self.visitor.visit_linux_leaf(dent, leaf.parent, leaf.name);
                    #[cfg(not(target_os = "linux"))]
                    let (state, path) = self.visitor.visit_reusable_leaf(dent);
                    if let Some(path) = path {
                        *leaf.path = path;
                    }
                    return state;
                }
                return self.visitor.visit(Ok(dent));
            }
            let work = Work {
                #[cfg(target_os = "linux")]
                shared: None,
                dent,
                ignore: ig.clone(),
                root_device,
            };
            if self.streaming && self.stack.len() >= 64 {
                #[cfg(target_os = "linux")]
                let origin = origin.filter(|_| !self.follow_links && root_device.is_none());
                return self.run_one(
                    work,
                    #[cfg(target_os = "linux")]
                    origin,
                    #[cfg(target_os = "linux")]
                    None,
                );
            }
            self.send(work);
        }
        WalkState::Continue
    }

    /// Returns the next directory to descend into.
    ///
    /// If all work has been exhausted, then this returns None. The worker
    /// should then subsequently quit.
    fn get_work(&mut self) -> Option<Work> {
        let next = self.stack.pop_local();
        if self.wake.is_stopped() {
            return None;
        }
        if self.wake.threads == 1 || next.is_some() {
            return next;
        }

        let mut idle = self.wake.lock();
        self.wake.idle_count.fetch_add(1, AtomicOrdering::AcqRel);
        let result = loop {
            if self.wake.is_stopped() {
                break None;
            }
            if let Some(work) = self.stack.pop_or_steal() {
                break Some(work);
            }
            if self.wake.idle_count.load(AtomicOrdering::Relaxed) == self.wake.threads {
                self.wake.stop();
                break None;
            }
            idle = self
                .wake
                .available
                .wait(idle)
                .unwrap_or_else(PoisonError::into_inner);
        };
        let was_idle = self.wake.idle_count.fetch_sub(1, AtomicOrdering::AcqRel);
        if result.is_some() && was_idle > 1
            && (self.notify_batch == 1 || self.stack.len() != 0)
        {
            // A batch steal may have made more work available here.
            self.wake.available.notify_one();
        }
        result
    }

    fn quit_now(&self) {
        let _idle = self.wake.lock();
        self.wake.stop();
    }

    fn send(&mut self, work: Work) {
        self.stack.push(work);
        if self.wake.threads == 1 {
            return;
        }
        self.pending_notifications += 1;
        if self.initial_notifications > 0 {
            self.initial_notifications -= 1;
            self.notify_pending();
        } else if self.pending_notifications >= self.notify_batch {
            self.notify_pending();
        }
    }

    fn notify_pending(&mut self) {
        if self.pending_notifications == 0 {
            return;
        }
        self.pending_notifications = 0;
        // The read-modify-write publishes the pushes to a worker that marks
        // itself idle afterward. If a worker is already idle, acquiring the
        // lock prevents a notification between its queue check and sleep.
        if self.wake.idle_count.fetch_or(0, AtomicOrdering::AcqRel) != 0 {
            let _idle = self.wake.lock();
            if self.wake.idle_count.load(AtomicOrdering::Relaxed) != 0 {
                self.wake.available.notify_one();
            }
        }
    }
}

impl<'s> Drop for Worker<'s> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.quit_now();
        }
    }
}

fn check_symlink_loop(
    ig_parent: &Ignore,
    child_path: &Path,
    child_depth: usize,
) -> Result<(), Error> {
    let hchild = Handle::from_path(child_path).map_err(|err| {
        Error::from(err).with_path(child_path).with_depth(child_depth)
    })?;
    // Note that this deliberately does not stop at the root of the
    // traversal. A symlink resolving to a directory *above* the root is also
    // a loop, since the target contains the root, so descending into it leads
    // back to the root. Stopping early means such a symlink looks like an
    // ordinary directory on the first crossing and is only caught on the
    // second, after everything above the root has already been walked once.
    // The base matcher is excluded: it is not a directory in the traversal
    // and its path may be empty.
    for ig in ig_parent.parents().take_while(|ig| !ig.is_root()) {
        let h = Handle::from_path(ig.path()).map_err(|err| {
            Error::from(err).with_path(child_path).with_depth(child_depth)
        })?;
        if hchild == h {
            return Err(Error::Loop {
                ancestor: ig.path().to_path_buf(),
                child: child_path.to_path_buf(),
            }
            .with_depth(child_depth));
        }
    }
    Ok(())
}

// Before calling this function, make sure that you ensure that is really
// necessary as the arguments imply a file stat.
fn skip_filesize(
    max_filesize: u64,
    path: &Path,
    ent: &Option<Metadata>,
) -> bool {
    let filesize = match *ent {
        Some(ref md) => Some(md.len()),
        None => None,
    };

    if let Some(fs) = filesize {
        if fs > max_filesize {
            log::debug!("ignoring {}: {} bytes", path.display(), fs);
            true
        } else {
            false
        }
    } else {
        false
    }
}

fn should_skip_entry(
    ig: &Ignore,
    dent: &DirEntry,
    ignore_path: &mut PathBuf,
) -> bool {
    let m = ig.matched_dir_entry(dent, ignore_path);
    if m.is_ignore() {
        log::debug!("ignoring {}: {:?}", dent.path().display(), m);
        true
    } else if m.is_whitelist() {
        log::debug!("whitelisting {}: {:?}", dent.path().display(), m);
        false
    } else {
        false
    }
}

/// Returns a handle to stdout for filtering search.
///
/// A handle is returned if and only if stdout is being redirected to a file.
/// The handle returned corresponds to that file.
///
/// This can be used to ensure that we do not attempt to search a file that we
/// may also be writing to.
fn stdout_handle() -> Option<Handle> {
    let h = match Handle::stdout() {
        Err(_) => return None,
        Ok(h) => h,
    };
    if !is_regular_file(h.as_file()) {
        return None;
    }
    Some(h)
}

/// Returns true if and only if the given file is a regular file on disk.
///
/// On Windows, std reports pipes as regular files, so we check the handle
/// type first. Otherwise, when stdout is a pipe (which is the common case
/// when another program runs ripgrep), every file we search is opened one
/// extra time in `path_equals` just to compare it with stdout.
fn is_regular_file(file: &fs::File) -> bool {
    #[cfg(windows)]
    {
        if !winapi_util::file::typ(file).is_ok_and(|typ| typ.is_disk()) {
            return false;
        }
    }
    file.metadata().is_ok_and(|md| md.is_file())
}

/// Returns true if and only if the given directory entry is believed to be
/// equivalent to the given handle. If there was a problem querying the path
/// for information to determine equality, then that error is returned.
fn path_equals(dent: &DirEntry, handle: &Handle) -> Result<bool, Error> {
    #[cfg(unix)]
    fn never_equal(dent: &DirEntry, handle: &Handle) -> bool {
        dent.ino() != Some(handle.ino())
    }

    #[cfg(not(unix))]
    fn never_equal(_: &DirEntry, _: &Handle) -> bool {
        false
    }

    // If we know for sure that these two things aren't equal, then avoid
    // the costly extra stat call to determine equality.
    if dent.is_stdin() || never_equal(dent, handle) {
        return Ok(false);
    }
    Handle::from_path(dent.path()).map(|h| &h == handle).map_err(|err| {
        Error::Io(err).with_depth(dent.depth()).with_path(dent.path())
    })
}

/// Returns true if the given walkdir entry corresponds to a directory.
///
/// This is normally just `dent.file_type().is_dir()`, but when we aren't
/// following symlinks, the root directory entry may be a symlink to a
/// directory that we *do* follow---by virtue of it being specified by the user
/// explicitly. In that case, we need to follow the symlink and query whether
/// it's a directory or not. But we only do this for root entries to avoid an
/// additional stat check in most cases.
fn walkdir_is_dir(dent: &walkdir::DirEntry) -> bool {
    if dent.file_type().is_dir() {
        return true;
    }
    if !dent.file_type().is_symlink() || dent.depth() > 0 {
        return false;
    }
    dent.path().metadata().ok().map_or(false, |md| md.file_type().is_dir())
}

/// Returns true if and only if the given path is on the same device as the
/// given root device.
fn is_same_file_system(root_device: u64, path: &Path) -> Result<bool, Error> {
    let dent_device =
        device_num(path).map_err(|err| Error::Io(err).with_path(path))?;
    Ok(root_device == dent_device)
}

#[cfg(unix)]
fn device_num<P: AsRef<Path>>(path: P) -> io::Result<u64> {
    use std::os::unix::fs::MetadataExt;

    path.as_ref().metadata().map(|md| md.dev())
}

#[cfg(windows)]
fn device_num<P: AsRef<Path>>(path: P) -> io::Result<u64> {
    use winapi_util::{Handle, file};

    let h = Handle::from_path_any(path)?;
    file::information(h).map(|info| info.volume_serial_number())
}

#[cfg(not(any(unix, windows)))]
fn device_num<P: AsRef<Path>>(_: P) -> io::Result<u64> {
    Err(io::Error::new(
        io::ErrorKind::Other,
        "walkdir: same_file_system option not supported on this platform",
    ))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::fs::{self, File};
    use std::io::Write;
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    use super::{DirEntry, WalkBuilder, WalkState};
    use crate::tests::TempDir;

    #[test]
    fn opted_in_worker_runs_on_the_caller_thread() {
        let dir = tmpdir();
        wfile(dir.path().join("file"), "content");
        let caller = std::thread::current().id();
        let entries = Mutex::new(0);
        WalkBuilder::new(dir.path()).threads(1).build_parallel().run_with_caller(|| {
            let entries = &entries;
            Box::new(move |entry| {
                entry.unwrap();
                assert_eq!(std::thread::current().id(), caller);
                *entries.lock().unwrap() += 1;
                WalkState::Continue
            })
        });
        assert_eq!(entries.into_inner().unwrap(), 2);
    }

    #[test]
    fn serial_preview_reuses_only_intermediate_matchers() {
        let temp = tmpdir();
        let root = temp.path();
        fs::create_dir(root.join(".git")).unwrap();
        wfile(root.join(".gitignore"), "/left/outer/inner/vcs.txt\n");
        for name in ["left", "right"] {
            let subtree = root.join(name).join("outer");
            for child in ["inner", "skipped"] {
                fs::create_dir_all(subtree.join(child)).unwrap();
                for leaf in ["keep.txt", "vcs.txt", "local.txt"] {
                    wfile(subtree.join(child).join(leaf), "");
                }
            }
            wfile(subtree.join(".ignore"), "local.txt\n");
        }

        let roots = [root.join("left"), root.join("right")];
        let collect = |preview, min_depth| {
            let mut files: Vec<_> = WalkBuilder::from_iter(&roots)
                .preview_directory_ignore_names(preview)
                .min_depth(min_depth)
                .filter_entry(|entry| entry.file_name() != "skipped")
                .build()
                .map(|entry| entry.unwrap())
                .filter(|entry| !entry.is_dir())
                .map(DirEntry::into_path)
                .collect();
            files.sort();
            files
        };
        for depth in [None, Some(1), Some(2)] {
            assert_eq!(collect(true, depth), collect(false, depth));
        }
        let paths = collect(true, None);
        assert!(paths.contains(&root.join("left/outer/inner/keep.txt")));
        assert!(!paths.contains(&root.join("left/outer/inner/vcs.txt")));
        assert!(paths.contains(&root.join("right/outer/inner/vcs.txt")));
        assert!(!paths.contains(&root.join("right/outer/inner/local.txt")));
        assert!(!paths.contains(&root.join("right/outer/skipped/keep.txt")));
    }

    #[test]
    fn parked_workers_wake_on_work_and_quit() {
        use super::{
            FnVisitorImp, IgnoreBuilder, Stack, Work, Worker, WorkerWake,
        };
        use std::{
            sync::mpsc,
            thread,
            time::{Duration, Instant},
        };

        let transitions = [(true, true), (false, true)]
            .into_iter()
            .chain(std::iter::repeat_n((true, false), 16));
        for (notify_batch, publish, wait_until_idle) in [1, 32].into_iter().flat_map(|batch| {
            transitions.clone().map(move |(publish, wait)| (batch, publish, wait))
        }) {
            let wake = Arc::new(WorkerWake::new(2));
            let make_worker = |stack| Worker {
                ignore_path: Default::default(),
                #[cfg(target_os = "linux")]
                linux_buffers: Default::default(),
                #[cfg(target_os = "linux")]
                directory_paths: Vec::new(),
                #[cfg(target_os = "linux")]
                share_leaves: false,
                visitor: Box::new(FnVisitorImp {
                    visitor: Box::new(|_| WalkState::Continue),
                }),
                stack: super::WorkerStack::Parallel(stack),
                wake: wake.clone(),
                pending_notifications: 0,
                initial_notifications: 0,
                notify_batch,
                max_depth: None,
                min_depth: None,
                max_filesize: None,
                follow_links: false,
                skip: None,
                filter: None,
                stop: None,
                keep_broken_links: false,
                #[cfg(target_os = "linux")]
                serial_frontier: None,
                #[cfg(target_os = "linux")]
                leaf_filter: None,
                #[cfg(target_os = "linux")]
                leaf_type_mask: u16::MAX,
                #[cfg(target_os = "linux")]
                skip_directory_output: false,
                #[cfg(target_os = "linux")]
                leaf_parts: false,
                streaming: false,
            };
            let mut stacks = Stack::new_for_each_thread(2, vec![]).into_iter();
            let mut parked = make_worker(stacks.next().unwrap());
            let mut producer = make_worker(stacks.next().unwrap());
            thread::scope(|scope| {
                let (done, result) = mpsc::channel();
                scope.spawn(move || {
                    done.send(parked.get_work().is_some()).unwrap();
                });
                let deadline = Instant::now() + Duration::from_secs(5);
                let registered = loop {
                    if !wait_until_idle
                        || wake.idle_count.load(super::AtomicOrdering::Acquire) == 1
                    {
                        break true;
                    }
                    if Instant::now() >= deadline {
                        break false;
                    }
                    thread::yield_now();
                };
                if registered && publish {
                    producer.send(Work {
                        #[cfg(target_os = "linux")]
                        shared: None,
                        dent: DirEntry::new_stdin(),
                        ignore: IgnoreBuilder::new().build(),
                        root_device: None,
                    });
                    producer.notify_pending();
                } else {
                    producer.quit_now();
                }
                let received = result.recv_timeout(Duration::from_secs(5));
                producer.quit_now();
                assert!(registered, "worker did not register as idle");
                assert_eq!(received.unwrap(), publish);
            });
        }
    }

    fn wfile<P: AsRef<Path>>(path: P, contents: &str) {
        let mut file = File::create(path).unwrap();
        file.write_all(contents.as_bytes()).unwrap();
    }

    fn wfile_size<P: AsRef<Path>>(path: P, size: u64) {
        let file = File::create(path).unwrap();
        file.set_len(size).unwrap();
    }

    #[cfg(unix)]
    fn symlink<P: AsRef<Path>, Q: AsRef<Path>>(src: P, dst: Q) {
        use std::os::unix::fs::symlink;
        symlink(src, dst).unwrap();
    }

    fn mkdirp<P: AsRef<Path>>(path: P) {
        fs::create_dir_all(path).unwrap();
    }

    fn normal_path(unix: &str) -> String {
        if cfg!(windows) { unix.replace("\\", "/") } else { unix.to_string() }
    }

    fn walk_collect(prefix: &Path, builder: &WalkBuilder) -> Vec<String> {
        let mut paths = vec![];
        for result in builder.build() {
            let dent = match result {
                Err(_) => continue,
                Ok(dent) => dent,
            };
            let path = dent.path().strip_prefix(prefix).unwrap();
            if path.as_os_str().is_empty() {
                continue;
            }
            paths.push(normal_path(path.to_str().unwrap()));
        }
        paths.sort();
        paths
    }

    fn walk_collect_parallel(
        prefix: &Path,
        builder: &WalkBuilder,
    ) -> Vec<String> {
        let mut paths = vec![];
        for dent in walk_collect_entries_parallel(builder) {
            let path = dent.path().strip_prefix(prefix).unwrap();
            if path.as_os_str().is_empty() {
                continue;
            }
            paths.push(normal_path(path.to_str().unwrap()));
        }
        paths.sort();
        paths
    }

    fn walk_collect_entries_parallel(builder: &WalkBuilder) -> Vec<DirEntry> {
        let dents = Arc::new(Mutex::new(vec![]));
        builder.build_parallel().run(|| {
            let dents = dents.clone();
            Box::new(move |result| {
                if let Ok(dent) = result {
                    dents.lock().unwrap().push(dent);
                }
                WalkState::Continue
            })
        });

        let dents = dents.lock().unwrap();
        dents.to_vec()
    }

    fn mkpaths(paths: &[&str]) -> Vec<String> {
        let mut paths: Vec<_> = paths.iter().map(|s| s.to_string()).collect();
        paths.sort();
        paths
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_leaf_types_keep_descent_into_unselected_directories() {
        let temp = tmpdir();
        let root = temp.path();
        fs::create_dir(root.join("child")).unwrap();
        fs::write(root.join("child/file"), []).unwrap();
        std::os::unix::fs::symlink("file", root.join("child/link")).unwrap();

        let mut builder = WalkBuilder::new(root);
        builder.threads(2).parallel_streaming(true);
        let mut walk = builder.build_parallel();
        walk.filter_linux_leaf_types([rustix::fs::FileType::Symlink]);
        let paths = Mutex::new(Vec::new());
        walk.run(|| {
            let paths = &paths;
            Box::new(move |entry| {
                let entry = entry.unwrap();
                let relative = entry.path().strip_prefix(root).unwrap();
                if !relative.as_os_str().is_empty() {
                    paths.lock().unwrap().push(relative.to_path_buf());
                }
                WalkState::Continue
            })
        });
        let mut paths = paths.into_inner().unwrap();
        paths.sort_unstable();
        assert_eq!(paths, ["child", "child/link"].map(|path| Path::new(path).to_path_buf()));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn inline_linux_descent_keeps_all_wide_directory_entries() {
        let temp = tmpdir();
        let root = temp.path();
        let mut expected = Vec::new();
        for index in 0..96 {
            let directory = format!("child-{index:03}");
            let file = format!("{directory}/file");
            mkdirp(root.join(&directory));
            wfile(root.join(&file), "");
            expected.extend([directory, file]);
        }
        let mut builder = WalkBuilder::new(root);
        builder.threads(1).parallel_streaming(true);
        let expected = expected.iter().map(String::as_str).collect::<Vec<_>>();
        assert_paths(root, &builder, &expected);
    }

    fn tmpdir() -> TempDir {
        TempDir::new().unwrap()
    }

    fn assert_paths(prefix: &Path, builder: &WalkBuilder, expected: &[&str]) {
        let got = walk_collect(prefix, builder);
        assert_eq!(got, mkpaths(expected), "single threaded");
        let got = walk_collect_parallel(prefix, builder);
        assert_eq!(got, mkpaths(expected), "parallel");
    }

    #[test]
    fn no_ignores() {
        let td = tmpdir();
        mkdirp(td.path().join("a/b/c"));
        mkdirp(td.path().join("x/y"));
        wfile(td.path().join("a/b/foo"), "");
        wfile(td.path().join("x/y/foo"), "");

        assert_paths(
            td.path(),
            &WalkBuilder::new(td.path()),
            &["x", "x/y", "x/y/foo", "a", "a/b", "a/b/foo", "a/b/c"],
        );
    }

    #[test]
    fn custom_ignore() {
        let td = tmpdir();
        let custom_ignore = ".customignore";
        mkdirp(td.path().join("a"));
        wfile(td.path().join(custom_ignore), "foo");
        wfile(td.path().join("foo"), "");
        wfile(td.path().join("a/foo"), "");
        wfile(td.path().join("bar"), "");
        wfile(td.path().join("a/bar"), "");

        let mut builder = WalkBuilder::new(td.path());
        builder.add_custom_ignore_filename(&custom_ignore);
        assert_paths(td.path(), &builder, &["bar", "a", "a/bar"]);
    }

    #[test]
    fn custom_ignore_exclusive_use() {
        let td = tmpdir();
        let custom_ignore = ".customignore";
        mkdirp(td.path().join("a"));
        wfile(td.path().join(custom_ignore), "foo");
        wfile(td.path().join("foo"), "");
        wfile(td.path().join("a/foo"), "");
        wfile(td.path().join("bar"), "");
        wfile(td.path().join("a/bar"), "");

        let mut builder = WalkBuilder::new(td.path());
        builder.ignore(false);
        builder.git_ignore(false);
        builder.git_global(false);
        builder.git_exclude(false);
        builder.add_custom_ignore_filename(&custom_ignore);
        assert_paths(td.path(), &builder, &["bar", "a", "a/bar"]);
    }

    #[test]
    fn gitignore() {
        let td = tmpdir();
        mkdirp(td.path().join(".git"));
        mkdirp(td.path().join("a"));
        wfile(td.path().join(".gitignore"), "foo");
        wfile(td.path().join("foo"), "");
        wfile(td.path().join("a/foo"), "");
        wfile(td.path().join("bar"), "");
        wfile(td.path().join("a/bar"), "");

        assert_paths(
            td.path(),
            &WalkBuilder::new(td.path()),
            &["bar", "a", "a/bar"],
        );
    }

    #[test]
    fn explicit_ignore() {
        let td = tmpdir();
        let igpath = td.path().join(".not-an-ignore");
        mkdirp(td.path().join("a"));
        wfile(&igpath, "foo");
        wfile(td.path().join("foo"), "");
        wfile(td.path().join("a/foo"), "");
        wfile(td.path().join("bar"), "");
        wfile(td.path().join("a/bar"), "");

        let mut builder = WalkBuilder::new(td.path());
        assert!(builder.add_ignore(&igpath).is_none());
        assert_paths(td.path(), &builder, &["bar", "a", "a/bar"]);
    }

    #[test]
    fn explicit_ignore_exclusive_use() {
        let td = tmpdir();
        let igpath = td.path().join(".not-an-ignore");
        mkdirp(td.path().join("a"));
        wfile(&igpath, "foo");
        wfile(td.path().join("foo"), "");
        wfile(td.path().join("a/foo"), "");
        wfile(td.path().join("bar"), "");
        wfile(td.path().join("a/bar"), "");

        let mut builder = WalkBuilder::new(td.path());
        builder.standard_filters(false);
        assert!(builder.add_ignore(&igpath).is_none());
        assert_paths(
            td.path(),
            &builder,
            &[".not-an-ignore", "bar", "a", "a/bar"],
        );
    }

    // Names that start with a `.` are hidden, even when they also end in a
    // `.`. A trailing `.` must not be confused with a `.` or `..` component.
    //
    // Windows doesn't allow file names that end in a `.`.
    #[cfg(unix)]
    #[test]
    fn hidden_with_trailing_dot() {
        let td = tmpdir();
        wfile(td.path().join("visible."), "");
        wfile(td.path().join(".hidden"), "");
        wfile(td.path().join(".hidden."), "");
        wfile(td.path().join(".hidden.."), "");
        wfile(td.path().join("..."), "");
        mkdirp(td.path().join(".dir."));
        wfile(td.path().join(".dir./inner"), "");

        assert_paths(td.path(), &WalkBuilder::new(td.path()), &["visible."]);

        let mut builder = WalkBuilder::new(td.path());
        builder.hidden(false);
        assert_paths(
            td.path(),
            &builder,
            &[
                ".dir.",
                ".dir./inner",
                ".hidden",
                ".hidden.",
                ".hidden..",
                "...",
                "visible.",
            ],
        );
    }

    #[test]
    fn gitignore_parent() {
        let td = tmpdir();
        mkdirp(td.path().join(".git"));
        mkdirp(td.path().join("a"));
        wfile(td.path().join(".gitignore"), "foo");
        wfile(td.path().join("a/foo"), "");
        wfile(td.path().join("a/bar"), "");

        let root = td.path().join("a");
        assert_paths(&root, &WalkBuilder::new(&root), &["bar"]);
    }

    #[test]
    fn max_depth() {
        let td = tmpdir();
        mkdirp(td.path().join("a/b/c"));
        wfile(td.path().join("foo"), "");
        wfile(td.path().join("a/foo"), "");
        wfile(td.path().join("a/b/foo"), "");
        wfile(td.path().join("a/b/c/foo"), "");

        let mut builder = WalkBuilder::new(td.path());
        assert_paths(
            td.path(),
            &builder,
            &["a", "a/b", "a/b/c", "foo", "a/foo", "a/b/foo", "a/b/c/foo"],
        );
        assert_paths(td.path(), builder.max_depth(Some(0)), &[]);
        assert_paths(td.path(), builder.max_depth(Some(1)), &["a", "foo"]);
        assert_paths(
            td.path(),
            builder.max_depth(Some(2)),
            &["a", "a/b", "foo", "a/foo"],
        );
    }

    #[test]
    fn max_depth_does_not_load_unreachable_ignore_files() {
        let td = tmpdir();
        let leaf = td.path().join("leaf");
        mkdirp(&leaf);
        wfile(leaf.join(".ignore"), "{invalid\n");

        let mut builder = WalkBuilder::new(td.path());
        builder.max_depth(Some(1));
        let entry = builder
            .build()
            .find_map(|result| {
                let entry = result.unwrap();
                (entry.path() == leaf).then_some(entry)
            })
            .unwrap();

        assert!(entry.error().is_none());
        assert_paths(td.path(), &builder, &["leaf"]);
    }

    #[test]
    fn min_depth() {
        let td = tmpdir();
        mkdirp(td.path().join("a/b/c"));
        wfile(td.path().join("foo"), "");
        wfile(td.path().join("a/foo"), "");
        wfile(td.path().join("a/b/foo"), "");
        wfile(td.path().join("a/b/c/foo"), "");

        let builder = WalkBuilder::new(td.path());
        assert_paths(
            td.path(),
            &builder,
            &["a", "a/b", "a/b/c", "foo", "a/foo", "a/b/foo", "a/b/c/foo"],
        );
        let mut builder = WalkBuilder::new(td.path());
        assert_paths(
            td.path(),
            &builder.min_depth(Some(0)),
            &["a", "a/b", "a/b/c", "foo", "a/foo", "a/b/foo", "a/b/c/foo"],
        );
        assert_paths(
            td.path(),
            &builder.min_depth(Some(1)),
            &["a", "a/b", "a/b/c", "foo", "a/foo", "a/b/foo", "a/b/c/foo"],
        );
        assert_paths(
            td.path(),
            builder.min_depth(Some(2)),
            &["a/b", "a/b/c", "a/b/c/foo", "a/b/foo", "a/foo"],
        );
        assert_paths(
            td.path(),
            builder.min_depth(Some(3)),
            &["a/b/c", "a/b/c/foo", "a/b/foo"],
        );
        assert_paths(td.path(), builder.min_depth(Some(10)), &[]);

        assert_paths(
            td.path(),
            builder.min_depth(Some(2)).max_depth(Some(1)),
            &["a/b", "a/foo"],
        );
    }

    #[test]
    fn max_filesize() {
        let td = tmpdir();
        mkdirp(td.path().join("a/b"));
        wfile_size(td.path().join("foo"), 0);
        wfile_size(td.path().join("bar"), 400);
        wfile_size(td.path().join("baz"), 600);
        wfile_size(td.path().join("a/foo"), 600);
        wfile_size(td.path().join("a/bar"), 500);
        wfile_size(td.path().join("a/baz"), 200);

        let mut builder = WalkBuilder::new(td.path());
        assert_paths(
            td.path(),
            &builder,
            &["a", "a/b", "foo", "bar", "baz", "a/foo", "a/bar", "a/baz"],
        );
        assert_paths(
            td.path(),
            builder.max_filesize(Some(0)),
            &["a", "a/b", "foo"],
        );
        assert_paths(
            td.path(),
            builder.max_filesize(Some(500)),
            &["a", "a/b", "foo", "bar", "a/bar", "a/baz"],
        );
        assert_paths(
            td.path(),
            builder.max_filesize(Some(50000)),
            &["a", "a/b", "foo", "bar", "baz", "a/foo", "a/bar", "a/baz"],
        );
    }

    #[test]
    fn max_filesize_respects_filter_entry() {
        let td = tmpdir();
        mkdirp(td.path().join("a/skipdir"));
        wfile_size(td.path().join("keep"), 400);
        wfile_size(td.path().join("skip"), 0);
        wfile_size(td.path().join("large"), 600);
        wfile_size(td.path().join("a/keep"), 0);
        wfile_size(td.path().join("a/skip"), 200);
        wfile_size(td.path().join("a/boundary"), 500);
        wfile_size(td.path().join("a/skipdir/keep"), 0);

        let mut builder = WalkBuilder::new(td.path());
        builder.filter_entry(|entry| {
            entry.file_name() != "skip" && entry.file_name() != "skipdir"
        });
        assert_paths(
            td.path(),
            &builder,
            &["a", "keep", "large", "a/keep", "a/boundary"],
        );
        assert_paths(
            td.path(),
            builder.max_filesize(Some(0)),
            &["a", "a/keep"],
        );
        assert_paths(
            td.path(),
            builder.max_filesize(Some(500)),
            &["a", "keep", "a/keep", "a/boundary"],
        );
    }

    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn symlinks() {
        let td = tmpdir();
        mkdirp(td.path().join("a/b"));
        symlink(td.path().join("a/b"), td.path().join("z"));
        wfile(td.path().join("a/b/foo"), "");

        let mut builder = WalkBuilder::new(td.path());
        assert_paths(td.path(), &builder, &["a", "a/b", "a/b/foo", "z"]);
        assert_paths(
            td.path(),
            &builder.follow_links(true),
            &["a", "a/b", "a/b/foo", "z", "z/foo"],
        );
    }

    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn first_path_not_symlink() {
        let td = tmpdir();
        mkdirp(td.path().join("foo"));

        let dents = WalkBuilder::new(td.path().join("foo"))
            .build()
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(1, dents.len());
        assert!(!dents[0].path_is_symlink());

        let dents = walk_collect_entries_parallel(&WalkBuilder::new(
            td.path().join("foo"),
        ));
        assert_eq!(1, dents.len());
        assert!(!dents[0].path_is_symlink());
    }

    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn symlink_loop() {
        let td = tmpdir();
        mkdirp(td.path().join("a/b"));
        symlink(td.path().join("a"), td.path().join("a/b/c"));

        let mut builder = WalkBuilder::new(td.path());
        assert_paths(td.path(), &builder, &["a", "a/b", "a/b/c"]);
        assert_paths(td.path(), &builder.follow_links(true), &["a", "a/b"]);
    }

    // A symlink resolving to a directory above the root of the walk is also a
    // loop, since the target contains the root and descending into it leads
    // back to the root.
    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn symlink_loop_above_root() {
        let td = tmpdir();
        mkdirp(td.path().join("outside"));
        wfile(td.path().join("outside/stray"), "");
        mkdirp(td.path().join("root/deep"));
        wfile(td.path().join("root/file"), "");
        symlink(td.path(), td.path().join("root/deep/up"));

        let root = td.path().join("root");
        let mut builder = WalkBuilder::new(&root);
        assert_paths(&root, &builder, &["deep", "deep/up", "file"]);
        // Only asserted for the parallel walker. `Walk` delegates loop
        // detection to walkdir, which is responsible for its own check.
        //
        // Without the check, this also yields everything reachable from `td`,
        // including `deep/up/outside/stray`.
        let got = walk_collect_parallel(&root, builder.follow_links(true));
        assert_eq!(got, mkpaths(&["deep", "file"]));
    }

    // The ancestors of the root are needed for loop detection even when no
    // ignore files are being read at all.
    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn symlink_loop_above_root_no_ignores() {
        let td = tmpdir();
        mkdirp(td.path().join("outside"));
        wfile(td.path().join("outside/stray"), "");
        mkdirp(td.path().join("root/deep"));
        wfile(td.path().join("root/file"), "");
        symlink(td.path(), td.path().join("root/deep/up"));

        let root = td.path().join("root");
        let mut builder = WalkBuilder::new(&root);
        builder
            .follow_links(true)
            .parents(false)
            .ignore(false)
            .git_ignore(false)
            .git_global(false)
            .git_exclude(false)
            .require_git(false);
        let got = walk_collect_parallel(&root, &builder);
        assert_eq!(got, mkpaths(&["deep", "file"]));
    }

    // Only ancestors are loops. A symlink to a directory outside the root
    // that does not contain the root is still followed.
    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn symlink_outside_root_is_followed() {
        let td = tmpdir();
        mkdirp(td.path().join("outside"));
        wfile(td.path().join("outside/stray"), "");
        mkdirp(td.path().join("root"));
        symlink(td.path().join("outside"), td.path().join("root/link"));

        let root = td.path().join("root");
        let mut builder = WalkBuilder::new(&root);
        assert_paths(
            &root,
            &builder.follow_links(true),
            &["link", "link/stray"],
        );
    }

    // It's a little tricky to test the 'same_file_system' option since
    // we need an environment with more than one file system. We adopt a
    // heuristic where /sys is typically a distinct volume on Linux and roll
    // with that.
    #[test]
    #[cfg(target_os = "linux")]
    fn same_file_system() {
        use super::device_num;

        // If for some reason /sys doesn't exist or isn't a directory, just
        // skip this test.
        if !Path::new("/sys").is_dir() {
            return;
        }

        // If our test directory actually isn't a different volume from /sys,
        // then this test is meaningless and we shouldn't run it.
        let td = tmpdir();
        if device_num(td.path()).unwrap() == device_num("/sys").unwrap() {
            return;
        }

        mkdirp(td.path().join("same_file"));
        symlink("/sys", td.path().join("same_file").join("alink"));

        // Create a symlink to sys and enable following symlinks. If the
        // same_file_system option doesn't work, then this probably will hit a
        // permission error. Otherwise, it should just skip over the symlink
        // completely.
        let mut builder = WalkBuilder::new(td.path());
        builder.follow_links(true).same_file_system(true);
        assert_paths(td.path(), &builder, &["same_file", "same_file/alink"]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn no_read_permissions() {
        let dir_path = Path::new("/root");

        // There's no /etc/sudoers.d, skip the test.
        if !dir_path.is_dir() {
            return;
        }
        // We're the root, so the test won't check what we want it to.
        if fs::read_dir(&dir_path).is_ok() {
            return;
        }

        // Check that we can't descend but get an entry for the parent dir.
        let builder = WalkBuilder::new(&dir_path);
        assert_paths(dir_path.parent().unwrap(), &builder, &["root"]);
    }

    #[test]
    fn filter() {
        let td = tmpdir();
        mkdirp(td.path().join("a/b/c"));
        mkdirp(td.path().join("x/y"));
        wfile(td.path().join("a/b/foo"), "");
        wfile(td.path().join("x/y/foo"), "");

        assert_paths(
            td.path(),
            &WalkBuilder::new(td.path()),
            &["x", "x/y", "x/y/foo", "a", "a/b", "a/b/foo", "a/b/c"],
        );

        assert_paths(
            td.path(),
            &WalkBuilder::new(td.path())
                .filter_entry(|entry| entry.file_name() != OsStr::new("a")),
            &["x", "x/y", "x/y/foo"],
        );
    }

    #[test]
    fn empty() {
        let td = tmpdir();
        assert_paths(td.path(), &WalkBuilder::empty(), &[]);

        let empty_paths: Vec<&OsStr> = Vec::new();
        assert_paths(td.path(), &WalkBuilder::from_iter(empty_paths), &[]);
    }

    #[test]
    fn from_iter() {
        let td = tmpdir();
        mkdirp(td.path().join("a/b/c"));
        mkdirp(td.path().join("d/e/f"));
        mkdirp(td.path().join("x/y"));
        wfile(td.path().join("a/b/foo"), "");
        wfile(td.path().join("d/e/f/foo"), "");
        wfile(td.path().join("x/y/foo"), "");

        let paths = vec![
            td.path().join("a"),
            td.path().join("d"),
            td.path().join("x"),
        ];

        assert_paths(
            td.path(),
            &WalkBuilder::from_iter(paths),
            &[
                "x",
                "x/y",
                "x/y/foo",
                "d",
                "d/e",
                "d/e/f",
                "d/e/f/foo",
                "a",
                "a/b",
                "a/b/foo",
                "a/b/c",
            ],
        );
    }

    // This should always panic and never hang.
    //
    // Ref: https://github.com/BurntSushi/ripgrep/issues/3009
    #[test]
    #[should_panic]
    fn panic_in_parallel() {
        let td = tmpdir();
        wfile(td.path().join("foo.txt"), "");

        WalkBuilder::new(td.path())
            .threads(40)
            .build_parallel()
            .run(|| Box::new(|_| panic!("oops!")));
    }

    // This should always panic and never hang. The first call to the visitor
    // builder is used while processing the root paths. Previously, a panic on
    // the third call occurred after the first worker had already been spawned,
    // leaving it waiting indefinitely for workers that were never created.
    #[test]
    #[should_panic(expected = "builder panic")]
    fn panic_in_parallel_builder() {
        let td = tmpdir();
        wfile(td.path().join("foo.txt"), "");

        let mut builds = 0;
        WalkBuilder::new(td.path()).threads(2).build_parallel().run(|| {
            builds += 1;
            if builds == 3 {
                panic!("builder panic");
            }
            Box::new(|_| WalkState::Continue)
        });
    }

    /// Returns the number of errors yielded by the single threaded walker.
    fn walk_error_count(builder: &WalkBuilder) -> usize {
        builder.build().filter(|result| result.is_err()).count()
    }

    /// Returns the number of errors yielded by the parallel walker.
    fn walk_error_count_parallel(builder: &WalkBuilder) -> usize {
        let errors = Arc::new(Mutex::new(0));
        builder.build_parallel().run(|| {
            let errors = errors.clone();
            Box::new(move |result| {
                if result.is_err() {
                    *errors.lock().unwrap() += 1;
                }
                WalkState::Continue
            })
        });
        *errors.lock().unwrap()
    }

    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn ignored_broken_symlink_follow_links_no_error() {
        let td = tmpdir();
        wfile(td.path().join(".ignore"), "broken\n");
        symlink(td.path().join("nowhere"), td.path().join("broken"));

        let mut builder = WalkBuilder::new(td.path());
        builder.follow_links(true);
        assert_eq!(0, walk_error_count(&builder), "single threaded");
        assert_eq!(0, walk_error_count_parallel(&builder), "parallel");
        assert_paths(td.path(), &builder, &[]);
    }

    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn broken_symlink_follow_links_error() {
        let td = tmpdir();
        symlink(td.path().join("nowhere"), td.path().join("broken"));

        let mut builder = WalkBuilder::new(td.path());
        builder.follow_links(true);
        assert_eq!(1, walk_error_count(&builder), "single threaded");
        assert_eq!(1, walk_error_count_parallel(&builder), "parallel");
    }

    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn hidden_broken_symlink_follow_links_no_error() {
        let td = tmpdir();
        symlink(td.path().join("nowhere"), td.path().join(".hbroken"));

        let mut builder = WalkBuilder::new(td.path());
        builder.follow_links(true).hidden(true);
        assert_eq!(0, walk_error_count(&builder), "single threaded");
        assert_eq!(0, walk_error_count_parallel(&builder), "parallel");
    }

    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn hidden_broken_symlink_not_hidden_follow_links_error() {
        let td = tmpdir();
        symlink(td.path().join("nowhere"), td.path().join(".hbroken"));

        let mut builder = WalkBuilder::new(td.path());
        builder.follow_links(true).hidden(false);
        assert_eq!(1, walk_error_count(&builder), "single threaded");
        assert_eq!(1, walk_error_count_parallel(&builder), "parallel");
    }

    #[cfg(unix)] // because symlinks on windows are weird
    #[test]
    fn broken_symlink_root_follow_links_error() {
        let td = tmpdir();
        wfile(td.path().join(".ignore"), ".hbroken\n");
        let root = td.path().join(".hbroken");
        symlink(td.path().join("nowhere"), &root);

        let mut builder = WalkBuilder::new(&root);
        builder.follow_links(true);
        assert_eq!(1, walk_error_count(&builder), "single threaded");
        assert_eq!(1, walk_error_count_parallel(&builder), "parallel");
    }

    // On Windows, std reports a pipe as a regular file. If stdout is a pipe,
    // we shouldn't keep its handle for skipping, since then every file in
    // the walk gets opened a second time to compare it with stdout.
    #[cfg(any(unix, windows))]
    #[test]
    fn regular_file_excludes_pipes() {
        let td = tmpdir();
        let path = td.path().join("foo");
        wfile(&path, "");
        assert!(super::is_regular_file(&File::open(&path).unwrap()));

        let (_reader, writer) = std::io::pipe().unwrap();
        #[cfg(unix)]
        let pipe = File::from(std::os::fd::OwnedFd::from(writer));
        #[cfg(windows)]
        let pipe = File::from(std::os::windows::io::OwnedHandle::from(writer));
        assert!(!super::is_regular_file(&pipe));
    }
}
