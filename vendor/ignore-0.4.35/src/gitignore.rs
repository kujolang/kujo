/*!
The gitignore module provides a way to match globs from a gitignore file
against file paths.

Note that this module implements the specification as described in the
`gitignore` man page from scratch. That is, this module does *not* shell out to
the `git` command line tool.
*/

use std::{
    fs::File,
    io::{BufRead, BufReader, ErrorKind, Read},
    path::{Path, PathBuf},
    sync::Arc,
};

use globset::{Candidate, GlobBuilder, GlobSet, GlobSetBuilder};

use crate::{
    Error, Match, PartialErrorBuilder,
    pathutil::{is_file_name, strip_prefix},
};

pub(crate) fn open_regular(path: impl AsRef<Path>) -> std::io::Result<File> {
    let path = path.as_ref();
    #[cfg(unix)]
    let file = {
        use rustix::fs::{Mode, OFlags, open};
        File::from(open(path, OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC, Mode::empty())?)
    };
    #[cfg(not(unix))]
    let file = {
        if !std::fs::metadata(path)?.is_file() {
            return Err(std::io::Error::other("expected a regular ignore file"));
        }
        File::open(path)?
    };
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::other("expected a regular ignore file"));
    }
    Ok(file)
}

/// Glob represents a single glob in a gitignore file.
///
/// This is used to report information about the highest precedent glob that
/// matched in one or more gitignore files.
#[derive(Clone, Debug)]
pub struct Glob {
    /// The file path that this glob was extracted from.
    from: Option<Arc<Path>>,
    /// The original glob string.
    original: String,
    /// The actual glob string used to convert to a regex.
    actual: String,
    /// Whether this is a whitelisted glob or not.
    is_whitelist: bool,
    /// Whether this glob should only match directories or not.
    is_only_dir: bool,
}

impl Glob {
    /// Returns the file path that defined this glob.
    pub fn from(&self) -> Option<&Path> {
        self.from.as_deref()
    }

    /// The original glob as it was defined in a gitignore file.
    pub fn original(&self) -> &str {
        &self.original
    }

    /// The actual glob that was compiled to respect gitignore
    /// semantics.
    pub fn actual(&self) -> &str {
        &self.actual
    }

    /// Whether this was a whitelisted glob or not.
    pub fn is_whitelist(&self) -> bool {
        self.is_whitelist
    }

    /// Whether this glob must match a directory or not.
    pub fn is_only_dir(&self) -> bool {
        self.is_only_dir
    }
}

/// Gitignore is a matcher for the globs in one or more gitignore files
/// in the same directory.
#[derive(Clone, Debug)]
pub struct Gitignore {
    set: GlobSet,
    root: PathBuf,
    globs: Vec<Glob>,
    num_ignores: u64,
    num_whitelists: u64,
    directories_only: bool,
    #[cfg(target_os = "linux")]
    basename_only: bool,
}

impl Gitignore {
    #[cfg(target_os = "linux")]
    pub(crate) fn restrict_to_component(mut self, component: &str) -> Self {
        if !self.basename_only {
            self.set.restrict_to_component(component);
            self.basename_only = self.set.uses_only_basename();
        }
        self
    }

    /// Creates a new gitignore matcher from the gitignore file path given.
    ///
    /// If it's desirable to include multiple gitignore files in a single
    /// matcher, or read gitignore globs from a different source, then
    /// use `GitignoreBuilder`.
    ///
    /// This always returns a valid matcher, even if it's empty. In particular,
    /// a Gitignore file can be partially valid, e.g., when one glob is invalid
    /// but the rest aren't.
    ///
    /// Note that I/O errors are ignored. For more granular control over
    /// errors, use `GitignoreBuilder`.
    pub fn new<P: AsRef<Path>>(
        gitignore_path: P,
    ) -> (Gitignore, Option<Error>) {
        let path = gitignore_path.as_ref();
        let parent = path.parent().unwrap_or(Path::new("/"));
        let mut builder = GitignoreBuilder::new(parent);
        let mut errs = PartialErrorBuilder::default();
        errs.maybe_push_ignore_io(builder.add(path));
        match builder.into_matcher() {
            Ok(gi) => (gi, errs.into_error_option()),
            Err(err) => {
                errs.push(err);
                (Gitignore::empty(), errs.into_error_option())
            }
        }
    }

    /// Creates a new gitignore matcher from the global ignore file, if one
    /// exists.
    ///
    /// The global config file path is specified by git's `core.excludesFile`
    /// config option.
    ///
    /// # Behavior
    ///
    /// This routine does its best to discover any global git exclude files.
    /// This will try to parse out the `excludesFile` config option in your
    /// global git configuration, if necessary.
    ///
    /// The specific things this routine tries (which are subject to change
    /// based on how git behaves) are:
    ///
    ///
    ///
    /// Git's config file location is `$HOME/.gitconfig`. If `$HOME/.gitconfig`
    /// does not exist or does not specify `core.excludesFile`, then
    /// `$XDG_CONFIG_HOME/git/ignore` is read. If `$XDG_CONFIG_HOME` is not
    /// set or is empty, then `$HOME/.config/git/ignore` is used instead.
    pub fn global() -> (Gitignore, Option<Error>) {
        match std::env::current_dir() {
            Ok(cwd) => GitignoreBuilder::new(cwd).build_global(),
            Err(err) => (Gitignore::empty(), Some(err.into())),
        }
    }

    /// Creates a new empty gitignore matcher that never matches anything.
    ///
    /// Its path is empty.
    pub fn empty() -> Gitignore {
        Gitignore::empty_with_root(PathBuf::from(""))
    }

    /// Creates a new empty gitignore matcher with the given root that never
    /// matches anything.
    fn empty_with_root(root: PathBuf) -> Gitignore {
        Gitignore {
            set: GlobSet::empty(),
            root,
            globs: vec![],
            num_ignores: 0,
            num_whitelists: 0,
            directories_only: true,
            #[cfg(target_os = "linux")]
            basename_only: true,
        }
    }

    /// Returns the directory containing this gitignore matcher.
    ///
    /// All matches are done relative to this path.
    pub fn path(&self) -> &Path {
        &*self.root
    }

