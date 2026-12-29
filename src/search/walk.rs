//! Ignore-aware file selection shared by CLI and language entry points.

use std::fmt;
use std::path::{Path, PathBuf};

use ignore::overrides::OverrideBuilder;
use ignore::types::{FileTypeDef, Types, TypesBuilder};
use ignore::{DirEntry, WalkBuilder, WalkState};

#[derive(Clone, Debug)]
pub enum TypeChange {
    Clear(String),
    Add(String),
    Select(String),
    Negate(String),
}

#[derive(Clone, Debug)]
pub struct WalkOptions {
    pub hidden: bool,
    pub follow: bool,
    pub ignore: bool,
    pub ignore_parent: bool,
    pub ignore_vcs: bool,
    pub ignore_global: bool,
    pub ignore_dot: bool,
    pub ignore_exclude: bool,
    pub require_git: bool,
    pub one_file_system: bool,
    pub max_depth: Option<usize>,
    pub max_filesize: Option<u64>,
    /// Glob expressions paired with a case-insensitivity flag, in precedence order.
    pub globs: Vec<(String, bool)>,
    pub type_changes: Vec<TypeChange>,
    pub ignore_files: Vec<PathBuf>,
    pub ignore_explicit_files: bool,
    pub ignore_files_case_insensitive: bool,
    pub sorted: bool,
    pub skip_stdout: bool,
    /// Prefer the underlying OS diagnostic format used by parallel traversal.
    pub terse_io_errors: bool,
    /// Treat a root consisting of `-` as standard input.
    pub stdin: bool,
}

impl Default for WalkOptions {
    fn default() -> Self {
        Self {
            hidden: false,
            follow: false,
            ignore: true,
            ignore_parent: true,
            ignore_vcs: true,
            ignore_global: true,
            ignore_dot: true,
            ignore_exclude: true,
            require_git: true,
            one_file_system: false,
            max_depth: None,
            max_filesize: None,
            globs: Vec::new(),
            type_changes: Vec::new(),
            ignore_files: Vec::new(),
            ignore_explicit_files: true,
            ignore_files_case_insensitive: false,
            sorted: false,
            skip_stdout: false,
            terse_io_errors: false,
            stdin: false,
        }
    }
}

#[derive(Debug)]
pub struct SearchFile {
    pub path: PathBuf,
    /// An explicit non-directory root or stdin. Filters do not suppress these inputs.
    pub explicit: bool,
    pub stdin: bool,
}

#[derive(Debug)]
pub struct WalkDiagnostic {
    pub message: String,
    /// Ignore file issues permit other valid rules and entries to be processed.
    pub ignore: bool,
}

impl WalkDiagnostic {
    fn new(error: ignore::Error, ignore: bool) -> Self {
        Self { message: error.to_string(), ignore }
    }

    pub(super) fn traversal_error(error: ignore::Error, terse: bool) -> Self {
        if terse {
            if let ignore::Error::WithPath { path, err } = &error {
                if let Some(cause) = err
                    .io_error()
                    .and_then(std::io::Error::get_ref)
                    .and_then(std::error::Error::source)
                {
                    return Self { message: format!("{}: {cause}", path.display()), ignore: false };
                }
            }
        }
        Self::new(error, false)
    }
}

impl fmt::Display for WalkDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for WalkDiagnostic {}

fn types(options: &WalkOptions) -> Result<Types, String> {
    let mut builder = TypesBuilder::new();
    builder.add_defaults();
    for change in &options.type_changes {
        match change {
            TypeChange::Clear(name) => {
                builder.clear(name);
            }
            TypeChange::Add(definition) => {
                builder.add_def(definition).map_err(|error| error.to_string())?;
            }
            TypeChange::Select(name) => {
                builder.select(name);
            }
            TypeChange::Negate(name) => {
                builder.negate(name);
            }
        }
    }
    builder.build().map_err(|error| error.to_string())
}

pub fn type_definitions(options: &WalkOptions) -> Result<Vec<FileTypeDef>, String> {
    Ok(types(options)?.definitions().to_vec())
}

pub(super) fn prepare_overrides(
    cwd: &Path,
    options: &WalkOptions,
) -> Result<Option<ignore::overrides::Override>, String> {
    Ok(if options.globs.is_empty() {
        None
    } else {
        let mut overrides = OverrideBuilder::new(cwd);
        for (glob, case_insensitive) in &options.globs {
            overrides.case_insensitive(*case_insensitive).map_err(|error| error.to_string())?;
            overrides.add(glob).map_err(|error| error.to_string())?;
        }
        Some(overrides.build().map_err(|error| error.to_string())?)
    })
}

pub(super) fn prepare_walk(
    roots: &[PathBuf],
    options: &WalkOptions,
) -> Result<(WalkBuilder, Vec<WalkDiagnostic>), String> {
    let mut builder = prepare_walk_for(roots, options, ".rgignore", None)?;
    if !options.type_changes.is_empty() {
        builder.types(types(options)?);
    }
    let mut diagnostics = Vec::new();
    if options.ignore_explicit_files {
        for path in &options.ignore_files {
            if let Some(error) = builder.add_ignore(path) {
                diagnostics.push(WalkDiagnostic::new(error, true));
            }
        }
    }

    Ok((builder, diagnostics))
}

