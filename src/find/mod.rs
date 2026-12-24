//! Native discovery over the same ignore walker as grep.

pub(crate) mod cli;
mod confined;
mod regex_suffix;
pub use cli::cli;
#[doc(hidden)]
pub use cli::{cli_from_process_args, cli_status, try_simple_cli};

use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
        mpsc::{self, Receiver, SyncSender},
        Arc,
    },
    thread::JoinHandle,
    time::{Duration, Instant, SystemTime},
};

use bstr::ByteSlice;
use cap_std::fs::Metadata;
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use ignore::{
    DirEntry, ParallelVisitor, ParallelVisitorBuilder, WalkBuilder, WalkParallel, WalkState,
};
use regex_automata::{meta, nfa::thompson::WhichCaptures, util::syntax, MatchKind};
use serde::Serialize;

use crate::search::walk::{prepare_walk_for, WalkOptions};

const MAX_ROOTS: usize = 1024;
const MAX_PATTERN_BYTES: usize = 1 << 20;
const PARALLEL_MAX_DEPTH: usize = 256;
const RESULT_QUEUE: usize = 256;
pub const DEFAULT_SORT_BYTES: usize = 64 << 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PatternKind {
    #[default]
    Regex,
    Glob,
    Fixed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Case {
    #[default]
    Smart,
    Sensitive,
    Insensitive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    File,
    Directory,
    Symlink,
    Socket,
    Pipe,
    BlockDevice,
    CharDevice,
    Other,
}

impl Kind {
    fn mask(self) -> u16 {
        1 << (self as u16)
    }

    fn of(kind: fs::FileType) -> Self {
        if kind.is_file() {
            return Self::File;
        }
        if kind.is_dir() {
            return Self::Directory;
        }
        if kind.is_symlink() {
            return Self::Symlink;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileTypeExt;
            if kind.is_socket() {
                return Self::Socket;
            }
            if kind.is_fifo() {
                return Self::Pipe;
            }
            if kind.is_block_device() {
                return Self::BlockDevice;
            }
            if kind.is_char_device() {
                return Self::CharDevice;
            }
        }
        Self::Other
    }

    #[cfg(target_os = "linux")]
    fn of_linux(kind: rustix::fs::FileType) -> Self {
        use rustix::fs::FileType;
        match kind {
            FileType::RegularFile => Self::File,
            FileType::Directory => Self::Directory,
            FileType::Symlink => Self::Symlink,
            FileType::Socket => Self::Socket,
            FileType::Fifo => Self::Pipe,
            FileType::BlockDevice => Self::BlockDevice,
            FileType::CharacterDevice => Self::CharDevice,
            _ => Self::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Directory => "directory",
            Self::Symlink => "symlink",
            Self::Socket => "socket",
            Self::Pipe => "pipe",
            Self::BlockDevice => "block_device",
            Self::CharDevice => "char_device",
            Self::Other => "other",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    AtLeast(u64),
    AtMost(u64),
    Exact(u64),
}

impl Size {
    fn matches(self, bytes: u64) -> bool {
        match self {
            Self::AtLeast(limit) => bytes >= limit,
            Self::AtMost(limit) => bytes <= limit,
            Self::Exact(limit) => bytes == limit,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Options {
    pub roots: Vec<PathBuf>,
    pub patterns: Vec<String>,
    pub pattern_kind: PatternKind,
    pub case: Case,
    pub full_path: bool,
    pub hidden: bool,
    pub ignore: bool,
    pub vcs_ignore: bool,
    pub require_git: bool,
    pub follow: bool,
    pub one_file_system: bool,
    pub min_depth: usize,
    pub max_depth: Option<usize>,
    pub kinds: Vec<Kind>,
    pub empty: bool,
    pub executable: bool,
    pub extensions: Vec<String>,
    pub exclusions: Vec<String>,
    pub sizes: Vec<Size>,
    pub modified_after: Option<SystemTime>,
    pub modified_before: Option<SystemTime>,
    pub metadata: bool,
    pub sorted: bool,
    pub max_sort_bytes: usize,
    pub threads: usize,
    pub max_results: Option<u64>,
    /// Bounds walker steps, including candidates rejected by ignore and match filters.
    pub max_visits: Option<u64>,
    pub timeout: Option<Duration>,
    pub cancellation: Option<Arc<AtomicBool>>,
    /// Open this directory as the authority for descriptor-relative discovery.
    pub confined_to: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            roots: vec![PathBuf::from(".")],
            patterns: Vec::new(),
            pattern_kind: PatternKind::Regex,
            case: Case::Smart,
            full_path: false,
            hidden: false,
            ignore: true,
            vcs_ignore: true,
            require_git: true,
            follow: false,
            one_file_system: false,
            min_depth: 1,
            max_depth: None,
            kinds: Vec::new(),
            empty: false,
            executable: false,
            extensions: Vec::new(),
            exclusions: Vec::new(),
            sizes: Vec::new(),
            modified_after: None,
            modified_before: None,
            metadata: false,
            sorted: false,
            max_sort_bytes: DEFAULT_SORT_BYTES,
            threads: 1,
            max_results: None,
            max_visits: None,
            timeout: None,
            cancellation: None,
            confined_to: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub depth: usize,
    pub kind: Kind,
    pub symlink: bool,
    pub metadata: Option<Metadata>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidOptions,
    OutsideRoot,
    Io,
    IgnoreRule,
    PermissionDenied,
    SymlinkLoop,
    Cancelled,
    Deadline,
    VisitLimit,
    SortLimit,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidOptions => "invalid_options",
            Self::OutsideRoot => "outside_root",
            Self::Io => "io",
            Self::IgnoreRule => "ignore_rule",
            Self::PermissionDenied => "permission_denied",
            Self::SymlinkLoop => "symlink_loop",
            Self::Cancelled => "cancelled",
            Self::Deadline => "deadline",
            Self::VisitLimit => "visit_limit",
            Self::SortLimit => "sort_limit",
        }
    }
}

#[derive(Debug)]
pub struct Diagnostic {
    pub code: ErrorCode,
    pub path: Option<PathBuf>,
    pub message: String,
}

impl Diagnostic {
    fn new(code: ErrorCode, message: impl ToString) -> Self {
        Self { code, path: None, message: message.to_string() }
    }

    fn invalid(message: impl ToString) -> Self {
        Self::new(ErrorCode::InvalidOptions, message)
    }

    fn at(mut self, path: &Path) -> Self {
        self.path = Some(path.to_owned());
        self
    }

    fn from_walk(error: &ignore::Error, ignore_rule: bool) -> Self {
        fn details(error: &ignore::Error) -> (Option<&Path>, bool) {
            match error {
                ignore::Error::WithPath { path, err } => (Some(path), details(err).1),
                ignore::Error::WithDepth { err, .. }
                | ignore::Error::WithLineNumber { err, .. } => details(err),
                ignore::Error::Loop { child, .. } => (Some(child), true),
                _ => (None, false),
            }
        }
        let (path, cycle) = details(error);
        let code = if ignore_rule {
            ErrorCode::IgnoreRule
        } else if cycle {
            ErrorCode::SymlinkLoop
        } else if error.io_error().is_some_and(|err| err.kind() == io::ErrorKind::PermissionDenied)
        {
            ErrorCode::PermissionDenied
        } else {
            ErrorCode::Io
        };
        Self { code, path: path.map(Path::to_owned), message: error.to_string() }
    }

    fn from_io(error: io::Error, path: &Path) -> Self {
        let code = if error.kind() == io::ErrorKind::PermissionDenied {
            ErrorCode::PermissionDenied
        } else {
            ErrorCode::Io
        };
        Self::new(code, error).at(path)
    }
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(output, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for Diagnostic {}

enum Pattern {
    AnyScalar,
    All,
    Fixed(memchr::memmem::Finder<'static>),
    FoldedAscii(Box<[u8]>),
    FoldedWithVariants(Box<[u8]>),
    Exact(String),
    Suffix(regex_suffix::Suffix),
    Regex(meta::Regex),
    Glob(GlobSet),
}

impl Pattern {
    fn compile(
        source: &str,
        kind: PatternKind,
        case: Case,
        matcher_bytes: usize,
        threads: usize,
    ) -> Result<Self, Diagnostic> {
        if kind == PatternKind::Regex {
            match source {
                "." => return Ok(Self::AnyScalar),
                ".*" => return Ok(Self::All),
                _ => {}
            }
        }
        let sensitive = match case {
            Case::Sensitive => true,
            Case::Insensitive => false,
            Case::Smart => has_uppercase(source, kind),
        };
        let short_literal = !source.is_empty()
            && source.len() <= 32
            && (kind == PatternKind::Fixed
                || kind == PatternKind::Regex
                    && !source.chars().any(regex_syntax::is_meta_character));
        if short_literal {
            let bytes = source.as_bytes();
            if sensitive {
                return Ok(Self::Fixed(memchr::memmem::Finder::new(bytes).into_owned()));
            }
            if bytes.is_ascii() {
                if bytes.iter().any(|b| matches!(b | 0x20, b'k' | b's')) {
                    return Ok(Self::FoldedWithVariants(bytes.into()));
                }
                return Ok(Self::FoldedAscii(bytes.into()));
            }
        }
        if kind == PatternKind::Regex && sensitive {
            if let Some(literal) = source.strip_prefix('^').and_then(|body| body.strip_suffix('$'))
            {
                if !literal.chars().any(regex_syntax::is_meta_character) {
                    return Ok(Self::Exact(literal.to_owned()));
                }
            }
        }
        if kind == PatternKind::Regex {
            if let Some(suffix) = regex_suffix::Suffix::compile(source, sensitive) {
                return Ok(Self::Suffix(suffix));
            }
        }
        match kind {
            PatternKind::Glob => {
                let glob = GlobBuilder::new(source)
                    .case_insensitive(!sensitive)
                    .literal_separator(true)
                    .build()
                    .map_err(Diagnostic::invalid)?;
                let mut builder = GlobSetBuilder::new();
                builder.pool_capacity(threads).add(glob);
                builder.into_set().map(Self::Glob).map_err(Diagnostic::invalid)
            }
            PatternKind::Fixed if sensitive => {
                Ok(Self::Fixed(memchr::memmem::Finder::new(source.as_bytes()).into_owned()))
            }
            _ => {
                let escaped;
                let expression = if kind == PatternKind::Fixed {
                    escaped = regex::escape(source);
                    &escaped
                } else {
                    source
                };
                let config = meta::Regex::config()
                    .match_kind(MatchKind::LeftmostFirst)
                    .utf8_empty(false)
                    .pool_capacity(threads)
                    .nfa_size_limit(Some(matcher_bytes))
                    .hybrid_cache_capacity(matcher_bytes.min(256 << 10));
                let syntax = syntax::Config::new()
                    .utf8(false)
                    .case_insensitive(!sensitive)
                    .dot_matches_new_line(true);
                meta::Regex::builder()
                    .configure(config)
                    .syntax(syntax)
                    .build(expression)
                    .map(Self::Regex)
                    .map_err(regex_diagnostic)
            }
        }
    }

    fn matches(&self, path: &OsStr) -> bool {
        match self {
            Self::AnyScalar => {
                let mut bytes = path.as_encoded_bytes();
                while !bytes.is_empty() {
                    let (scalar, width) = bstr::decode_utf8(bytes);
                    if scalar.is_some() {
                        return true;
                    }
                    bytes = &bytes[width..];
                }
                false
            }
            Self::All => true,
            Self::Fixed(needle) => needle.find(path.as_encoded_bytes()).is_some(),
            Self::FoldedWithVariants(needle) if !path.as_encoded_bytes().is_ascii() => {
                folded_variants(path.as_encoded_bytes(), needle)
            }
            Self::FoldedAscii(needle) | Self::FoldedWithVariants(needle) => {
                let haystack = path.as_encoded_bytes();
                let Some(last) = haystack.len().checked_sub(needle.len()) else { return false };
                let head = needle[0];
                memchr::memchr2_iter(
                    head.to_ascii_lowercase(),
                    head.to_ascii_uppercase(),
                    &haystack[..=last],
                )
                .any(|index| haystack[index..index + needle.len()].eq_ignore_ascii_case(needle))
            }
            Self::Exact(literal) => path.as_encoded_bytes() == literal.as_bytes(),
            Self::Suffix(suffix) => suffix.matches(path.as_encoded_bytes()),
            Self::Regex(regex) => regex.is_match(path.as_encoded_bytes()),
            Self::Glob(glob) => glob.is_match(Path::new(path)),
        }
    }
}

// The Kelvin sign and long s are the only non-ASCII simple folds of
// ASCII letters. Scan raw starts so invalid filename bytes outside the
// match do not make the rest of the path unsearchable.
fn folded_variants(path: &[u8], needle: &[u8]) -> bool {
    (0..path.len()).any(|start| {
        let mut rest = &path[start..];
        for b in needle {
            if rest.first().is_some_and(|c| c.eq_ignore_ascii_case(b)) {
                rest = &rest[1..];
            } else if b.eq_ignore_ascii_case(&b'k') && rest.starts_with("K".as_bytes()) {
                rest = &rest[3..];
            } else if b.eq_ignore_ascii_case(&b's') && rest.starts_with("ſ".as_bytes()) {
                rest = &rest[2..];
            } else {
                return false;
            }
        }
        true
    })
}

fn regex_diagnostic(error: meta::BuildError) -> Diagnostic {
    let error = if let Some(limit) = error.size_limit() {
        regex::Error::CompiledTooBig(limit)
    } else {
        regex::Error::Syntax(
            error.syntax_error().map_or_else(|| error.to_string(), ToString::to_string),
        )
    };
    Diagnostic::invalid(error)
}

fn has_uppercase(source: &str, kind: PatternKind) -> bool {
    use regex_syntax::ast::{Ast, ClassSet, ClassSetItem};
    fn upper_item(item: &ClassSetItem) -> bool {
        match item {
            ClassSetItem::Literal(item) => item.c.is_uppercase(),
            ClassSetItem::Range(range) => {
                range.start.c.is_uppercase() || range.end.c.is_uppercase()
            }
            ClassSetItem::Bracketed(class) => upper_class(&class.kind),
            ClassSetItem::Union(union) => union.items.iter().any(upper_item),
            _ => false,
        }
    }
    fn upper_class(class: &ClassSet) -> bool {
        match class {
            ClassSet::Item(item) => upper_item(item),
            ClassSet::BinaryOp(op) => upper_class(&op.lhs) || upper_class(&op.rhs),
        }
    }
    fn upper(ast: &Ast) -> bool {
        match ast {
            Ast::Literal(literal) => literal.c.is_uppercase(),
            Ast::ClassBracketed(class) => upper_class(&class.kind),
            Ast::Repetition(repetition) => upper(&repetition.ast),
            Ast::Group(group) => upper(&group.ast),
            Ast::Alternation(parts) => parts.asts.iter().any(upper),
            Ast::Concat(parts) => parts.asts.iter().any(upper),
            _ => false,
        }
    }
    if kind == PatternKind::Regex {
        // Literal uppercase characters and numeric escapes are the only
        // sources of uppercase literals in the parsed expression.
        if source.bytes().all(|byte| byte.is_ascii() && !byte.is_ascii_uppercase())
            && !source.as_bytes().windows(2).any(|pair| matches!(pair, b"\\x" | b"\\u"))
        {
            return false;
        }
        // With only optional outer anchors there is no syntax that can
        // hide an uppercase character in a flag, group name or escape.
        // Keep the AST path for every other expression and its diagnostics.
        let body = source.strip_prefix('^').unwrap_or(source);
        let body = body.strip_suffix('$').unwrap_or(body);
        if !body.chars().any(regex_syntax::is_meta_character) {
            return body.chars().any(char::is_uppercase);
        }
        regex_syntax::ast::parse::Parser::new().parse(source).is_ok_and(|ast| upper(&ast))
    } else {
        source.chars().any(char::is_uppercase)
    }
}

fn ascii_extension(name: &[u8], extension: &str) -> bool {
    let Some(dot) = name.len().checked_sub(extension.len() + 1) else { return false };
    if name[dot] == b'.' && name[dot + 1..].eq_ignore_ascii_case(extension.as_bytes()) {
        return valid_extension_stem(&name[..dot]);
    }
    // Kelvin sign and long s are the Unicode simple folds with an ASCII
    // counterpart. Only these pairs can make the suffix longer in bytes.
    if !extension.bytes().any(|byte| matches!(byte.to_ascii_lowercase(), b'k' | b's'))
        || name[dot.saturating_sub(extension.len() * 2)..].is_ascii()
    {
        return false;
    }
    let mut chars = name.char_indices().rev();
    for byte in extension.bytes().rev() {
        let folded = match chars.next() {
            Some((_, _, 'K')) => b'k',
            Some((_, _, 'ſ')) => b's',
            Some((_, _, ch)) if ch.is_ascii() => (ch as u8).to_ascii_lowercase(),
            _ => return false,
        };
        if folded != byte.to_ascii_lowercase() {
            return false;
        }
    }
    matches!(chars.next(), Some((index, _, '.')) if valid_extension_stem(&name[..index]))
}

fn valid_extension_stem(stem: &[u8]) -> bool {
    // The extension expression starts with a Unicode dot, which accepts
    // a single valid scalar other than LF immediately before the suffix.
    match stem.last() {
        Some(&byte) if byte.is_ascii() => byte != b'\n',
        Some(_) => matches!(bstr::decode_last_utf8(stem), (Some(_), _)),
        None => false,
    }
}

struct Filter {
    patterns: Vec<Pattern>,
    extensions: Option<meta::Regex>,
    options: Options,
    cwd: Option<PathBuf>,
    kinds: u16,
    size_only: bool,
}

impl Filter {
    fn compile(mut options: Options) -> Result<Self, Diagnostic> {
        if options.executable && !options.kinds.contains(&Kind::File) {
            options.kinds.push(Kind::File);
        }
        if options.empty
            && !options.kinds.contains(&Kind::File)
            && !options.kinds.contains(&Kind::Directory)
        {
            options.kinds.extend([Kind::File, Kind::Directory]);
        }
        let matcher_bytes = (16 << 20) / options.patterns.len().max(1);
        let patterns = options
            .patterns
            .iter()
            .filter(|pattern| !pattern.is_empty() || options.pattern_kind == PatternKind::Glob)
            .map(|pattern| {
                Pattern::compile(
                    pattern,
                    options.pattern_kind,
                    options.case,
                    matcher_bytes,
                    options.threads,
                )
            })
            .collect::<Result<_, _>>()?;
        for extension in &mut options.extensions {
            let prefix = extension.len() - extension.trim_start_matches('.').len();
            extension.drain(..prefix);
        }
        // Small ASCII extension lists need neither a regex compiler nor a
        // Unicode DFA. Larger and non-ASCII lists use the bounded regex set.
        let extensions = if options.extensions.len() <= 8
            && options.extensions.iter().all(|ext| ext.is_ascii() && ext.len() <= 32)
        {
            None
        } else {
            let patterns =
                options.extensions.iter().map(|ext| format!(r".\.{}\z", regex::escape(ext)));
            Some(
                meta::Regex::builder()
                    .configure(
                        meta::Regex::config()
                            .match_kind(MatchKind::All)
                            .utf8_empty(false)
                            .which_captures(WhichCaptures::None)
                            .pool_capacity(options.threads)
                            .nfa_size_limit(Some(4 << 20))
                            .hybrid_cache_capacity(256 << 10),
                    )
                    .syntax(syntax::Config::new().utf8(false).case_insensitive(true))
                    .build_many(&patterns.collect::<Vec<_>>())
                    .map_err(regex_diagnostic)?,
            )
        };
        let cwd = options
            .full_path
            .then(std::env::current_dir)
            .transpose()
            .map_err(Diagnostic::invalid)?;
        let size_only = !options.sizes.is_empty()
            && !options.metadata
            && !options.empty
            && options.modified_after.is_none()
            && options.modified_before.is_none();
        let kinds = if options.kinds.is_empty() {
            u16::MAX
        } else {
            options.kinds.iter().fold(0, |mask, kind| mask | kind.mask())
        };
        Ok(Self { patterns, extensions, options, cwd, kinds, size_only })
    }

    fn entry_kind(entry: &DirEntry) -> Option<Kind> {
        #[cfg(target_os = "linux")]
        let kind =
            entry.linux_file_type().map(Kind::of_linux).or_else(|| entry.file_type().map(Kind::of));
        #[cfg(not(target_os = "linux"))]
        let kind = entry.file_type().map(Kind::of);
        kind
    }

    fn select(&self, entry: DirEntry) -> Result<Option<Entry>, Diagnostic> {
        let kind = Self::entry_kind(&entry);
        let Some(kind) = kind else { return Ok(None) };
        let depth = entry.depth();
        let symlink = entry.path_is_symlink();
        self.select_candidate(entry, depth, kind, symlink)
    }

    fn accepts_kind(&self, kind: Kind) -> bool {
        self.kinds & kind.mask() != 0
    }

    fn accepts_extension(&self, basename: &OsStr) -> bool {
        let bytes = basename.as_encoded_bytes();
        if let Some(patterns) = &self.extensions {
            return patterns.is_match(bytes);
        }
        self.options.extensions.is_empty()
            || self.options.extensions.iter().any(|extension| ascii_extension(bytes, extension))
    }

    fn accepts_pattern(&self, path: &OsStr) -> bool {
        self.patterns.iter().all(|pattern| pattern.matches(path))
    }

    fn select_candidate(
        &self,
        entry: impl Candidate,
        depth: usize,
        kind: Kind,
        symlink: bool,
    ) -> Result<Option<Entry>, Diagnostic> {
        let Some(metadata) = self.matches_candidate(&entry, depth, kind)? else {
            return Ok(None);
        };
        Ok(Some(Entry { depth, path: entry.into_path(), kind, symlink, metadata }))
    }

    fn matches_candidate(
        &self,
        entry: &impl Candidate,
        depth: usize,
        kind: Kind,
    ) -> Result<Option<Option<Metadata>>, Diagnostic> {
        self.matches_candidate_with_size(entry, depth, kind, false, || {
            entry.metadata().map(|metadata| metadata.len())
        })
    }

    fn matches_candidate_with_size(
        &self,
        entry: &impl Candidate,
        depth: usize,
        kind: Kind,
        linux_leaf: bool,
        size: impl FnOnce() -> Result<u64, Diagnostic>,
    ) -> Result<Option<Option<Metadata>>, Diagnostic> {
        let options = &self.options;
        if depth < options.min_depth || depth == 0 {
            return Ok(None);
        }
        if !linux_leaf && !self.accepts_kind(kind) {
            return Ok(None);
        }
        let path = entry.path();
        let basename = || path.file_name().unwrap_or(path.as_os_str());
        if !linux_leaf && !options.extensions.is_empty() && !self.accepts_extension(basename()) {
            return Ok(None);
        }
        if !self.patterns.is_empty() && (!linux_leaf || self.cwd.is_some()) {
            let joined;
            let target = match &self.cwd {
                Some(cwd) if path.is_relative() => {
                    joined = cwd.join(path.strip_prefix(".").unwrap_or(path));
                    joined.as_os_str()
                }
                Some(_) => path.as_os_str(),
                None => basename(),
            };
            if !self.accepts_pattern(target) {
                return Ok(None);
            }
        }
        if !options.sizes.is_empty() && kind != Kind::File
            || options.executable && !entry.is_executable(kind)
        {
            return Ok(None);
        }
        if self.size_only {
            let size = size()?;
            return Ok(options.sizes.iter().all(|filter| filter.matches(size)).then_some(None));
        }
        let needs_metadata = options.metadata
            || options.empty && kind == Kind::File
            || !options.sizes.is_empty()
            || options.modified_after.is_some()
            || options.modified_before.is_some();
        let metadata = needs_metadata.then(|| entry.metadata()).transpose()?;
        if options.empty {
            let empty = match kind {
                Kind::File => metadata.as_ref().is_some_and(|metadata| metadata.len() == 0),
                Kind::Directory => entry.is_empty_dir()?,
                _ => false,
            };
            if !empty {
                return Ok(None);
            }
        }
        if let Some(meta) = &metadata {
            if !options.sizes.iter().all(|size| size.matches(meta.len())) {
                return Ok(None);
            }
            if options.modified_after.is_some() || options.modified_before.is_some() {
                let modified =
                    meta.modified().map_err(|err| Diagnostic::from_io(err, path))?.into_std();
                if options.modified_after.is_some_and(|after| modified <= after)
                    || options.modified_before.is_some_and(|before| modified >= before)
                {
                    return Ok(None);
                }
            }
        }
        Ok(Some(if options.metadata { metadata } else { None }))
    }
}

// Keep every descendant filesystem operation behind the selected traversal.
trait Candidate {
    fn path(&self) -> &Path;
    fn into_path(self) -> PathBuf;
    fn metadata(&self) -> Result<Metadata, Diagnostic>;
    fn is_empty_dir(&self) -> Result<bool, Diagnostic>;
    fn is_executable(&self, kind: Kind) -> bool;
}

impl Candidate for DirEntry {
    fn path(&self) -> &Path {
        DirEntry::path(self)
    }

    fn into_path(self) -> PathBuf {
        DirEntry::into_path(self)
    }

    fn metadata(&self) -> Result<Metadata, Diagnostic> {
        DirEntry::metadata(self)
            .map(Metadata::from_just_metadata)
            .map_err(|err| Diagnostic::from_walk(&err, false).at(self.path()))
    }

    fn is_empty_dir(&self) -> Result<bool, Diagnostic> {
        fs::read_dir(self.path())
            .and_then(|mut children| children.next().transpose())
            .map(|first| first.is_none())
            .map_err(|err| Diagnostic::from_io(err, self.path()))
    }

    fn is_executable(&self, kind: Kind) -> bool {
        is_executable(kind, self.path())
    }
}

#[cfg(unix)]
fn is_executable(_: Kind, path: &Path) -> bool {
    use rustix::fs::{accessat, Access, AtFlags, CWD};
    accessat(CWD, path, Access::EXEC_OK, AtFlags::EACCESS).is_ok()
}

#[cfg(not(unix))]
fn is_executable(kind: Kind, path: &Path) -> bool {
    kind == Kind::Directory
        || path.extension().and_then(OsStr::to_str).is_some_and(|ext| {
            ["exe", "com", "bat", "cmd"].iter().any(|candidate| ext.eq_ignore_ascii_case(candidate))
        })
}

struct Budget {
    closed: AtomicBool,
    cancellation: Option<Arc<AtomicBool>>,
    start: Instant,
    timeout: Option<Duration>,
    max_visits: Option<u64>,
    visits: AtomicU64,
}

impl Budget {
    fn failure(&self) -> Option<Diagnostic> {
        if self.cancellation.as_ref().is_some_and(|flag| flag.load(Relaxed)) {
            return Some(Diagnostic::new(ErrorCode::Cancelled, "discovery cancelled"));
        }
        if self.timeout.is_some_and(|limit| self.start.elapsed() >= limit) {
            return Some(Diagnostic::new(ErrorCode::Deadline, "discovery deadline exceeded"));
        }
        if self.max_visits.is_some_and(|max| self.visits.load(Relaxed) > max) {
            return Some(Diagnostic::new(ErrorCode::VisitLimit, "discovery walk budget exhausted"));
        }
        None
    }

    fn step_parallel(&self) -> bool {
        if self.max_visits.is_some() {
            self.visits.fetch_add(1, Relaxed);
        }
        self.closed.load(Relaxed) || self.failure().is_some()
    }

    fn step_serial(&self) -> bool {
        // The lazy walker is the only writer. Keep the shared representation
        // for diagnostics without a locked read-modify-write on every visit.
        if self.max_visits.is_some() {
            self.visits.store(self.visits.load(Relaxed).wrapping_add(1), Relaxed);
        }
        self.closed.load(Relaxed) || self.failure().is_some()
    }
}

type Event = Result<Entry, Diagnostic>;

struct Parallel {
    receiver: Option<Receiver<Vec<Event>>>,
    buffered: std::vec::IntoIter<Event>,
    coordinator: Option<JoinHandle<()>>,
}

impl Parallel {
    fn next_event(&mut self) -> Option<Event> {
        if let Some(event) = self.buffered.next() {
            return Some(event);
        }
        match self.receiver.as_ref()?.recv() {
            Ok(events) => {
                self.buffered = events.into_iter();
                self.buffered.next()
            }
            Err(_) => {
                let coordinator = self.coordinator.take()?;
                coordinator.join().err().map(|_| {
                    Err(Diagnostic::new(ErrorCode::Io, "parallel discovery worker failed"))
                })
            }
        }
    }
}

impl Drop for Parallel {
    fn drop(&mut self) {
        // Disconnect before joining so blocked producers are always released.
        self.receiver.take();
        if let Some(coordinator) = self.coordinator.take() {
            let _ = coordinator.join();
        }
    }
}

enum Source {
    Serial { walk: Box<ignore::Walk>, filter: Box<Filter>, pending: Option<DirEntry> },
    Parallel(Parallel),
    Confined(Box<confined::Walker>),
    Sorted(std::vec::IntoIter<Event>),
}

impl Source {
    fn next_event(&mut self) -> Option<Event> {
        match self {
            Self::Serial { walk, filter, pending } => serial_event(walk, filter, pending),
            Self::Parallel(parallel) => parallel.next_event(),
            Self::Confined(walk) => walk.next(),
            Self::Sorted(events) => events.next(),
        }
    }
}

/// A lazy, fallible iterator. Dropping it cancels producers and releases their resources.
pub struct Discovery {
    source: Option<Source>,
    budget: Arc<Budget>,
    remaining: Option<u64>,
    sort_bytes: Option<usize>,
}

impl Discovery {
    pub fn open(options: Options) -> Result<Self, Diagnostic> {
        Self::open_with_batch(options, 1)
    }

    // Buffered CLI output can trade some match latency for fewer wakeups.
    fn open_with_batch(mut options: Options, batch: usize) -> Result<Self, Diagnostic> {
        let budget = Arc::new(Budget {
            closed: AtomicBool::new(false),
            cancellation: options.cancellation.take(),
            start: Instant::now(),
            timeout: options.timeout,
            max_visits: options.max_visits,
            visits: AtomicU64::new(0),
        });
        validate(&options)?;
        let remaining = options.max_results;
        let sort_bytes = options.sorted.then_some(options.max_sort_bytes);
        let source = if options.confined_to.is_some() {
            let walk = confined::Walker::new(options, budget.clone())?;
            Some(Source::Confined(Box::new(walk)))
        } else {
            let (builder, options) = prepare_ambient(options, Some(&budget))?;
            let threads = options.threads;
            let filter = Filter::compile(options)?;
            if remaining == Some(0) || budget.failure().is_some() {
                None
            } else if threads == 1 || sort_bytes.is_some() {
                Some(Source::Serial {
                    walk: Box::new(builder.build()),
                    filter: Box::new(filter),
                    pending: None,
                })
            } else {
                Some(Source::Parallel(start_parallel(builder, filter, threads, batch)?))
            }
        };
        Ok(Self { source, budget, remaining, sort_bytes })
    }

    fn prepare_sorted(&mut self, limit: usize) -> Result<(), Diagnostic> {
        let Some(source) = self.source.as_mut() else { return Ok(()) };
        let mut used = 0usize;
        let mut events = Vec::new();
        while let Some(event) = source.next_event() {
            let payload = match &event {
                Ok(entry) => entry.path.as_os_str().as_encoded_bytes().len(),
                Err(error) => {
                    error.message.capacity()
                        + error
                            .path
                            .as_ref()
                            .map_or(0, |path| path.as_os_str().as_encoded_bytes().len())
                }
            };
            // Charge spare vector capacity as well as each owned payload.
            used = used.saturating_add(2 * std::mem::size_of::<Event>() + payload);
            if used > limit {
                return Err(Diagnostic::new(
                    ErrorCode::SortLimit,
                    "discovery sort byte budget exhausted",
                ));
            }
            events.push(event);
        }
        if let Some(error) = self.budget.failure() {
            return Err(error);
        }
        events.sort_unstable_by(|left, right| event_path(left).cmp(&event_path(right)));
        self.source = Some(Source::Sorted(events.into_iter()));
        Ok(())
    }

    fn close(&mut self) {
        self.budget.closed.store(true, Relaxed);
        self.source.take();
    }
}

fn event_path(event: &Event) -> Option<&OsStr> {
    match event {
        Ok(entry) => Some(entry.path.as_os_str()),
        Err(error) => error.path.as_deref().map(Path::as_os_str),
    }
}

impl Iterator for Discovery {
    type Item = Event;

    fn next(&mut self) -> Option<Event> {
        if self.remaining == Some(0) || self.budget.closed.load(Relaxed) {
            return None;
        }
        if let Some(failure) =
            self.budget.failure().filter(|failure| failure.code != ErrorCode::VisitLimit)
        {
            self.close();
            return Some(Err(failure));
        }
        if let Some(limit) = self.sort_bytes.take() {
            if let Err(error) = self.prepare_sorted(limit) {
                self.close();
                return Some(Err(error));
            }
        }
        let event = self.source.as_mut().and_then(Source::next_event);
        // A walk limit stops producers. Deliver previously accepted events
        // before its final diagnostic. Cancellation and deadlines stop output.
        if let Some(failure) = self
            .budget
            .failure()
            .filter(|failure| failure.code != ErrorCode::VisitLimit || event.is_none())
        {
            self.close();
            return Some(Err(failure));
        }
        if let Some(Ok(_)) = &event {
            if let Some(remaining) = &mut self.remaining {
                *remaining -= 1;
                if *remaining == 0 {
                    self.close();
                }
            }
        } else if event.is_none() {
            self.close();
        }
        event
    }
}

impl Drop for Discovery {
    fn drop(&mut self) {
        self.close();
    }
}

fn serial_event(
    walk: &mut ignore::Walk,
    filter: &Filter,
    pending: &mut Option<DirEntry>,
) -> Option<Event> {
    loop {
        let entry = if let Some(entry) = pending.take() {
            entry
        } else {
            match walk.next()? {
                Err(error) => return Some(Err(Diagnostic::from_walk(&error, false))),
                Ok(entry) => {
                    if let Some(error) = entry.error() {
                        let error = Diagnostic::from_walk(error, true);
                        *pending = Some(entry);
                        return Some(Err(error));
                    }
                    entry
                }
            }
        };
        match filter.select(entry) {
            Ok(None) => {}
            Ok(Some(entry)) => return Some(Ok(entry)),
            Err(error) => return Some(Err(error)),
        }
    }
}

struct OutputBatch<'a> {
    sender: &'a SyncSender<Vec<Event>>,
    events: Vec<Event>,
    capacity: usize,
}

impl OutputBatch<'_> {
    fn push(&mut self, event: Event) -> bool {
        if self.events.capacity() == 0 {
            self.events.reserve_exact(self.capacity);
        }
        self.events.push(event);
        self.events.len() < self.capacity || self.flush()
    }

    fn flush(&mut self) -> bool {
        self.events.is_empty() || self.sender.send(std::mem::take(&mut self.events)).is_ok()
    }
}

impl Drop for OutputBatch<'_> {
    fn drop(&mut self) {
        self.flush();
    }
}

fn start_parallel(
    mut builder: WalkBuilder,
    filter: Filter,
    threads: usize,
    batch: usize,
) -> Result<Parallel, Diagnostic> {
    let (sender, receiver) = mpsc::sync_channel(RESULT_QUEUE / batch);
    let coordinator = std::thread::Builder::new()
        .name("kujo-find".into())
        .spawn(move || {
            builder.threads(threads).parallel_streaming(true);
            visit_parallel(builder.build_parallel(), &filter, || {
                let mut output =
                    OutputBatch { sender: &sender, events: Vec::new(), capacity: batch };
                move |event| output.push(event)
            });
        })
        .map_err(|error| Diagnostic::new(ErrorCode::Io, error))?;
    Ok(Parallel {
        receiver: Some(receiver),
        buffered: Vec::new().into_iter(),
        coordinator: Some(coordinator),
    })
}

// Deliver owned entries and diagnostics to the lazy API.
fn visit_parallel<'a, V>(walk: WalkParallel, filter: &'a Filter, mut sink: impl FnMut() -> V)
where
    V: FnMut(Event) -> bool + Send + 'a,
{
    walk.run(|| {
        let mut output = sink();
        Box::new(move |result| {
            let entry = match result {
                Ok(entry) => entry,
                Err(error) => {
                    return if output(Err(Diagnostic::from_walk(&error, false))) {
                        WalkState::Continue
                    } else {
                        WalkState::Quit
                    };
                }
            };
            if let Some(error) = entry.error() {
                if !output(Err(Diagnostic::from_walk(error, true))) {
                    return WalkState::Quit;
                }
            }
            if let Some(event) = filter.select(entry).transpose() {
                if !output(event) {
                    return WalkState::Quit;
                }
            }
            WalkState::Continue
        })
    });
}

enum CliPath<'a> {
    Path(&'a Path, Kind),
    #[cfg(target_os = "linux")]
    Parts(&'a [u8], &'a [u8]),
}

struct CliVisitorBuilder<'a, F> {
    filter: &'a Filter,
    make_writer: F,
}

impl<'a, F, V> ParallelVisitorBuilder<'a> for CliVisitorBuilder<'a, F>
where
    F: FnMut() -> V,
    V: FnMut(CliPath<'_>) -> bool + Send + 'a,
{
    fn build(&mut self) -> Box<dyn ParallelVisitor + 'a> {
        Box::new(CliVisitor { filter: self.filter, write: (self.make_writer)() })
    }
}

struct CliVisitor<'a, V> {
    filter: &'a Filter,
    write: V,
}

impl<V: FnMut(CliPath<'_>) -> bool + Send> CliVisitor<'_, V> {
    fn write(&mut self, entry: &DirEntry) -> WalkState {
        if let Some(kind) = Filter::entry_kind(entry) {
            if matches!(self.filter.matches_candidate(entry, entry.depth(), kind), Ok(Some(_)))
                && !(self.write)(CliPath::Path(entry.path(), kind))
            {
                return WalkState::Quit;
            }
        }
        WalkState::Continue
    }
}

impl<V: FnMut(CliPath<'_>) -> bool + Send> ParallelVisitor for CliVisitor<'_, V> {
    fn visit(&mut self, entry: Result<DirEntry, ignore::Error>) -> WalkState {
        entry.as_ref().map_or(WalkState::Continue, |entry| self.write(entry))
    }

    fn visit_reusable_leaf(&mut self, entry: DirEntry) -> (WalkState, Option<PathBuf>) {
        (self.write(&entry), Some(entry.into_path()))
    }

    #[cfg(target_os = "linux")]
    fn visit_borrowed_linux_directory(&mut self, entry: &DirEntry) -> Option<WalkState> {
        Some(self.write(entry))
    }

    #[cfg(target_os = "linux")]
    fn visit_linux_leaf_parts(
        &mut self,
        prefix: &[u8],
        basename: &std::ffi::CStr,
        kind: rustix::fs::FileType,
        depth: usize,
        parent: rustix::fd::BorrowedFd<'_>,
    ) -> Option<WalkState> {
        use rustix::fs::{statat, AtFlags, FileType};

        let options = &self.filter.options;
        // The walker applies the known-leaf type mask before offering parts.
        if depth < options.min_depth {
            return Some(WalkState::Continue);
        }
        if self.filter.size_only {
            if kind != FileType::RegularFile {
                return Some(WalkState::Continue);
            }
            let Ok(stat) = statat(parent, basename, AtFlags::SYMLINK_NOFOLLOW) else {
                return Some(WalkState::Continue);
            };
            if !options.sizes.iter().all(|size| size.matches(stat.st_size as u64)) {
                return Some(WalkState::Continue);
            }
        }
        Some(if (self.write)(CliPath::Parts(prefix, basename.to_bytes())) {
            WalkState::Continue
        } else {
            WalkState::Quit
        })
    }

    #[cfg(target_os = "linux")]
    fn visit_linux_leaf(
        &mut self,
        entry: DirEntry,
        parent: rustix::fd::BorrowedFd<'_>,
        name: &std::ffi::CStr,
    ) -> (WalkState, Option<PathBuf>) {
        let Some(kind) = Filter::entry_kind(&entry) else {
            return (WalkState::Continue, Some(entry.into_path()));
        };
        // This hook runs after the walk's type and basename filters.
        // Full-path patterns and metadata still run here.
        let result =
            self.filter.matches_candidate_with_size(&entry, entry.depth(), kind, true, || {
                use rustix::fs::{statat, AtFlags};
                statat(parent, name, AtFlags::SYMLINK_NOFOLLOW)
                    .map(|metadata| metadata.st_size as u64)
                    .map_err(|error| Diagnostic::from_io(error.into(), entry.path()))
            });
        let state =
            if matches!(result, Ok(Some(_))) && !(self.write)(CliPath::Path(entry.path(), kind)) {
                WalkState::Quit
            } else {
                WalkState::Continue
            };
        (state, Some(entry.into_path()))
    }
}

fn visit_cli<V>(
    options: Options,
    _plain_paths: bool,
    make_writer: impl FnMut() -> V,
) -> Result<(), Diagnostic>
where
    V: FnMut(CliPath<'_>) -> bool + Send,
{
    validate(&options)?;
    let threads = options.threads;
    let (mut builder, options) = prepare_ambient(options, None)?;
    if options.roots.len() == 1 {
        builder.skip_inactive_git_rules();
    }
    #[cfg(target_os = "linux")]
    let max_depth = options.max_depth;
    let filter = Arc::new(Filter::compile(options)?);
    let walk = builder.threads(threads).parallel_streaming(true).build_parallel();
    #[cfg(target_os = "linux")]
    let walk = {
        let mut walk = walk;
        walk.linux_serial_frontier(max_depth);
        // Only the CLI can omit these callbacks: structured visitors also
        // use them for budgets, cancellation and directory diagnostics.
        if !filter.options.follow && !filter.accepts_kind(Kind::Directory) {
            walk.linux_skip_directory_output();
        }
        if _plain_paths
            && filter.cwd.is_none()
            && !filter.options.empty
            && !filter.options.executable
            && !filter.options.metadata
            && filter.options.modified_before.is_none()
            && filter.options.modified_after.is_none()
        {
            walk.linux_leaf_parts();
            walk.linux_batch_workers();
        }
        if !filter.options.kinds.is_empty() {
            use rustix::fs::FileType;
            let types = [
                FileType::RegularFile,
                FileType::Symlink,
                FileType::Socket,
                FileType::Fifo,
                FileType::BlockDevice,
                FileType::CharacterDevice,
            ];
            walk.filter_linux_leaf_types(
                types.into_iter().filter(|&kind| filter.accepts_kind(Kind::of_linux(kind))),
            );
        }
        // Select a single basename predicate once per walk. General
        // combinations and full-path patterns retain the normal matcher.
        let extensions = filter.options.extensions.as_slice();
        let patterns = if filter.cwd.is_none() { &filter.patterns[..] } else { &[] };
        match (extensions, patterns) {
            ([], []) => {}
            ([ext], []) if filter.extensions.is_none() => {
                let end = ext.as_bytes().last().copied().unwrap_or(b'.');
                let filter = Arc::clone(&filter);
                walk.filter_linux_leaves(move |name, _| {
                    let bytes = name.as_encoded_bytes();
                    // Non-ASCII endings may fold to an ASCII letter.
                    bytes
                        .last()
                        .is_some_and(|last| !last.is_ascii() || last.eq_ignore_ascii_case(&end))
                        && ascii_extension(bytes, &filter.options.extensions[0])
                });
            }
            ([], [_]) => {
                let filter = Arc::clone(&filter);
                walk.filter_linux_leaves(move |name, _| filter.patterns[0].matches(name));
            }
            _ => {
                let filter = Arc::clone(&filter);
                walk.filter_linux_leaves(move |name, _| {
                    filter.accepts_extension(name)
                        && (filter.cwd.is_some() || filter.accepts_pattern(name))
                });
            }
        }
        walk
    };
    walk.visit(&mut CliVisitorBuilder { filter: &filter, make_writer });
    Ok(())
}

fn validate(options: &Options) -> Result<(), Diagnostic> {
    if options.roots.is_empty()
        || options.roots.len() > MAX_ROOTS
        || options.patterns.len() + options.extensions.len() + options.exclusions.len() > MAX_ROOTS
        || options
            .patterns
            .iter()
            .chain(&options.extensions)
            .chain(&options.exclusions)
            .try_fold(0usize, |sum, part| sum.checked_add(part.len()))
            .is_none_or(|bytes| bytes > MAX_PATTERN_BYTES)
        || !(1..=32).contains(&options.threads)
        || options.max_depth.is_some_and(|depth| options.min_depth > depth.max(1))
        || options.pattern_kind == PatternKind::Glob
            && options.patterns.iter().any(|pattern| pattern.len() > 16 << 10)
    {
        return Err(Diagnostic::invalid(
            "invalid root count, filter size, thread count or depth range",
        ));
    }
    Ok(())
}

fn prepare_ambient(
    mut options: Options,
    budget: Option<&Arc<Budget>>,
) -> Result<(WalkBuilder, Options), Diagnostic> {
    if options.threads > 1 && !options.sorted {
        if options.max_depth.is_some_and(|depth| depth > PARALLEL_MAX_DEPTH) {
            return Err(Diagnostic::invalid("depth beyond 256 requires threads=1"));
        }
        options.max_depth = Some(options.max_depth.unwrap_or(PARALLEL_MAX_DEPTH));
    }
    let walk = WalkOptions {
        hidden: options.hidden,
        follow: options.follow,
        ignore: options.ignore,
        ignore_vcs: options.vcs_ignore,
        require_git: options.require_git,
        one_file_system: options.one_file_system,
        max_depth: options.max_depth,
        globs: options.exclusions.iter().map(|glob| (format!("!{glob}"), false)).collect(),
        ..WalkOptions::default()
    };
    // Find filters entry kinds and extensions without grep's named type catalog.
    let mut builder = prepare_walk_for(
        &options.roots,
        &walk,
        ".fdignore",
        options.roots.first().map(PathBuf::as_path),
    )
    .map_err(Diagnostic::invalid)?;
    builder.keep_broken_links(true);
    if let Some(budget) = budget.cloned() {
        if options.threads == 1 || options.sorted {
            builder.stop_when(move || budget.step_serial());
        } else {
            builder.stop_when(move || budget.step_parallel());
        }
    }
    Ok((builder, options))
}

#[cfg(test)]
mod tests {
    use super::*;
    use regex::bytes::RegexBuilder;

    #[cfg(unix)]
    #[test]
    fn literal_shortcuts_match_unicode_regex_on_native_paths() {
        use std::os::unix::ffi::OsStrExt;

        let names: &[&[u8]] = &[
            b"",
            b"abc",
            b"xxAbC",
            b"ABABC\n",
            b"abc/AbCd",
            b"\xffAbC",
            b"\xff",
            "Kſ ABC".as_bytes(),
            "xſKſy".as_bytes(),
            b"\xffk\xc5\xbf\xff",
            "CAFÉ".as_bytes(),
            b".ABC",
            b"AABBCCDD",
        ];
        for source in ["AbC", "^AbC", "AbC$", "^AbC$", "^Été$", "Ω", "^Σ$"] {
            assert!(has_uppercase(source, PatternKind::Regex), "{source}");
        }
        for source in ["^é$", "(?P<UPPER>lower)", r"\x61", r"\p{Lu}", "(?U)abc", "A["] {
            assert!(!has_uppercase(source, PatternKind::Regex), "{source}");
        }
        for kind in [PatternKind::Regex, PatternKind::Fixed] {
            for source in
                ["abc", "AbC", "ABC", "k", "S", "sks", "ks", "café", ".ABC", "a+b", "abc/"]
            {
                let expression = if kind == PatternKind::Fixed {
                    regex::escape(source)
                } else {
                    source.to_owned()
                };
                for case in [Case::Sensitive, Case::Insensitive, Case::Smart] {
                    let insensitive = match case {
                        Case::Sensitive => false,
                        Case::Insensitive => true,
                        Case::Smart => !has_uppercase(source, kind),
                    };
                    let canonical = RegexBuilder::new(&expression)
                        .case_insensitive(insensitive)
                        .dot_matches_new_line(true)
                        .build()
                        .unwrap();
                    let pattern = Pattern::compile(source, kind, case, 1 << 20, 1).unwrap();
                    for name in names {
                        assert_eq!(
                            pattern.matches(OsStr::from_bytes(name)),
                            canonical.is_match(name),
                            "{source:?} {case:?} {name:?}",
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn matcher_handles_newlines_and_unicode_smart_case() {
        let pattern =
            Pattern::compile(r"^été.x$", PatternKind::Regex, Case::Smart, 1 << 20, 1).unwrap();
        assert!(pattern.matches(OsStr::new("ÉTÉ\nx")));
        let pattern = Pattern::compile("ÉTÉ", PatternKind::Fixed, Case::Smart, 1 << 20, 1).unwrap();
        assert!(!pattern.matches(OsStr::new("été")));
        let pattern =
            Pattern::compile(r"\x41.z$", PatternKind::Regex, Case::Smart, 1 << 20, 1).unwrap();
        assert!(pattern.matches(OsStr::new("A.z")));
        assert!(!pattern.matches(OsStr::new("a.z")));
    }

    #[cfg(unix)]
    #[test]
    fn general_dot_patterns_preserve_native_name_semantics() {
        use std::os::unix::ffi::OsStrExt;
        for source in [".", ".*"] {
            let optimized =
                Pattern::compile(source, PatternKind::Regex, Case::Smart, 1 << 20, 1).unwrap();
            let canonical = RegexBuilder::new(source).dot_matches_new_line(true).build().unwrap();
            for bytes in [&b""[..], b"\xff", b"\xffa", b"\n", "é".as_bytes()] {
                assert_eq!(optimized.matches(OsStr::from_bytes(bytes)), canonical.is_match(bytes));
            }
        }
    }

    #[test]
    fn regex_errors_retain_the_existing_user_facing_details() {
        let budget = 128;
        for source in ["(", r"\p{Letter}{200}"] {
            let error = Pattern::compile(source, PatternKind::Regex, Case::Sensitive, budget, 1)
                .err()
                .unwrap();
            let reference = RegexBuilder::new(source)
                .dot_matches_new_line(true)
                .size_limit(budget)
                .dfa_size_limit(budget)
                .build()
                .unwrap_err();
            assert_eq!(error.message, reference.to_string());
        }
    }

    #[test]
    fn ascii_extensions_match_the_unicode_regex_contract() {
        for extension in ["", "rs", "ks", "tar.gz", "7", "\n"] {
            let matcher = RegexBuilder::new(&format!(r".\.{}\z", regex::escape(extension)))
                .case_insensitive(true)
                .build()
                .unwrap();
            for stem in [&b""[..], b"x", b"x\n", b"\xff", b"\xffx", "x�".as_bytes(), "é".as_bytes()]
            {
                for suffix in ["", "rs", "RS", "rſ", "Kſ", "tar.gz", "7", "\n"] {
                    let mut name = stem.to_vec();
                    name.push(b'.');
                    name.extend_from_slice(suffix.as_bytes());
                    assert_eq!(
                        ascii_extension(&name, extension),
                        matcher.is_match(&name),
                        "{name:?}, {extension:?}",
                    );
                }
            }
        }
    }

    #[test]
    fn glob_respects_separators_and_size_bounds_are_inclusive() {
        let pattern =
            Pattern::compile("a/*.rs", PatternKind::Glob, Case::Sensitive, 1 << 20, 1).unwrap();
        assert!(pattern.matches(OsStr::new("a/b.rs")));
        assert!(!pattern.matches(OsStr::new("a/nested/b.rs")));
        assert!(Size::AtLeast(4).matches(4));
        assert!(Size::AtMost(4).matches(4));
        assert!(!Size::Exact(4).matches(5));
    }
}