    /// Returns true if and only if this gitignore has zero globs, and
    /// therefore never matches any file path.
    pub fn is_empty(&self) -> bool {
        self.set.is_empty()
    }

    pub(crate) fn has_file_rules(&self) -> bool {
        !self.directories_only
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn uses_only_basename(&self) -> bool {
        self.basename_only
    }

    /// Returns the total number of globs, which should be equivalent to
    /// `num_ignores + num_whitelists`.
    pub fn len(&self) -> usize {
        self.set.len()
    }

    /// Returns the total number of ignore globs.
    pub fn num_ignores(&self) -> u64 {
        self.num_ignores
    }

    /// Returns the total number of whitelisted globs.
    pub fn num_whitelists(&self) -> u64 {
        self.num_whitelists
    }

    /// Returns whether the given path (file or directory) matched a pattern in
    /// this gitignore matcher.
    ///
    /// `is_dir` should be true if the path refers to a directory and false
    /// otherwise.
    ///
    /// The given path is matched relative to the path given when building
    /// the matcher. Specifically, before matching `path`, its prefix (as
    /// determined by a common suffix of the directory containing this
    /// gitignore) is stripped. If there is no common suffix/prefix overlap,
    /// then `path` is assumed to be relative to this matcher.
    pub fn matched<P: AsRef<Path>>(
        &self,
        path: P,
        is_dir: bool,
    ) -> Match<&Glob> {
        if self.is_empty() || (!is_dir && self.directories_only) {
            return Match::None;
        }
        let path = path.as_ref();
        let stripped = self.strip(path);
        // Keep the directory name when stripping would consume the entire
        // path. Otherwise an unanchored glob cannot match the root itself.
        let candidate =
            if stripped.as_os_str().is_empty() { path } else { stripped };
        self.matched_stripped(candidate, is_dir)
    }

    /// Returns whether the given path (file or directory, and expected to be
    /// under the root) or any of its parent directories (up to the root)
    /// matched a pattern in this gitignore matcher.
    ///
    /// NOTE: This method is more expensive than walking the directory hierarchy
    /// top-to-bottom and matching the entries. But, is easier to use in cases
    /// when a list of paths are available without a hierarchy.
    ///
    /// NOTE: Unlike `git check-ignore`, a whitelist (negation) match on the
    /// path itself is returned immediately, even when an ancestor directory is
    /// ignored by the same matcher. Git never re-includes a path under an
    /// excluded directory that way, so callers that need git's directory-skip
    /// semantics should walk top-to-bottom instead of relying on this method.
    ///
    /// `is_dir` should be true if the path refers to a directory and false
    /// otherwise.
    ///
    /// The given path is matched relative to the path given when building
    /// the matcher. Specifically, before matching `path`, its prefix (as
    /// determined by a common suffix of the directory containing this
    /// gitignore) is stripped. If there is no common suffix/prefix overlap,
    /// then `path` is assumed to be relative to this matcher.
    ///
    /// # Panics
    ///
    /// This method panics if the given file path is not under the root path
    /// of this matcher.
    pub fn matched_path_or_any_parents<P: AsRef<Path>>(
        &self,
        path: P,
        is_dir: bool,
    ) -> Match<&Glob> {
        if self.is_empty() {
            return Match::None;
        }
        let mut path = self.strip(path.as_ref());
        assert!(!path.has_root(), "path is expected to be under the root");

        match self.matched_stripped(path, is_dir) {
            Match::None => (), // walk up
            a_match => return a_match,
        }
        while let Some(parent) = path.parent() {
            match self.matched_stripped(parent, /* is_dir */ true) {
                Match::None => path = parent, // walk up
                a_match => return a_match,
            }
        }
        Match::None
    }

    /// Like matched, but takes a path that has already been stripped.
    fn matched_stripped<P: AsRef<Path>>(
        &self,
        path: P,
        is_dir: bool,
    ) -> Match<&Glob> {
        if self.is_empty() || (!is_dir && self.directories_only) {
            return Match::None;
        }
        let path = path.as_ref();
        self.matched_candidate(&Candidate::new(path), is_dir)
    }

    pub(crate) fn matched_candidate(&self, candidate: &Candidate<'_>, is_dir: bool) -> Match<&Glob> {
        let Some(index) = self.set.last_matching_index(
            candidate, |index| is_dir || !self.globs[index].is_only_dir(),
        ) else {
            return Match::None;
        };
        let glob = &self.globs[index];
        if glob.is_whitelist() {
            Match::Whitelist(glob)
        } else {
            Match::Ignore(glob)
        }
    }

    // The prefix includes its trailing separator. An ordinary leaf cannot
    // alter component boundaries within it. If the matcher root can reach
    // into the leaf, leave the empty-result rule to matched().
    #[cfg(target_os = "linux")]
    pub(crate) fn leaf_prefix_len(&self, prefix: &Path) -> Option<usize> {
        let bytes = prefix.as_os_str().as_encoded_bytes();
        let dir = bytes.strip_prefix(b"./").unwrap_or(bytes);
        let root = self.root.as_os_str().as_encoded_bytes();
        if !dir.is_empty() && root.len() > dir.len() && root.starts_with(dir) {
            return None;
        }
        Some(self.strip(prefix).as_os_str().len())
    }

    /// Strips the given path such that it's suitable for matching with this
    /// gitignore matcher.
    fn strip<'a, P: 'a + AsRef<Path> + ?Sized>(
        &'a self,
        path: &'a P,
    ) -> &'a Path {
        let mut path = path.as_ref();
        // A leading ./ is completely superfluous. We also strip it from
        // our gitignore root path, so we need to strip it from our candidate
        // path too.
        if let Some(p) = strip_prefix("./", path) {
            path = p;
        }
        // Strip any common prefix between the candidate path and the root
        // of the gitignore, to make sure we get relative matching right.
        // BUT, a file name might not have any directory components to it,
        // in which case, we don't want to accidentally strip any part of the
        // file name.
        //
        // As an additional special case, if the root is just `.`, then we
        // shouldn't try to strip anything, e.g., when path begins with a `.`.
        if self.root != Path::new(".") && !is_file_name(path) {
            if let Some(p) = strip_prefix(&self.root, path) {
                path = p;
                // If we're left with a leading slash, get rid of it.
                if let Some(p) = strip_prefix("/", path) {
                    path = p;
                }
            }
        }
        path
    }
}