pub(crate) fn prepare_walk_for(
    roots: &[PathBuf],
    options: &WalkOptions,
    custom_ignore: &str,
    override_base: Option<&Path>,
) -> Result<WalkBuilder, String> {
    let cwd = std::env::current_dir()
        .map_err(|error| format!("cannot get current directory: {error}"))?;
    let overrides = prepare_overrides(override_base.unwrap_or(&cwd), options)?;
    let paths = roots.iter().map(|path| {
        if !options.stdin && path.as_os_str() == "-" {
            Path::new("./-")
        } else {
            path.as_path()
        }
    });
    let mut builder = WalkBuilder::from_iter(paths);
    builder.scoped_parent_ignores(
        roots.len() == 1 && !options.follow && !log::log_enabled!(log::Level::Debug),
    );
    builder
        .current_dir(cwd)
        .max_depth(options.max_depth)
        .follow_links(options.follow)
        .max_filesize(options.max_filesize)
        .same_file_system(options.one_file_system)
        .skip_stdout(options.skip_stdout)
        .hidden(!options.hidden)
        .parents(options.ignore && options.ignore_parent)
        .ignore(options.ignore && options.ignore_dot)
        .git_global(options.ignore && options.ignore_vcs && options.ignore_global)
        .git_ignore(options.ignore && options.ignore_vcs)
        .git_exclude(options.ignore && options.ignore_vcs && options.ignore_exclude)
        .require_git(options.require_git)
        .ignore_case_insensitive(options.ignore_files_case_insensitive);
    if let Some(overrides) = overrides {
        builder.overrides(overrides);
    }
    if options.ignore && options.ignore_dot {
        builder.add_custom_ignore_filename(custom_ignore);
    }
    if options.sorted {
        builder.sort_by_file_name(|a, b| a.cmp(b));
    }
    Ok(builder)
}

fn selected_entry(entry: DirEntry) -> (Option<SearchFile>, Option<WalkDiagnostic>) {
    let kind = entry.file_type();
    let explicit = entry.depth() == 0
        && !kind.is_some_and(|kind| kind.is_dir())
        && !(entry.path_is_symlink() && entry.path().is_dir());
    let diagnostic = entry.error().cloned().map(|error| WalkDiagnostic::new(error, true));
    let file = (explicit || kind.is_some_and(|kind| kind.is_file())).then(|| {
        let stdin = entry.is_stdin();
        SearchFile { path: entry.into_path(), explicit, stdin }
    });
    (file, diagnostic)
}

/// Iterate selected files and diagnostics without collecting the directory tree.
/// Dropping the iterator stops traversal. A root that does not exist yields a
/// diagnostic and leaves the remaining roots eligible for traversal.
pub fn walk(
    roots: &[PathBuf],
    options: &WalkOptions,
) -> Result<impl Iterator<Item = Result<SearchFile, WalkDiagnostic>>, String> {
    let terse = options.terse_io_errors;
    walk_with_preview(roots, options, false, None, move || terse)
}

pub(super) fn walk_with_preview(
    roots: &[PathBuf],
    options: &WalkOptions,
    preview_ignore_names: bool,
    single_root_type: Option<std::fs::FileType>,
    terse_io_errors: impl Fn() -> bool,
) -> Result<impl Iterator<Item = Result<SearchFile, WalkDiagnostic>>, String> {
    let (mut pending_file, mut entries, diagnostics) =
        if let Some(file) = single_explicit_entry(roots, options, single_root_type) {
            // Preserve the normal walker diagnostic for a missing cwd.
            std::env::current_dir()
                .map_err(|error| format!("cannot get current directory: {error}"))?;
            (Some(file), None, Vec::new())
        } else {
            let (mut builder, diagnostics) = prepare_walk(roots, options)?;
            builder.preview_directory_ignore_names(preview_ignore_names);
            (None, Some(builder.build()), diagnostics)
        };
    let selected = std::iter::from_fn(move || {
        if let Some(file) = pending_file.take() {
            return Some(Ok(file));
        }
        for result in entries.as_mut()? {
            let entry = match result {
                Ok(entry) => entry,
                Err(error) => {
                    return Some(Err(WalkDiagnostic::traversal_error(error, terse_io_errors())));
                }
            };
            let (file, diagnostic) = selected_entry(entry);
            if let Some(error) = diagnostic {
                pending_file = file;
                return Some(Err(error));
            }
            if let Some(file) = file {
                return Some(Ok(file));
            }
        }
        None
    });
    Ok(diagnostics.into_iter().map(Err).chain(selected))
}

// A single explicit file or stdin is exempt from walk filters. Keep the
// regular walker when application of options can emit diagnostics.
fn single_explicit_entry(
    roots: &[PathBuf],
    options: &WalkOptions,
    root_type: Option<std::fs::FileType>,
) -> Option<SearchFile> {
    let [path] = roots else { return None };
    if !options.globs.is_empty()
        || !options.type_changes.is_empty()
        || options.ignore_explicit_files && !options.ignore_files.is_empty()
        || options.follow
        || options.one_file_system
        || log::log_enabled!(log::Level::Debug)
    {
        return None;
    }
    let stdin = path.as_os_str() == "-";
    if (stdin && options.stdin)
        || (!stdin && root_type.map_or_else(|| path.is_file(), |kind| kind.is_file()))
    {
        return Some(SearchFile { path: path.clone(), explicit: true, stdin });
    }
    None
}