fn trim_trailing_unescaped_spaces(line: &str) -> &str {
    let trimmed = line.trim_end_matches(' ');
    if trimmed.len() == line.len() || !trimmed.ends_with('\\') {
        return trimmed;
    }
    // An odd run of backslashes escapes the first space in the suffix.
    let slashes = trimmed.as_bytes().iter().rev().take_while(|&&b| b == b'\\').count();
    &line[..trimmed.len() + slashes % 2]
}

// Only discard disjoint anchored rules whose normal strategy does not
// invoke the regex compiler. Other patterns still contribute diagnostics.
fn unrelated_anchored_rule(line: &str, scope: &str) -> bool {
    let literal = line.strip_prefix('!').unwrap_or(line);
    let rooted = literal.starts_with('/');
    let literal = literal.strip_prefix('/').unwrap_or(literal);
    let literal = literal.strip_suffix('/').unwrap_or(literal);
    let first = match literal.split_once('/') {
        Some((first, _)) => first,
        None if rooted => literal,
        None => return false,
    };
    if first == scope || literal.split('/').any(|part| matches!(part, "" | "." | "..")) {
        return false;
    }
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"._-/".contains(&byte);
    if literal.bytes().all(plain) {
        return true;
    }
    // A short single-star glob ending in a literal extension uses globset's
    // required-extension byte matcher. It cannot fail regex compilation.
    if literal.len() > 256
        || !literal.bytes().all(|byte| plain(byte) || byte == b'*')
        || literal.bytes().filter(|&byte| byte == b'*').count() != 1
        || !literal.rsplit_once('.').is_some_and(|(_, ext)| {
            !ext.is_empty() && !ext.contains(['/', '*'])
        })
    {
        return false;
    }
    if let Some((prefix, suffix)) = first.split_once('*') {
        scope.strip_prefix(prefix).and_then(|rest| rest.strip_suffix(suffix)).is_none()
    } else {
        true
    }
}

/// Builds a matcher for a single set of globs from a .gitignore file.
#[derive(Clone, Debug)]
pub struct GitignoreBuilder {
    builder: GlobSetBuilder,
    root: PathBuf,
    globs: Vec<Glob>,
    case_insensitive: bool,
    allow_unclosed_class: bool,
}

impl GitignoreBuilder {
    /// Create a new builder for a gitignore file.
    ///
    /// The path given should be the path at which the globs for this gitignore
    /// file should be matched. Note that paths are always matched relative
    /// to the root path given here. Generally, the root path should correspond
    /// to the *directory* containing a `.gitignore` file.
    pub fn new<P: AsRef<Path>>(root: P) -> GitignoreBuilder {
        let root = root.as_ref();
        GitignoreBuilder {
            builder: GlobSetBuilder::new(),
            root: strip_prefix("./", root).unwrap_or(root).to_path_buf(),
            globs: vec![],
            case_insensitive: false,
            allow_unclosed_class: true,
        }
    }

    pub(crate) fn pool_capacity(&mut self, capacity: Option<usize>) {
        if let Some(capacity) = capacity {
            self.builder.pool_capacity(capacity);
        }
    }

    /// Builds a new matcher from the globs added so far.
    ///
    /// Once a matcher is built, no new globs can be added to it.
    pub fn build(&self) -> Result<Gitignore, Error> {
        if self.globs.is_empty() {
            return Ok(Gitignore::empty_with_root(self.root.clone()));
        }
        Self::finish(self.builder.build(), self.root.clone(), self.globs.clone())
    }

    pub(crate) fn into_matcher(self) -> Result<Gitignore, Error> {
        if self.globs.is_empty() {
            return Ok(Gitignore::empty_with_root(self.root));
        }
        Self::finish(self.builder.into_set(), self.root, self.globs)
    }

    fn finish(
        set: Result<GlobSet, globset::Error>,
        root: PathBuf,
        globs: Vec<Glob>,
    ) -> Result<Gitignore, Error> {
        let set = set
            .map_err(|err| Error::Glob { glob: None, err: err.to_string() })?;
        let nwhite = globs.iter().filter(|g| g.is_whitelist()).count();
        Ok(Gitignore {
            #[cfg(target_os = "linux")]
            basename_only: set.uses_only_basename(),
            set,
            root,
            num_ignores: (globs.len() - nwhite) as u64,
            num_whitelists: nwhite as u64,
            directories_only: globs.iter().all(Glob::is_only_dir),
            globs,
        })
    }

    /// Build a global gitignore matcher using the configuration in this
    /// builder.
    ///
    /// This consumes ownership of the builder unlike `build` because it
    /// must mutate the builder to add the global gitignore globs.
    ///
    /// Note that this ignores the path given to this builder's constructor
    /// and instead derives the path automatically from git's global
    /// configuration.
    pub fn build_global(mut self) -> (Gitignore, Option<Error>) {
        match gitconfig_excludes_path() {
            None => (Gitignore::empty(), None),
            Some(path) => {
                if !path.is_file() {
                    (Gitignore::empty(), None)
                } else {
                    let mut errs = PartialErrorBuilder::default();
                    errs.maybe_push_ignore_io(self.add(path));
                    match self.into_matcher() {
                        Ok(gi) => (gi, errs.into_error_option()),
                        Err(err) => {
                            errs.push(err);
                            (Gitignore::empty(), errs.into_error_option())
                        }
                    }
                }
            }
        }
    }

    /// Add each glob from the file path given.
    ///
    /// The file given should be formatted as a `gitignore` file.
    ///
    /// Note that partial errors can be returned. For example, if there was
    /// a problem adding one glob, an error for that will be returned, but
    /// all other valid globs will still be added.
    pub fn add<P: AsRef<Path>>(&mut self, path: P) -> Option<Error> {
        let path = path.as_ref();
        match open_regular(path) {
            Ok(file) => self.add_open_file(file, path, None),
            Err(error) => Some(Error::Io(error).with_path(path)),
        }
    }

    pub(crate) fn add_open_file(
        &mut self,
        file: File,
        path: &Path,
        first_component: Option<&str>,
    ) -> Option<Error> {
        log::debug!("opened gitignore file: {}", path.display());
        const MAX_IGNORE_BYTES: u64 = 8 << 20;
        const MAX_IGNORE_LINES: u64 = 65_536;
        let mut rdr = BufReader::new(file.take(MAX_IGNORE_BYTES + 1));
        let source = Arc::<Path>::from(path);
        let mut errs = PartialErrorBuilder::default();
        let mut suppressed_errors = 0u64;
        let mut buffer = String::new();
        for lineno in 1.. {
            buffer.clear();
            let line = rdr.read_line(&mut buffer);
            if matches!(line, Ok(0)) {
                break;
            }
            if rdr.get_ref().limit() + rdr.buffer().len() as u64 == 0 || lineno > MAX_IGNORE_LINES {
                errs.push(
                    Error::Io(std::io::Error::new(
                        ErrorKind::InvalidData,
                        "ignore file exceeds the byte or line limit",
                    ))
                    .tagged(path, lineno),
                );
                break;
            }
            if let Err(err) = line {
                let kind = err.kind();
                if errs.0.len() < 16 {
                    errs.push(Error::Io(err).tagged(path, lineno));
                } else {
                    suppressed_errors += 1;
                }
                if kind == ErrorKind::InvalidData {
                    continue;
                }
                break;
            }
            // Match the line terminators stripped by BufRead::lines.
            let line = buffer
                .strip_suffix('\n')
                .map_or(buffer.as_str(), |line| line.strip_suffix('\r').unwrap_or(line));
            let line = if lineno == 1 { line.trim_start_matches('\u{feff}') } else { line };
            if let Some(component) = first_component {
                if !self.case_insensitive && unrelated_anchored_rule(line, component) {
                    continue;
                }
            }
            if let Err(err) = self.add_rule(Some(source.clone()), line) {
                if errs.0.len() < 16 {
                    errs.push(err.tagged(path, lineno));
                } else {
                    suppressed_errors += 1;
                }
            }
        }
        if suppressed_errors > 0 {
            errs.push(
                Error::Io(std::io::Error::new(
                    ErrorKind::InvalidData,
                    format!("{suppressed_errors} additional invalid ignore rules"),
                ))
                .with_path(path),
            );
        }
        errs.into_error_option()
    }

    /// Add each glob line from the string given.
    ///
    /// If this string came from a particular `gitignore` file, then its path
    /// should be provided here.
    ///
    /// The string given should be formatted as a `gitignore` file.
    #[cfg(test)]
    fn add_str(
        &mut self,
        from: Option<PathBuf>,
        gitignore: &str,
    ) -> Result<&mut GitignoreBuilder, Error> {
        for line in gitignore.lines() {
            self.add_line(from.clone(), line)?;
        }
        Ok(self)
    }

    /// Add a line from a gitignore file to this builder.
    ///
    /// If this line came from a particular `gitignore` file, then its path
    /// should be provided here.
    ///
    /// If the line could not be parsed as a glob, then an error is returned.
    pub fn add_line(
        &mut self,
        from: Option<PathBuf>,
        line: &str,
    ) -> Result<&mut GitignoreBuilder, Error> {
        self.add_rule(from.map(Arc::<Path>::from), line)
    }

    fn add_rule(
        &mut self,
        from: Option<Arc<Path>>,
        mut line: &str,
    ) -> Result<&mut GitignoreBuilder, Error> {
        if line.starts_with("#") {
            return Ok(self);
        }
        line = trim_trailing_unescaped_spaces(line);
        if line.is_empty() {
            return Ok(self);
        }
        let mut glob = Glob {
            from,
            original: line.to_string(),
            actual: String::new(),
            is_whitelist: false,
            is_only_dir: false,
        };
        let mut is_absolute = false;
        if line.starts_with("\\!") || line.starts_with("\\#") {
            line = &line[1..];
            is_absolute = line.chars().nth(0) == Some('/');
        } else {
            if line.starts_with("!") {
                glob.is_whitelist = true;
                line = &line[1..];
            }
            if line.starts_with("/") {
                // `man gitignore` says that if a glob starts with a slash,
                // then the glob can only match the beginning of a path
                // (relative to the location of gitignore). We achieve this by
                // simply banning wildcards from matching /.
                line = &line[1..];
                is_absolute = true;
            }
        }
        // A negation marker (or slash) with nothing after it leaves no pattern
        // behind. Git treats such a line as a no-op (gitignore(5)); if we keep
        // it, it compiles to a glob matching everything (e.g., "**/" for a
        // bare "!"), which re-includes the entire subtree.
        if line.is_empty() {
            return Ok(self);
        }
        // If it ends with a slash, then this should only match directories,
        // but the slash should otherwise not be used while globbing.
        if line.as_bytes().last() == Some(&b'/') {
            glob.is_only_dir = true;
            line = &line[..line.len() - 1];
            // If the slash was escaped, then remove the escape.
            // See: https://github.com/BurntSushi/ripgrep/issues/2236
            if line.as_bytes().last() == Some(&b'\\') {
                line = &line[..line.len() - 1];
            }
        }
        // Rules without a slash apply to the basename at any depth.
        let prefix = if !is_absolute && !line.as_bytes().contains(&b'/') && line != "**" {
            "**/"
        } else {
            ""
        };
        // A trailing /** matches the contents of a directory.
        let suffix = if line.ends_with("/**") { "/*" } else { "" };
        glob.actual = String::with_capacity(prefix.len() + line.len() + suffix.len());
        glob.actual.push_str(prefix);
        glob.actual.push_str(line);
        glob.actual.push_str(suffix);
        let parsed = GlobBuilder::new(&glob.actual)
            .literal_separator(true)
            .case_insensitive(self.case_insensitive)
            .backslash_escape(true)
            .allow_unclosed_class(self.allow_unclosed_class)
            .build()
            .map_err(|err| Error::Glob {
                glob: Some(glob.original.clone()),
                err: err.kind().to_string(),
            })?;
        self.builder.add(parsed);
        self.globs.push(glob);
        Ok(self)
    }