pub(super) enum TreeTask<#[cfg(target_os = "linux")] 'a> {
    File(SearchFile),
    #[cfg(target_os = "linux")]
    Opened(SearchFile, std::io::Result<super::input::SearchInput<'a>>),
    #[cfg(target_os = "linux")]
    Subtree(SearchFile, ignore::DirectoryRules),
}

#[cfg(target_os = "linux")]
pub(super) enum Schedule<'a> {
    Files,
    Subtrees,
    Streaming(Option<&'a super::Matcher>),
    Candidates(&'a [PathBuf]),
}

pub(super) fn walk_parallel<V>(
    roots: &[PathBuf],
    options: &WalkOptions,
    threads: usize,
    #[cfg(target_os = "linux")] schedule: Schedule<'_>,
    should_stop: impl Fn() -> bool + Sync,
    mut make_visitor: impl FnMut() -> V,
) -> Result<(), String>
where
    V: FnMut(Result<TreeTask, WalkDiagnostic>) -> WalkState + Send,
{
    #[cfg(target_os = "linux")]
    if let Schedule::Candidates(files) = schedule {
        let cursor = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..threads.min(files.len()) {
                let mut visit = make_visitor();
                let next = &cursor;
                let stopped = &should_stop;
                scope.spawn(move || {
                    while !stopped() {
                        let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(file) = files.get(index) else { break };
                        if visit(Ok(TreeTask::File(SearchFile {
                            path: file.clone(),
                            explicit: false,
                            stdin: false,
                        }))) == WalkState::Quit
                        {
                            break;
                        }
                    }
                });
            }
        });
        return Ok(());
    }
    let (mut builder, diagnostics) = prepare_walk(roots, options)?;
    if !diagnostics.is_empty() {
        let mut visitor = make_visitor();
        for error in diagnostics {
            if visitor(Err(error)) == WalkState::Quit {
                return Ok(());
            }
        }
    }
    #[cfg(target_os = "linux")]
    let split = std::sync::atomic::AtomicBool::new(false);
    let mut visitors = TreeVisitors(|| TreeVisitor {
        callback: make_visitor(),
        stopped: &should_stop,
        terse: options.terse_io_errors,
        #[cfg(target_os = "linux")]
        buffers: Default::default(),
        #[cfg(target_os = "linux")]
        try_regular: matches!(schedule, Schedule::Streaming(Some(_))),
        #[cfg(target_os = "linux")]
        filter: match schedule {
            Schedule::Streaming(filter) => filter,
            _ => None,
        },
        #[cfg(target_os = "linux")]
        policy: matches!(schedule, Schedule::Subtrees).then_some((&split, threads, options.hidden)),
    });
    builder.threads(threads);
    #[cfg(target_os = "linux")]
    if matches!(schedule, Schedule::Streaming(_)) {
        let mut walk = builder.parallel_streaming(true).build_parallel();
        walk.filter_linux_leaf_types([rustix::fs::FileType::RegularFile]);
        walk.linux_leaf_parts();
        if matches!(schedule, Schedule::Streaming(Some(_))) {
            walk.linux_seed_workers();
        }
        walk.visit_with_caller(&mut visitors);
        return Ok(());
    }
    builder.build_parallel().visit_with_caller(&mut visitors);
    Ok(())
}

struct TreeVisitors<F>(F);

impl<'s, F, V> ignore::ParallelVisitorBuilder<'s> for TreeVisitors<F>
where
    F: FnMut() -> V,
    V: ignore::ParallelVisitor + 's,
{
    fn build(&mut self) -> Box<dyn ignore::ParallelVisitor + 's> {
        Box::new((self.0)())
    }
}

#[cfg(target_os = "linux")]
struct LeafProbe<'a, F>(&'a super::Matcher, F);
#[cfg(target_os = "linux")]
impl<F: FnOnce(&mut dyn std::io::BufRead) -> WalkState> super::input::CliScan<WalkState>
    for LeafProbe<'_, F>
{
    fn segmented_probe(&self) -> Option<(&memchr::memmem::Finder<'static>, WalkState)> {
        Some((self.0.required_finder()?, WalkState::Continue))
    }
    fn complete_miss(&self, bytes: &[u8]) -> Option<WalkState> {
        self.0.excludes_file(bytes).then_some(WalkState::Continue)
    }
    fn scan(self, mut reader: impl std::io::BufRead) -> std::io::Result<WalkState> {
        Ok((self.1)(&mut reader))
    }
}

struct TreeVisitor<'a, V> {
    callback: V,
    stopped: &'a (dyn Fn() -> bool + Sync),
    terse: bool,
    #[cfg(target_os = "linux")]
    buffers: super::input::CliBuffers,
    #[cfg(target_os = "linux")]
    try_regular: bool,
    #[cfg(target_os = "linux")]
    filter: Option<&'a super::Matcher>,
    #[cfg(target_os = "linux")]
    policy: Option<(&'a std::sync::atomic::AtomicBool, usize, bool)>,
}