    /// Toggle whether the globs should be matched case insensitively or not.
    ///
    /// When this option is changed, only globs added after the change will be
    /// affected.
    ///
    /// This is disabled by default.
    pub fn case_insensitive(
        &mut self,
        yes: bool,
    ) -> Result<&mut GitignoreBuilder, Error> {
        // TODO: This should not return a `Result`. Fix this in the next semver
        // release.
        self.case_insensitive = yes;
        Ok(self)
    }

    /// Toggle whether unclosed character classes are allowed. When allowed,
    /// a `[` without a matching `]` is treated literally instead of resulting
    /// in a parse error.
    ///
    /// For example, if this is set then the glob `[abc` will be treated as the
    /// literal string `[abc` instead of returning an error.
    ///
    /// By default, this is true in order to match established `gitignore`
    /// semantics. Generally speaking, enabling this leads to worse failure
    /// modes since the glob parser becomes more permissive. You might want to
    /// enable this when compatibility (e.g., with POSIX glob implementations)
    /// is more important than good error messages.
    pub fn allow_unclosed_class(
        &mut self,
        yes: bool,
    ) -> &mut GitignoreBuilder {
        self.allow_unclosed_class = yes;
        self
    }
}

/// Return the file path of the current environment's global gitignore file.
///
/// Note that the file path returned may not exist.
pub fn gitconfig_excludes_path() -> Option<PathBuf> {
    // When GIT_CONFIG_GLOBAL is set, it replaces both $HOME/.gitconfig and
    // $XDG_CONFIG_HOME/git/config (per git 2.32+). Otherwise, git supports
    // $HOME/.gitconfig and $XDG_CONFIG_HOME/git/config simultaneously, where
    // $HOME/.gitconfig takes precedent.
    gitconfig_global_env_contents()
        .and_then(|x| parse_excludes_file(&x))
        .or_else(|| {
            gitconfig_home_contents().and_then(|x| parse_excludes_file(&x))
        })
        .or_else(|| {
            gitconfig_xdg_contents().and_then(|x| parse_excludes_file(&x))
        })
        // System-level config has the lowest priority for core.excludesFile.
        // GIT_CONFIG_SYSTEM overrides the default /etc/gitconfig path.
        .or_else(|| {
            gitconfig_system_contents().and_then(|x| parse_excludes_file(&x))
        })
        .or_else(excludes_file_default)
}

/// Returns the file contents of git's global config file from the path
/// specified by the `GIT_CONFIG_GLOBAL` environment variable.
fn gitconfig_global_env_contents() -> Option<Vec<u8>> {
    let path = std::env::var_os("GIT_CONFIG_GLOBAL").map(PathBuf::from)?;
    if path.as_os_str().is_empty() {
        return None;
    }
    read_gitconfig(&path)
}

/// Returns the file contents of git's system-level config file.
///
/// Checks `GIT_CONFIG_SYSTEM` first, then falls back to `/etc/gitconfig`.
fn gitconfig_system_contents() -> Option<Vec<u8>> {
    let path = std::env::var_os("GIT_CONFIG_SYSTEM")
        .map(PathBuf::from)
        .filter(|x| !x.as_os_str().is_empty())
        .unwrap_or_else(|| PathBuf::from("/etc/gitconfig"));
    read_gitconfig(&path)
}

/// Returns the file contents of git's global config file, if one exists, in
/// the user's home directory.
fn gitconfig_home_contents() -> Option<Vec<u8>> {
    let home = home_dir()?;
    read_gitconfig(&home.join(".gitconfig"))
}

/// Returns the file contents of git's global config file, if one exists, in
/// the user's XDG_CONFIG_HOME directory.
fn gitconfig_xdg_contents() -> Option<Vec<u8>> {
    let path = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|x| !x.as_os_str().is_empty())
        .or_else(|| home_dir().map(|p| p.join(".config")))
        .map(|x| x.join("git/config"))?;
    read_gitconfig(&path)
}

fn read_gitconfig(path: &Path) -> Option<Vec<u8>> {
    let mut file = open_regular(path).ok()?;
    let mut contents = vec![];
    file.read_to_end(&mut contents).ok().map(|_| contents)
}

/// Returns the default file path for a global .gitignore file.
///
/// Specifically, this respects XDG_CONFIG_HOME.
fn excludes_file_default() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|x| !x.as_os_str().is_empty())
        .or_else(|| home_dir().map(|p| p.join(".config")))
        .map(|x| x.join("git/ignore"))
}

/// Extract git's `core.excludesfile` config setting from the raw file contents
/// given.
fn parse_excludes_file(data: &[u8]) -> Option<PathBuf> {
    use std::sync::OnceLock;

    use regex_automata::{meta::Regex, util::syntax};

    // The byte regex requires this literal with ASCII case folding. Most
    // Git configurations have no override and need no regex compiler.
    const KEY: &[u8] = b"excludesfile";
    if !memchr::memchr2_iter(b'e', b'E', data).any(|start| {
        data.get(start..start + KEY.len())
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(KEY))
    }) {
        return None;
    }

    // N.B. This is the lazy approach, and isn't technically correct, but
    // probably works in more circumstances. I guess we would ideally have
    // a full INI parser. Yuck.
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::builder()
            .configure(Regex::config().utf8_empty(false))
            .syntax(syntax::Config::new().utf8(false))
            .build(r#"(?im-u)^\s*excludesfile\s*=\s*"?\s*(\S+?)\s*"?\s*$"#)
            .unwrap()
    });
    // We don't care about amortizing allocs here I think. This should only
    // be called ~once per traversal or so? (Although it's not guaranteed...)
    let mut caps = re.create_captures();
    re.captures(data, &mut caps);
    let span = caps.get_group(1)?;
    let candidate = &data[span];
    std::str::from_utf8(candidate).ok().map(|s| PathBuf::from(expand_tilde(s)))
}

/// Expands a leading ~ in file paths to the value of $HOME.
///
/// Like git, only a ~ at the start of the path is expanded, so paths like
/// `C:/PROGRA~1/foo` are kept as is. The `~user` form is not supported.
fn expand_tilde(path: &str) -> String {
    let Some(rest) = path.strip_prefix('~') else {
        return path.to_string();
    };
    if !rest.is_empty() && !rest.starts_with(std::path::is_separator) {
        return path.to_string();
    }
    let home = match home_dir() {
        None => return path.to_string(),
        Some(home) => home.to_string_lossy().into_owned(),
    };
    format!("{home}{rest}")
}

/// Returns the location of the user's home directory.
fn home_dir() -> Option<PathBuf> {
    // We're fine with using std::env::home_dir for now. Its bugs are, IMO,
    // pretty minor corner cases.
    #![allow(deprecated)]
    std::env::home_dir()
}

#[cfg(test)]
mod tests {
    #[test]
    fn global_excludes_file_retains_byte_regex_behavior() {
        use super::parse_excludes_file;
        use std::path::PathBuf;

        assert_eq!(parse_excludes_file(b"[user]\n\tname = Eve\n"), None);
        assert_eq!(parse_excludes_file(b"# excludesfile = unused\n"), None);
        assert_eq!(parse_excludes_file(b"\tExclude\xc5\xbfFile = ignored"), None);
        assert_eq!(
            parse_excludes_file(b"\xff\n[CORE]\n \t ExcludeSFiLe = \"rules.gitignore\"\r\n"),
            Some(PathBuf::from("rules.gitignore")),
        );
    }

    #[test]
    fn scoped_ignore_prunes_only_infallible_unrelated_patterns() {
        for pattern in ["/else/traces.log", "else/*-trace.log", "/pre*.log", "/else*/a.log"] {
            assert!(super::unrelated_anchored_rule(pattern, "src"), "{pattern}");
        }
        for pattern in [
            "/src/*-trace.log", "s*/a.log", "trace.log", "**/logs/a.log",
            "/else/{a,b}.log", "/else/**/a.log", "/else/x[.log", "/else/*.",
        ] {
            assert!(!super::unrelated_anchored_rule(pattern, "src"), "{pattern}");
        }
    }

    use std::{io::ErrorKind, path::Path};

    use super::{Gitignore, GitignoreBuilder};
    use crate::tests::TempDir;

    fn gi_from_str<P: AsRef<Path>>(root: P, s: &str) -> Gitignore {
        let mut builder = GitignoreBuilder::new(root);
        builder.add_str(None, s).unwrap();
        builder.build().unwrap()
    }

    #[test]
    fn scoped_extension_rules_keep_matches_and_invalid_diagnostics() {
        use super::unrelated_anchored_rule;

        for rule in [
            "/data/*.db", "!tests/run*.out", "artifacts/*-info.json/",
            "/*.sqlite", "/video-*/captions.ass", "!/src-*/test.rs",
        ] {
            assert!(unrelated_anchored_rule(rule, "src"), "{rule:?}");
        }
        for rule in [
            "/src/*.rs", "*.db", "docs.1/chapter*", "/src*/test.rs",
            "/*src/one.rs", "/s*c/two.rs",
            "docs/**/x.rs", "docs/[ab]*.rs", "docs/{a,b}.rs", "docs/*.",
            "docs/*.rs/{", "docs//*",
        ] {
            assert!(!unrelated_anchored_rule(rule, "src"), "{rule:?}");
        }
    }

    #[test]
    fn last_applicable_rule_wins_across_match_strategies() {
        let gi = gi_from_str(
            ".",
            "*.rs\n!keep.rs\n/keep.rs/\n**/keep.r?\n!keep.rs/\n",
        );
        assert!(gi.matched("keep.rs", false).is_ignore());
        assert!(gi.matched("keep.rs", true).is_whitelist());

        let gi = gi_from_str(".", "*.rs\n!keep.rs\n/keep.rs/\n");
        assert!(gi.matched("keep.rs", false).is_whitelist());
        assert!(gi.matched("keep.rs", true).is_ignore());
    }

    #[test]
    fn invalid_utf8_preserves_later_patterns() {
        let td = TempDir::new().unwrap();
        let path = td.path().join(".gitignore");
        std::fs::write(
            &path,
            b"\xef\xbb\xbfbefore\r\n\xff\xfe\r\nafter\r\nspace\\ \r\nlast",
        )
        .unwrap();
        let mut builder = GitignoreBuilder::new(td.path());
        let err = builder.add(&path).unwrap();
        assert!(err.to_string().contains("line 2"));
        assert_eq!(err.io_error().unwrap().kind(), ErrorKind::InvalidData);
        let gi = builder.into_matcher().unwrap();
        assert!(gi.matched("before", false).is_ignore());
        let after = gi.matched("after", false);
        assert!(after.is_ignore());
        assert_eq!(after.inner().unwrap().from(), Some(path.as_path()));
        assert!(gi.matched("space ", false).is_ignore());
        assert!(gi.matched("last", false).is_ignore());
    }

    macro_rules! ignored {
        ($name:ident, $root:expr, $gi:expr, $path:expr) => {
            ignored!($name, $root, $gi, $path, false);
        };
        ($name:ident, $root:expr, $gi:expr, $path:expr, $is_dir:expr) => {
            #[test]
            fn $name() {
                let gi = gi_from_str($root, $gi);
                assert!(gi.matched($path, $is_dir).is_ignore());
            }
        };
    }

    macro_rules! not_ignored {
        ($name:ident, $root:expr, $gi:expr, $path:expr) => {
            not_ignored!($name, $root, $gi, $path, false);
        };
        ($name:ident, $root:expr, $gi:expr, $path:expr, $is_dir:expr) => {
            #[test]
            fn $name() {
                let gi = gi_from_str($root, $gi);
                assert!(!gi.matched($path, $is_dir).is_ignore());
            }
        };
    }

    const ROOT: &'static str = "/home/foobar/rust/rg";