impl<V> ignore::ParallelVisitor for TreeVisitor<'_, V>
where
    V: FnMut(Result<TreeTask, WalkDiagnostic>) -> WalkState + Send,
{
    fn visit(&mut self, result: Result<DirEntry, ignore::Error>) -> WalkState {
        if (self.stopped)() {
            return WalkState::Quit;
        }
        let entry = match result {
            Ok(entry) => entry,
            Err(error) => {
                return (self.callback)(Err(WalkDiagnostic::traversal_error(error, self.terse)));
            }
        };
        let (file, diagnostic) = selected_entry(entry);
        if let Some(error) = diagnostic {
            if (self.callback)(Err(error)) == WalkState::Quit {
                return WalkState::Quit;
            }
        }
        file.map_or(WalkState::Continue, |file| (self.callback)(Ok(TreeTask::File(file))))
    }

    #[cfg(target_os = "linux")]
    fn visit_borrowed_linux_directory(&mut self, entry: &DirEntry) -> Option<WalkState> {
        // The streaming walker has already classified this directory. Asking
        // for std::fs::FileType here would stat its path again. Borrowing also
        // lets the walker recycle the path as the prefix for its children.
        if (self.stopped)() {
            return Some(WalkState::Quit);
        }
        Some(match entry.error() {
            Some(error) => (self.callback)(Err(WalkDiagnostic::new(error.clone(), true))),
            None => WalkState::Continue,
        })
    }

    #[cfg(target_os = "linux")]
    fn visit_linux_leaf_parts(
        &mut self,
        prefix: &[u8],
        name: &std::ffi::CStr,
        kind: rustix::fs::FileType,
        _depth: usize,
        parent: rustix::fd::BorrowedFd<'_>,
    ) -> Option<WalkState> {
        use super::input::SearchInput;
        use std::os::unix::ffi::OsStringExt;
        if (self.stopped)() {
            return Some(WalkState::Quit);
        }
        if kind != rustix::fs::FileType::RegularFile
            || prefix.len() + name.to_bytes().len() >= libc::PATH_MAX as usize
        {
            return None;
        }
        let file = || SearchFile {
            path: std::ffi::OsString::from_vec([prefix, name.to_bytes()].concat()).into(),
            explicit: false,
            stdin: false,
        };
        let opened = crate::path_security::open_search_leaf(parent, name, &mut self.try_regular)
            .map(|(fd, length)| SearchInput::AutoFile(fd, length));
        // A confirmed miss needs neither a full path nor an output spool.
        // Forward the same decoded reader on a possible hit.
        Some(match (self.filter, opened) {
            (Some(filter), Ok(mut source)) => {
                let scan = LeafProbe(filter, |reader: &mut dyn std::io::BufRead| {
                    (self.callback)(Ok(TreeTask::Opened(
                        file(),
                        Ok(SearchInput::Positioned(reader)),
                    )))
                });
                self.buffers
                    .scan_input(&mut source, None, None, false, scan)
                    .unwrap_or_else(|err| (self.callback)(Ok(TreeTask::Opened(file(), Err(err)))))
            }
            (_, source) => (self.callback)(Ok(TreeTask::Opened(file(), source))),
        })
    }

    #[cfg(target_os = "linux")]
    fn preview_streaming_root(&self) -> bool {
        self.policy.is_some()
    }

    #[cfg(target_os = "linux")]
    fn buffered_root(
        &mut self,
        entries: &mut dyn Iterator<Item = (&std::ffi::OsStr, std::fs::FileType)>,
    ) {
        use std::os::unix::ffi::OsStrExt;
        let Some((split, threads, hidden)) = self.policy else { return };
        // A mixed root benefits from stealing individual files. Only give
        // workers whole subtrees when directories dominate the preview.
        let mut dirs = 0;
        let mut files = 0;
        for (name, kind) in entries.take(64) {
            if hidden || !name.as_bytes().starts_with(b".") {
                dirs += usize::from(kind.is_dir());
                files += usize::from(kind.is_file());
            }
        }
        split.store(dirs >= threads * 2 && dirs > files, std::sync::atomic::Ordering::Release);
    }

    #[cfg(target_os = "linux")]
    fn visit_boundary(&mut self, path: &Path, rules: ignore::DirectoryRules) -> Option<WalkState> {
        if !self.policy?.0.load(std::sync::atomic::Ordering::Acquire) {
            return None;
        }
        if (self.stopped)() {
            return Some(WalkState::Quit);
        }
        let file = SearchFile { path: path.to_owned(), explicit: false, stdin: false };
        Some((self.callback)(Ok(TreeTask::Subtree(file, rules))))
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, io};

    use super::*;

    fn fixture(root: &Path, name: &str, data: &str) -> io::Result<()> {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, data)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn streaming_probe_rejects_only_complete_misses_and_preserves_the_reader() {
        use crate::search::{Matcher, PatternOptions};
        use std::io::Read;

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fixture(root, "nested/miss", "a long enough miss").unwrap();
        fixture(root, "nested/hit", "first\nneedle\n").unwrap();
        let window = super::super::input::BUFFER_CAPACITY + super::super::input::BOM_PROBE;
        fs::write(root.join("nested/medium"), vec![b'x'; window - 1]).unwrap();
        // A candidate-free second window should not reach the callback.
        fs::write(root.join("nested/second"), vec![b'x'; window + 1]).unwrap();
        let beyond = vec![b'x'; 1024 * 1024 + 1];
        fs::write(root.join("nested/beyond"), &beyond).unwrap();
        let mut split = vec![b'x'; window + super::super::input::BUFFER_CAPACITY - 3];
        split.extend_from_slice(b"needle");
        fs::write(root.join("nested/split"), &split).unwrap();
        let mut late = vec![b'x'; 100_000];
        late.extend_from_slice(b"needle");
        fs::write(root.join("nested/late"), &late).unwrap();
        fs::write(root.join("nested/bom"), b"\xff\xfen\0e\0e\0d\0l\0e\0").unwrap();
        let matcher = Matcher::compile(&["needle".into()], &PatternOptions::default()).unwrap();
        let files = std::sync::Mutex::new(Vec::new());
        walk_parallel(
            &[root.to_owned()],
            &WalkOptions { ignore_parent: false, ..Default::default() },
            2,
            Schedule::Streaming(Some(&matcher)),
            || false,
            || {
                |item| {
                    let TreeTask::Opened(file, source) = item.unwrap() else {
                        panic!("expected a streamed leaf")
                    };
                    let mut bytes = Vec::new();
                    source.unwrap().read_to_end(&mut bytes).unwrap();
                    files.lock().unwrap().push((file.path, bytes));
                    WalkState::Continue
                }
            },
        )
        .unwrap();
        let mut files = files.into_inner().unwrap();
        files.sort();
        assert_eq!(
            files,
            [
                (root.join("nested/beyond"), beyond),
                (root.join("nested/bom"), b"needle".to_vec()),
                (root.join("nested/hit"), b"first\nneedle\n".to_vec()),
                (root.join("nested/late"), late),
                (root.join("nested/split"), split)
            ]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn streaming_workers_share_one_listing_and_apply_its_rules_once() {
        use crate::search::{Matcher, PatternOptions};
        use std::sync::{Condvar, Mutex};
        use std::time::Duration;

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        // Two children start the pool. Only one has matching files.
        fixture(root, "other/miss", "absent").unwrap();
        fixture(root, "wide/.ignore", "skip*\n").unwrap();
        fixture(root, "wide/.hidden", "needle").unwrap();
        let mut expected = Vec::new();
        for i in 0..47 {
            fixture(root, &format!("wide/skip{i}"), "needle").unwrap();
            let name = format!("wide/keep{i}");
            fixture(root, &name, "needle").unwrap();
            expected.push(root.join(name));
        }
        let matcher = Matcher::compile(&["needle".into()], &PatternOptions::default()).unwrap();
        let seen = Mutex::new(Vec::new());
        let arrived = Condvar::new();
        walk_parallel(
            &[root.to_owned()],
            &WalkOptions { ignore_parent: false, ..Default::default() },
            4,
            Schedule::Streaming(Some(&matcher)),
            || false,
            || {
                |item| {
                    let TreeTask::Opened(file, input) = item.unwrap() else {
                        panic!("expected leaf")
                    };
                    input.unwrap();
                    let mut paths = seen.lock().unwrap();
                    paths.push(file.path);
                    // Hold the first visitor until a different worker reaches
                    // this same directory. A serial regression fails promptly.
                    if paths.len() == 1 {
                        let (paths, _) = arrived
                            .wait_timeout_while(paths, Duration::from_secs(10), |p| p.len() == 1)
                            .unwrap();
                        assert!(paths.len() > 1, "no peer claimed part of the listing");
                    } else if paths.len() == 2 {
                        arrived.notify_one();
                    }
                    WalkState::Continue
                }
            },
        )
        .unwrap();
        let mut paths = seen.into_inner().unwrap();
        paths.sort();
        expected.sort();
        assert_eq!(paths, expected);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn streaming_wide_root_visits_mixed_entries_once_after_ignore_filtering() {
        use crate::search::{Matcher, PatternOptions};
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let matcher = Matcher::compile(&["needle".into()], &PatternOptions::default()).unwrap();
        for i in 0..12 {
            fixture(root, &format!("file{i}"), "needle").unwrap();
            fixture(root, &format!("d{i}/hit"), "needle").unwrap();
        }
        for kept in [0, 2, 12] {
            let rules = (kept..12).map(|i| format!("/d{i}/\n")).collect::<String>();
            fixture(root, ".ignore", &rules).unwrap();
            let mut expected = (0..12).map(|i| root.join(format!("file{i}"))).collect::<Vec<_>>();
            expected.extend((0..kept).map(|i| root.join(format!("d{i}/hit"))));
            expected.sort();
            let seen = std::sync::Mutex::new(Vec::new());
            walk_parallel(
                &[root.to_owned()],
                &WalkOptions { ignore_parent: false, ..Default::default() },
                4,
                Schedule::Streaming(Some(&matcher)),
                || false,
                || {
                    |item| {
                        let TreeTask::Opened(file, input) = item.unwrap() else {
                            panic!("expected leaf")
                        };
                        input.unwrap();
                        seen.lock().unwrap().push(file.path);
                        WalkState::Continue
                    }
                },
            )
            .unwrap();
            let mut paths = seen.into_inner().unwrap();
            paths.sort();
            assert_eq!(paths, expected);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn streaming_directories_preserve_ignore_errors_and_selected_descendants() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fixture(root, "nested/kept", "hello").unwrap();
        fixture(root, "nested/dropped", "hello").unwrap();
        fs::write(root.join("nested/.ignore"), b"dropped\n\xff\n").unwrap();
        let options = WalkOptions { ignore_parent: false, ..Default::default() };
        let files = std::sync::Mutex::new(Vec::new());
        let errors = std::sync::Mutex::new(Vec::new());
        walk_parallel(
            &[root.to_owned()],
            &options,
            2,
            Schedule::Streaming(None),
            || false,
            || {
                |item| {
                    match item {
                        Ok(TreeTask::Opened(file, opened)) => {
                            assert!(matches!(
                                opened.unwrap(),
                                super::super::input::SearchInput::AutoFile(_, 5)
                            ));
                            files.lock().unwrap().push(file.path);
                        }
                        Ok(_) => panic!("expected a streamed leaf"),
                        Err(error) => errors.lock().unwrap().push(error),
                    }
                    WalkState::Continue
                }
            },
        )
        .unwrap();
        assert_eq!(files.into_inner().unwrap(), [root.join("nested/kept")]);
        let errors = errors.into_inner().unwrap();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].ignore && errors[0].message.contains("line 2:"), "{errors:?}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn buffered_and_streaming_roots_delegate_wide_trees() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for i in 0..8 {
            fixture(root, &format!("dir{i}/leaf"), "x").unwrap();
        }
        // CLI --no-ignore switches off individual rule sources while
        // leaving the API's master ignore option at its default.
        for (rules, extra, expected) in [
            (false, 0, (8, 0)),
            (true, 0, (8, 0)),
            (true, 12, (0, 20)),
            (false, 12, (0, 20)),
            (false, 96, (0, 104)),
        ] {
            let options = WalkOptions {
                ignore_parent: false,
                ignore_dot: rules,
                ignore_vcs: rules,
                ..Default::default()
            };
            for i in 0..extra {
                fixture(root, &format!("leaf{i}"), "x").unwrap();
            }
            let trees = AtomicUsize::new(0);
            let files = AtomicUsize::new(0);
            walk_parallel(
                &[root.to_owned()],
                &options,
                4,
                Schedule::Subtrees,
                || false,
                || {
                    |result| {
                        match result.unwrap() {
                            TreeTask::Subtree(..) => trees.fetch_add(1, Ordering::Relaxed),
                            TreeTask::File(_) => files.fetch_add(1, Ordering::Relaxed),
                            TreeTask::Opened(..) => unreachable!(),
                        };
                        WalkState::Continue
                    }
                },
            )
            .unwrap();
            assert_eq!((trees.into_inner(), files.into_inner()), expected);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn streaming_root_preserves_hidden_and_non_directory_entries() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        for name in ["first", "second", "third", ".hidden"] {
            fixture(root, &format!("{name}/leaf"), "x").unwrap();
        }
        fixture(root, "ordinary", "x").unwrap();
        std::os::unix::fs::symlink(root.join("first"), root.join("alias")).unwrap();
        for (hidden, expected) in [(false, (0, 4)), (true, (4, 1))] {
            let options = WalkOptions { ignore: false, hidden, ..Default::default() };
            let trees = AtomicUsize::new(0);
            let files = AtomicUsize::new(0);
            walk_parallel(
                &[root.to_owned()],
                &options,
                2,
                Schedule::Subtrees,
                || false,
                || {
                    |result| {
                        match result.unwrap() {
                            TreeTask::Subtree(..) => trees.fetch_add(1, Ordering::Relaxed),
                            TreeTask::File(_) => files.fetch_add(1, Ordering::Relaxed),
                            TreeTask::Opened(..) => unreachable!(),
                        };
                        WalkState::Continue
                    }
                },
            )
            .unwrap();
            assert_eq!((trees.into_inner(), files.into_inner()), expected);
        }
    }

    fn selected(root: &Path, options: &WalkOptions) -> Vec<PathBuf> {
        walk(&[root.to_owned()], options)
            .unwrap()
            .map(|result| result.unwrap().path.strip_prefix(root).unwrap().to_owned())
            .collect()
    }

    #[test]
    fn parallel_wake_drains_partial_batches_and_quits() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let mut expected = Vec::new();
        // Mix leaves with directory jobs across the root preview limit.
        for n in 0..137 {
            let leaf = format!("root-{n}");
            fixture(root, &leaf, "").unwrap();
            expected.push(root.join(leaf));
        }
        for dir in 0..9 {
            for index in 0..dir {
                let leaf = format!("{dir}/{index}");
                fixture(root, &leaf, "").unwrap();
                expected.push(root.join(leaf));
            }
        }
        let (mut builder, _) = prepare_walk(&[root.to_owned()], &WalkOptions::default()).unwrap();
        expected.sort();
        for threads in [2, 4, 8] {
            for quit in [false, true] {
                let hits = std::sync::Mutex::new(Vec::new());
                builder.threads(threads).build_parallel().run_with_caller(|| {
                    Box::new(|entry| {
                        if let Some(file) = selected_entry(entry.unwrap()).0 {
                            hits.lock().unwrap().push(file.path);
                            if quit {
                                return WalkState::Quit;
                            }
                        }
                        WalkState::Continue
                    })
                });
                let mut found = hits.into_inner().unwrap();
                if quit {
                    assert!((1..=threads).contains(&found.len()));
                } else {
                    found.sort();
                    assert_eq!(found, expected);
                }
            }
        }
    }

    #[test]
    fn reused_directory_buffers_keep_non_dot_rule_names() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fixture(root, "child/RULES", "excluded\n").unwrap();
        fixture(root, "child/excluded", "").unwrap();
        fixture(root, "child/kept", "").unwrap();
        let (mut builder, _) = prepare_walk(&[root.to_owned()], &WalkOptions::default()).unwrap();
        builder.add_custom_ignore_filename("RULES").threads(2);
        let found = std::sync::Mutex::new(Vec::new());
        builder.build_parallel().run_with_caller(|| {
            Box::new(|entry| {
                if let Some(file) = selected_entry(entry.unwrap()).0 {
                    found.lock().unwrap().push(file.path);
                }
                WalkState::Continue
            })
        });
        let mut got = found.into_inner().unwrap();
        got.sort();
        assert_eq!(got, [root.join("child/RULES"), root.join("child/kept")]);
    }

    #[test]
    fn reused_directory_buffers_isolate_sibling_rules() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        for (dir, excluded) in [("a", "first"), ("b", "second"), ("c", "none")] {
            fixture(root, &format!("{dir}/.ignore"), excluded).unwrap();
            for name in ["first", "second"] {
                fixture(root, &format!("{dir}/{name}"), "").unwrap();
            }
        }
        let (mut builder, _) = prepare_walk(&[root.to_owned()], &WalkOptions::default()).unwrap();
        for threads in [1, 4] {
            let found = std::sync::Mutex::new(Vec::new());
            builder.threads(threads).build_parallel().run_with_caller(|| {
                Box::new(|entry| {
                    if let Some(file) = selected_entry(entry.unwrap()).0 {
                        found
                            .lock()
                            .unwrap()
                            .push(file.path.strip_prefix(root).unwrap().to_owned());
                    }
                    WalkState::Continue
                })
            });
            let mut got = found.into_inner().unwrap();
            got.sort();
            assert_eq!(got, ["a/second", "b/first", "c/first", "c/second"].map(PathBuf::from));
        }
    }

    #[test]
    fn wildcard_starts_preserve_basename_path_and_last_rule() {
        let rules = [
            "alpha*",
            "Alpha*",
            "/top*/child*",
            "a*b*c",
            "b?d*",
            "!alpha-keep*",
            "!/top*/child-keep*",
            "*/other*",
            "é*tail",
            "/z*only/",
            "?x*y",
            "*/**/deep*",
        ];
        let build = |lines: &[&str]| {
            let mut builder = ignore::gitignore::GitignoreBuilder::new(".");
            for &line in lines {
                builder.add_line(None, line).unwrap();
            }
            builder.build().unwrap()
        };
        let together = build(&rules);
        let separate: Vec<_> = rules.chunks(1).map(build).collect();
        for path in [
            "",
            "alpha",
            "Alpha",
            "aBCbc",
            "x/alpha-keep2",
            "x/Alpha",
            "x/bad",
            "top1/child2",
            "top1/child-keep3",
            "x/other",
            "é-tail",
            "z-only",
            "a/b/deep",
            "fx-y",
            "x/no-match",
        ] {
            for dir in [false, true] {
                let expected = separate
                    .iter()
                    .rev()
                    .map(|r| r.matched(path, dir))
                    .find(|m| !m.is_none())
                    .unwrap_or(ignore::Match::None);
                let actual = together.matched(path, dir);
                assert_eq!(actual.is_ignore(), expected.is_ignore(), "{path} {dir}");
                assert_eq!(actual.is_whitelist(), expected.is_whitelist(), "{path} {dir}");
            }
        }
    }

    #[test]
    fn ignore_buffer_boundaries_keep_rule_order_and_line_errors() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let path = root.join(".ignore");
        for size in [8191, 8192, 8193, 32768] {
            let mut data = b"\xef\xbb\xbf*.tmp\r\n!keep.tmp\n#".to_vec();
            data.resize(size, b'x');
            data.extend_from_slice("é\r\n\nblocked\n".as_bytes());
            data.extend_from_slice(b"\xff\n!blocked\r\nlast");
            fs::write(&path, data).unwrap();
            let mut builder = ignore::gitignore::GitignoreBuilder::new(root);
            let err = builder.add(&path).unwrap().to_string();
            assert!(err.contains("line 6:"), "{err}");
            let rules = builder.build().unwrap();
            assert!(rules.matched(root.join("x.tmp"), false).is_ignore());
            assert!(rules.matched(root.join("keep.tmp"), false).is_whitelist());
            assert!(rules.matched(root.join("blocked"), false).is_whitelist());
            assert!(rules.matched(root.join("last"), false).is_ignore());
        }
    }

    #[test]
    fn ignore_precedence_and_explicit_file_override() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fixture(root, ".git/HEAD", "ref: refs/heads/main\n").unwrap();
        fixture(root, ".gitignore", "*.txt\n").unwrap();
        fixture(root, ".ignore", "!keep.txt\n*.log\n").unwrap();
        fixture(root, ".rgignore", "!keep.log\n").unwrap();
        for file in ["bad.txt", "keep.txt", "bad.log", "keep.log", ".hidden"] {
            fixture(root, file, "fixture").unwrap();
        }
        let options = WalkOptions { sorted: true, ..WalkOptions::default() };
        assert_eq!(
            selected(root, &options),
            [PathBuf::from("keep.log"), PathBuf::from("keep.txt")]
        );
        let explicit = root.join("bad.txt");
        let found =
            walk(std::slice::from_ref(&explicit), &options).unwrap().next().unwrap().unwrap();
        assert!(found.explicit);
        assert_eq!(found.path, explicit);
    }

    #[test]
    fn ordered_globs_type_changes_and_limits() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fixture(root, "good.kujo", "x").unwrap();
        fixture(root, "nested/good.kujo", "x").unwrap();
        fixture(root, "large.kujo", "too big").unwrap();
        fixture(root, "skip.txt", "x").unwrap();
        let options = WalkOptions {
            type_changes: vec![
                TypeChange::Add("example:*.txt".into()),
                TypeChange::Clear("example".into()),
                TypeChange::Add("example:*.kujo".into()),
                TypeChange::Select("example".into()),
            ],
            max_depth: Some(1),
            max_filesize: Some(1),
            ..WalkOptions::default()
        };
        assert_eq!(selected(root, &options), [PathBuf::from("good.kujo")]);
        let options = WalkOptions {
            globs: vec![("*.KUJO".into(), true), ("!large.kujo".into(), false)],
            sorted: true,
            ..WalkOptions::default()
        };
        assert_eq!(
            selected(root, &options),
            [PathBuf::from("good.kujo"), PathBuf::from("nested/good.kujo")]
        );
    }

    #[test]
    fn serial_walk_keeps_explicit_filters_without_directory_rules() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fixture(root, "rules", "*.tmp\n").unwrap();
        for prefix in ["one", "two"] {
            fixture(root, &format!("{prefix}/nested/keep.txt"), "x").unwrap();
            fixture(root, &format!("{prefix}/nested/blocked.txt"), "x").unwrap();
            fixture(root, &format!("{prefix}/nested/restore.tmp"), "x").unwrap();
            fixture(root, &format!("{prefix}/.ignore"), "*.txt\n").unwrap();
        }
        let roots = [root.join("one"), root.join("two")];
        let mut options = WalkOptions {
            ignore: false,
            globs: vec![("!blocked.txt".into(), false)],
            ignore_files: vec![root.join("rules")],
            sorted: true,
            ..WalkOptions::default()
        };
        let files = |options: &WalkOptions| {
            walk(&roots, options).unwrap().map(|entry| entry.unwrap().path).collect::<Vec<_>>()
        };
        assert_eq!(files(&options), roots.each_ref().map(|path| path.join("nested/keep.txt")));
        options.globs.push(("restore.tmp".into(), false));
        assert_eq!(files(&options), roots.each_ref().map(|path| path.join("nested/restore.tmp")));
    }

    #[test]
    fn missing_path_does_not_end_traversal() {
        let temp = tempfile::tempdir().unwrap();
        fixture(temp.path(), "exists", "fixture").unwrap();
        let roots = [temp.path().join("missing"), temp.path().join("exists")];
        let mut entries = walk(&roots, &WalkOptions::default()).unwrap();
        assert!(!entries.next().unwrap().unwrap_err().ignore);
        assert_eq!(entries.next().unwrap().unwrap().path, roots[1]);
        assert!(entries.next().is_none());

        let opts = WalkOptions { terse_io_errors: true, ..WalkOptions::default() };
        let diagnostic = walk(&roots, &opts).unwrap().next().unwrap().unwrap_err();
        let cause = fs::metadata(&roots[0]).unwrap_err();
        assert_eq!(diagnostic.message, format!("{}: {cause}", roots[0].display()));
    }

    #[test]
    fn parent_repository_rules_can_be_disabled_independently() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fixture(root, ".git/HEAD", "ref: refs/heads/main\n").unwrap();
        fixture(root, ".git/info/exclude", "local.txt\n").unwrap();
        fixture(root, ".gitignore", "tracked.txt\n").unwrap();
        fixture(root, ".ignore", "tool.txt\n").unwrap();
        for file in ["local.txt", "tracked.txt", "tool.txt", "visible.txt"] {
            fixture(root, &format!("child/{file}"), "fixture").unwrap();
        }
        let child = root.join("child");
        let options = WalkOptions { sorted: true, ..WalkOptions::default() };
        assert_eq!(selected(&child, &options), [PathBuf::from("visible.txt")]);
        let options = WalkOptions { ignore_vcs: false, ..options };
        assert_eq!(
            selected(&child, &options),
            ["local.txt", "tracked.txt", "visible.txt"].map(PathBuf::from)
        );
        let options = WalkOptions { ignore_parent: false, ..options };
        assert_eq!(
            selected(&child, &options),
            ["local.txt", "tool.txt", "tracked.txt", "visible.txt"].map(PathBuf::from)
        );
    }

    // The default macOS volume rejects names that are not valid UTF-8.
    #[cfg(target_os = "linux")]
    #[test]
    fn file_paths_preserve_non_utf8_bytes() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let temp = tempfile::tempdir().unwrap();
        let name = OsStr::from_bytes(b"invalid-\xff.txt");
        fs::write(temp.path().join(name), "fixture").unwrap();
        assert_eq!(selected(temp.path(), &WalkOptions::default()), [PathBuf::from(name)]);
    }

    #[cfg(unix)]
    #[test]
    fn following_symlinks_reports_cycles() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fixture(root, "file", "fixture").unwrap();
        std::os::unix::fs::symlink(root, root.join("cycle")).unwrap();
        assert_eq!(selected(root, &WalkOptions::default()), [PathBuf::from("file")]);
        let results: Vec<_> =
            walk(&[root.to_owned()], &WalkOptions { follow: true, ..WalkOptions::default() })
                .unwrap()
                .collect();
        assert!(results
            .iter()
            .any(|result| result.as_ref().is_err_and(|err| err.message.contains("loop"))));
        assert!(results
            .iter()
            .any(|result| result.as_ref().is_ok_and(|file| file.path == root.join("file"))));
    }
}