    // See: https://github.com/BurntSushi/ripgrep/issues/1764
    #[test]
    fn root_directory() {
        for root in ["/home/andrew/foo", "src/foo", "./src/foo"] {
            let gi = gi_from_str(root, "foo/");
            assert!(gi.matched(root, true).is_ignore());
            assert!(gi.matched(root, false).is_none());
            assert!(gi.matched(format!("{root}/foo"), true).is_ignore());

            // Parent matching only considers paths below the root. The root
            // itself must still strip to an empty path without panicking.
            assert!(gi.matched_path_or_any_parents(root, true).is_none());

            let gi = gi_from_str(root, "/foo/");
            assert!(gi.matched(root, true).is_none());
            assert!(gi.matched(format!("{root}/foo"), true).is_ignore());
        }
    }

    ignored!(ig1, ROOT, "months", "months");
    ignored!(ig2, ROOT, "*.lock", "Cargo.lock");
    ignored!(ig3, ROOT, "*.rs", "src/main.rs");
    ignored!(ig4, ROOT, "src/*.rs", "src/main.rs");
    ignored!(ig5, ROOT, "/*.c", "cat-file.c");
    ignored!(ig6, ROOT, "/src/*.rs", "src/main.rs");
    ignored!(ig7, ROOT, "!src/main.rs\n*.rs", "src/main.rs");
    ignored!(ig8, ROOT, "foo/", "foo", true);
    ignored!(ig9, ROOT, "**/foo", "foo");
    ignored!(ig10, ROOT, "**/foo", "src/foo");
    ignored!(ig11, ROOT, "**/foo/**", "src/foo/bar");
    ignored!(ig12, ROOT, "**/foo/**", "wat/src/foo/bar/baz");
    ignored!(ig13, ROOT, "**/foo/bar", "foo/bar");
    ignored!(ig14, ROOT, "**/foo/bar", "src/foo/bar");
    ignored!(ig15, ROOT, "abc/**", "abc/x");
    ignored!(ig16, ROOT, "abc/**", "abc/x/y");
    ignored!(ig17, ROOT, "abc/**", "abc/x/y/z");
    ignored!(ig18, ROOT, "a/**/b", "a/b");
    ignored!(ig19, ROOT, "a/**/b", "a/x/b");
    ignored!(ig20, ROOT, "a/**/b", "a/x/y/b");
    ignored!(ig21, ROOT, r"\!xy", "!xy");
    ignored!(ig22, ROOT, r"\#foo", "#foo");
    ignored!(ig23, ROOT, "foo", "./foo");
    ignored!(ig24, ROOT, "target", "grep/target");
    ignored!(ig25, ROOT, "Cargo.lock", "./tabwriter-bin/Cargo.lock");
    ignored!(ig26, ROOT, "/foo/bar/baz", "./foo/bar/baz");
    ignored!(ig27, ROOT, "foo/", "xyz/foo", true);
    ignored!(ig28, "./src", "/llvm/", "./src/llvm", true);
    ignored!(ig29, ROOT, "node_modules/ ", "node_modules", true);
    ignored!(ig30, ROOT, "**/", "foo/bar", true);
    ignored!(ig31, ROOT, "path1/*", "path1/foo");
    ignored!(ig32, ROOT, ".a/b", ".a/b");
    ignored!(ig33, "./", ".a/b", ".a/b");
    ignored!(ig34, ".", ".a/b", ".a/b");
    ignored!(ig35, "./.", ".a/b", ".a/b");
    ignored!(ig36, "././", ".a/b", ".a/b");
    ignored!(ig37, "././.", ".a/b", ".a/b");
    ignored!(ig38, ROOT, "\\[", "[");
    ignored!(ig39, ROOT, "\\?", "?");
    ignored!(ig40, ROOT, "\\*", "*");
    ignored!(ig41, ROOT, "\\a", "a");
    ignored!(ig42, ROOT, "s*.rs", "sfoo.rs");
    ignored!(ig43, ROOT, "**", "foo.rs");
    ignored!(ig44, ROOT, "**/**/*", "a/foo.rs");

    not_ignored!(ignot1, ROOT, "amonths", "months");
    not_ignored!(ignot2, ROOT, "monthsa", "months");
    not_ignored!(ignot3, ROOT, "/src/*.rs", "src/grep/src/main.rs");
    not_ignored!(ignot4, ROOT, "/*.c", "mozilla-sha1/sha1.c");
    not_ignored!(ignot5, ROOT, "/src/*.rs", "src/grep/src/main.rs");
    not_ignored!(ignot6, ROOT, "*.rs\n!src/main.rs", "src/main.rs");
    not_ignored!(ignot7, ROOT, "foo/", "foo", false);
    not_ignored!(ignot8, ROOT, "**/foo/**", "wat/src/afoo/bar/baz");
    not_ignored!(ignot9, ROOT, "**/foo/**", "wat/src/fooa/bar/baz");
    not_ignored!(ignot10, ROOT, "**/foo/bar", "foo/src/bar");
    not_ignored!(ignot11, ROOT, "#foo", "#foo");
    not_ignored!(ignot12, ROOT, "\n\n\n", "foo");
    not_ignored!(ignot13, ROOT, "foo/**", "foo", true);
    not_ignored!(
        ignot14,
        "./third_party/protobuf",
        "m4/ltoptions.m4",
        "./third_party/protobuf/csharp/src/packages/repositories.config"
    );
    not_ignored!(ignot15, ROOT, "!/bar", "foo/bar");
    not_ignored!(ignot16, ROOT, "*\n!**/", "foo", true);
    not_ignored!(ignot17, ROOT, "src/*.rs", "src/grep/src/main.rs");
    not_ignored!(ignot18, ROOT, "path1/*", "path2/path1/foo");
    not_ignored!(ignot19, ROOT, "s*.rs", "src/foo.rs");

    // A bare "!" leaves no pattern behind, the way git treats it. Git allows
    // a negation marker with nothing after it, but that means the line is a
    // no-op (gitignore(5)): it neither ignores nor re-includes anything.
    // Previously, ripgrep compiled a bare "!" into a "**/" whitelist that
    // matched everything, re-including the whole subtree.
    ignored!(ig_bare_negation_after_ignore, ROOT, ".venv\n!", "a/.venv");
    ignored!(ig_bare_negation_cancels_ignore, ROOT, "*.tmp\n!", "a/x.tmp");
    ignored!(ig_ignore_after_bare_negation, ROOT, "!\n*.tmp", "a/x.tmp");
    not_ignored!(ig_bare_negation_only, ROOT, "!", "a/x.tmp");

    #[test]
    fn test_issue_2745() {
        let gi = GitignoreBuilder::new(ROOT)
            .add_str(None, r#"*[\<\>\:\"\/\\\|\?\*]*"#)
            .unwrap()
            .build()
            .unwrap();
        assert!(
            !gi.matched("folder/bar.txt", false).is_ignore(),
            "folder/bar.txt should not be ignored"
        );
        assert!(
            !gi.matched("foo.txt", false).is_ignore(),
            "foo.txt should not be ignored"
        );
    }

    fn bytes(s: &str) -> Vec<u8> {
        s.to_string().into_bytes()
    }

    fn path_string<P: AsRef<Path>>(path: P) -> String {
        path.as_ref().to_str().unwrap().to_string()
    }

    #[test]
    fn trailing_spaces_after_escaped_space() {
        let gi = gi_from_str(ROOT, "foo\\   ");
        assert!(gi.matched("foo ", false).is_ignore());
        assert!(!gi.matched("foo", false).is_ignore());
        assert!(!gi.matched("foo  ", false).is_ignore());
    }

    #[test]
    fn trailing_unescaped_spaces() {
        let gi = gi_from_str(ROOT, "foo  ");
        assert!(gi.matched("foo", false).is_ignore());
        assert!(!gi.matched("foo ", false).is_ignore());
    }

    #[test]
    fn trailing_escaped_space() {
        let gi = gi_from_str(ROOT, "foo\\ ");
        assert!(gi.matched("foo ", false).is_ignore());
        assert!(!gi.matched("foo", false).is_ignore());
    }

    #[test]
    fn trailing_spaces_follow_backslash_parity() {
        use super::trim_trailing_unescaped_spaces as trim;

        assert_eq!(trim("é\\\\  "), "é\\\\");
        assert_eq!(trim("é\\\\\\  "), "é\\\\\\ ");
        assert_eq!(trim("é\\	 "), "é\\	");
    }

    #[test]
    fn parse_excludes_file1() {
        let data = bytes("[core]\nexcludesFile = /foo/bar");
        let got = super::parse_excludes_file(&data).unwrap();
        assert_eq!(path_string(got), "/foo/bar");
    }

    #[test]
    fn parse_excludes_file2() {
        let data = bytes("[core]\nexcludesFile = ~/foo/bar");
        let got = super::parse_excludes_file(&data).unwrap();
        assert_eq!(path_string(got), super::expand_tilde("~/foo/bar"));
    }

    #[test]
    fn parse_excludes_file3() {
        let data = bytes("[core]\nexcludeFile = /foo/bar");
        assert!(super::parse_excludes_file(&data).is_none());
    }

    #[test]
    fn parse_excludes_file4() {
        let data = bytes("[core]\nexcludesFile = \"~/foo/bar\"");
        let got = super::parse_excludes_file(&data);
        assert_eq!(
            path_string(got.unwrap()),
            super::expand_tilde("~/foo/bar")
        );
    }

    #[test]
    fn parse_excludes_file5() {
        let data = bytes("[core]\nexcludesFile = \" \"~/foo/bar \" \"");
        assert!(super::parse_excludes_file(&data).is_none());
    }

    #[test]
    fn parse_excludes_file6() {
        let data = bytes("[core]\nexcludesFile = C:/Users/RUNNER~1/foo/bar");
        let got = super::parse_excludes_file(&data).unwrap();
        assert_eq!(path_string(got), "C:/Users/RUNNER~1/foo/bar");
    }

    #[test]
    fn expand_tilde_leading() {
        let Some(home) = super::home_dir() else { return };
        let home = home.to_str().unwrap();
        assert_eq!(super::expand_tilde("~"), home);
        assert_eq!(
            super::expand_tilde("~/foo/bar"),
            format!("{home}/foo/bar")
        );
        #[cfg(windows)]
        assert_eq!(super::expand_tilde(r"~\foo"), format!(r"{home}\foo"));
        #[cfg(not(windows))]
        assert_eq!(super::expand_tilde(r"~\foo"), r"~\foo");
    }

    #[test]
    fn expand_tilde_not_leading() {
        for path in [
            "/foo/bar",
            "/foo~/bar",
            "/foo/~/bar",
            "C:/PROGRA~1/foo",
            // %TEMP% on GitHub Actions Windows runners, as an 8.3 short name:
            "C:/Users/RUNNER~1/AppData/Local/Temp/foo",
        ] {
            assert_eq!(super::expand_tilde(path), path);
        }
    }

    // See: https://github.com/BurntSushi/ripgrep/issues/106
    #[test]
    fn regression_106() {
        gi_from_str("/", " ");
    }

    #[test]
    fn case_insensitive() {
        let gi = GitignoreBuilder::new(ROOT)
            .case_insensitive(true)
            .unwrap()
            .add_str(None, "*.html")
            .unwrap()
            .build()
            .unwrap();
        assert!(gi.matched("foo.html", false).is_ignore());
        assert!(gi.matched("foo.HTML", false).is_ignore());
        assert!(!gi.matched("foo.htm", false).is_ignore());
        assert!(!gi.matched("foo.HTM", false).is_ignore());
    }

    ignored!(cs1, ROOT, "*.html", "foo.html");
    not_ignored!(cs2, ROOT, "*.html", "foo.HTML");
    not_ignored!(cs3, ROOT, "*.html", "foo.htm");
    not_ignored!(cs4, ROOT, "*.html", "foo.HTM");

    // An empty builder must still retain the root it was created with.
    // Callers that build a matcher per directory use `path()` to walk
    // relative to it, so dropping the root breaks them.
    //
    // See: https://github.com/BurntSushi/ripgrep/issues/3584
    #[test]
    fn empty_builder_preserves_root() {
        let gi = GitignoreBuilder::new(ROOT).build().unwrap();
        assert_eq!(gi.path(), Path::new(ROOT));
        assert!(gi.is_empty());
        assert_eq!(0, gi.len());
        assert_eq!(0, gi.num_ignores());
        assert_eq!(0, gi.num_whitelists());
        assert!(!gi.matched("anything", false).is_ignore());
    }
}
