//! Kujo value and capability bindings for the shared search engine.
use super::{callbacks, Interpreter, Value};
use crate::path_security::open_regular_file;
use crate::search::walk::{walk, SearchFile, TypeChange, WalkDiagnostic, WalkOptions};
use crate::search::{
    decode_input, record_content, scan, Context, MatchCase, Matcher, PatternOptions, Record,
    RegexEngine, ScanOptions,
};
use std::collections::VecDeque;
use std::io::{self, BufRead, Read};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};

pub(crate) const BUILTINS: &[(&str, usize)] = &[
    ("search_compile", 2),
    ("search_scan", 4),
    ("search_scan_file", 4),
    ("search_scan_files", 5),
    ("search_scan_stdin", 3),
    ("search_walk", 3),
];

const PATTERN_CACHE_SIZE: usize = 4;
const MAX_PATTERN_BYTES: usize = 1 << 20;
const MAX_PATTERN_COUNT: usize = 1024;
const DEFAULT_SCAN_BYTES: u64 = 64 << 20;
const DEFAULT_WALK_FILES: u64 = 100_000;
const MAX_CONTEXT_RECORDS: u64 = 10_000;
const NATIVE_BEFORE_CONTEXT_BYTES: usize = 8 * 1024 * 1024;
const MAX_SUBMATCHES_PER_RECORD: usize = 100_000;
const MAX_CAPTURE_GROUPS_PER_RECORD: usize = 100_000;
const MATCH_OPTIONS: &[&str] = &[
    "fixed",
    "case",
    "word",
    "whole_line",
    "multiline",
    "dotall",
    "unicode",
    "crlf",
    "engine",
    "null_data",
];
const SCAN_OPTIONS: &[&str] = &[
    "invert",
    "null_data",
    "skip_binary",
    "max_matches",
    "max_bytes",
    "timeout_ms",
    "before",
    "after",
    "encoding",
    "captures",
];
const WALK_OPTIONS: &[&str] = &[
    "hidden",
    "follow",
    "ignore",
    "max_depth",
    "max_filesize",
    "max_files",
    "timeout_ms",
    "globs",
    "iglob",
    "types",
    "types_not",
    "require_git",
    "one_file_system",
];

type Result<T> = std::result::Result<T, Value>;

#[derive(Clone, Copy, PartialEq, Eq)]
struct MatchSettings {
    options: PatternOptions,
    engine: RegexEngine,
    terminator: u8,
}

struct CacheEntry {
    patterns: Vec<Arc<String>>,
    settings: MatchSettings,
    matcher: Arc<Matcher>,
}
static MATCHERS: Mutex<VecDeque<CacheEntry>> = Mutex::new(VecDeque::new());

fn dict<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::dict(entries.into_iter().map(|(key, value)| (Arc::<str>::from(key), value)).collect())
}

fn error(message: impl Into<String>) -> Value {
    Value::Error(message.into())
}

fn value_u64(number: u64) -> Value {
    // Host integers are signed. Native API budgets, input slice sizes and
    // single-search statistics all stay within i64.
    Value::Int(i64::try_from(number).expect("search statistic must fit in a Kujo integer"))
}

struct Options<'a>(&'a Value);

impl<'a> Options<'a> {
    fn parse(value: &'a Value, allowed: &[&str]) -> Result<Self> {
        let keys =
            value.dictionary_keys().ok_or_else(|| error("search options must be a dictionary"))?;
        if let Some(key) = keys.iter().find(|key| !allowed.contains(&key.as_str())) {
            return Err(error(format!("unknown search option: {key}")));
        }
        Ok(Self(value))
    }

    fn boolean(&self, name: &str, default: bool) -> Result<bool> {
        match self.0.dictionary_get(name) {
            None => Ok(default),
            Some(Value::Bool(value)) => Ok(value),
            _ => Err(error(format!("search option {name} must be a boolean"))),
        }
    }

    fn number(&self, name: &str) -> Result<Option<u64>> {
        match self.0.dictionary_get(name) {
            None => Ok(None),
            Some(Value::Int(n)) if n >= 0 => Ok(Some(n as u64)),
            _ => Err(error(format!("search option {name} must be a non-negative integer"))),
        }
    }

    fn strings(&self, name: &str) -> Result<Vec<String>> {
        match self.0.dictionary_get(name) {
            None => Ok(Vec::new()),
            Some(value @ Value::Array(_)) => pattern_strings(&value)
                .map(|values| values.iter().map(|value| value.as_ref().clone()).collect())
                .map_err(|_| {
                    error(format!("search option {name} exceeds its string array limits"))
                }),
            _ => Err(error(format!("search option {name} must be an array of strings"))),
        }
    }
}

fn match_settings(value: &Value, terminator: Option<u8>) -> Result<MatchSettings> {
    let options = Options::parse(value, MATCH_OPTIONS)?;
    let case = match value.dictionary_get("case") {
        None => MatchCase::Sensitive,
        Some(Value::Str(value)) => match value.as_str() {
            "sensitive" => MatchCase::Sensitive,
            "insensitive" => MatchCase::Insensitive,
            "smart" => MatchCase::Smart,
            _ => return Err(error("search option case must be sensitive, insensitive or smart")),
        },
        _ => return Err(error("search option case must be a string")),
    };
    let engine = match value.dictionary_get("engine") {
        None => RegexEngine::Default,
        Some(Value::Str(value)) => match value.as_str() {
            "default" => RegexEngine::Default,
            "auto" => RegexEngine::Auto,
            "pcre2" => RegexEngine::Pcre2,
            _ => return Err(error("search option engine must be default, auto or pcre2")),
        },
        _ => return Err(error("search option engine must be a string")),
    };
    let null_data = options.boolean("null_data", false)?;
    Ok(MatchSettings {
        options: PatternOptions {
            fixed: options.boolean("fixed", false)?,
            case,
            word: options.boolean("word", false)?,
            whole_line: options.boolean("whole_line", false)?,
            multiline: options.boolean("multiline", false)?,
            dotall: options.boolean("dotall", false)?,
            unicode: options.boolean("unicode", true)?,
            crlf: options.boolean("crlf", false)?,
        },
        engine,
        terminator: terminator.unwrap_or(if null_data { 0 } else { b'\n' }),
    })
}

fn pattern_strings(value: &Value) -> Result<Vec<Arc<String>>> {
    let strings = match value {
        Value::Str(pattern) => vec![pattern.clone()],
        Value::Array(values) if values.len() <= MAX_PATTERN_COUNT => values
            .iter()
            .map(|value| match value {
                Value::Str(pattern) => Ok(pattern.clone()),
                _ => Err(error("search patterns must be strings")),
            })
            .collect::<Result<Vec<_>>>()?,
        _ => return Err(error("search patterns must be a string or a bounded array of strings")),
    };
    let mut remaining = MAX_PATTERN_BYTES;
    for pattern in &strings {
        remaining = remaining
            .checked_sub(pattern.len())
            .ok_or_else(|| error("search patterns exceed the 1 MiB source limit"))?;
    }
    Ok(strings)
}

fn cached_matcher(patterns: Vec<Arc<String>>, settings: MatchSettings) -> Result<Arc<Matcher>> {
    let mut cache = MATCHERS.lock().map_err(|_| error("search matcher cache lock poisoned"))?;
    if let Some(index) =
        cache.iter().position(|item| item.patterns == patterns && item.settings == settings)
    {
        let item = cache.remove(index).expect("cache entry at index");
        let matcher = item.matcher.clone();
        cache.push_back(item);
        return Ok(matcher);
    }
    drop(cache);
    let sources: Vec<String> = patterns.iter().map(|pattern| pattern.as_ref().clone()).collect();
    let matcher = Arc::new(
        Matcher::compile_with_engine(
            &sources,
            &settings.options,
            settings.engine,
            settings.terminator,
        )
        .map_err(error)?,
    );
    let mut cache = MATCHERS.lock().map_err(|_| error("search matcher cache lock poisoned"))?;
    if let Some(existing) =
        cache.iter().find(|item| item.patterns == patterns && item.settings == settings)
    {
        return Ok(existing.matcher.clone());
    }
    if cache.len() == PATTERN_CACHE_SIZE {
        cache.pop_front();
    }
    cache.push_back(CacheEntry { patterns, settings, matcher: matcher.clone() });
    Ok(matcher)
}

fn prepare(pattern: &Value, terminator: Option<u8>) -> Result<(Arc<Matcher>, MatchSettings)> {
    let patterns = pattern
        .dictionary_get("patterns")
        .ok_or_else(|| error("search requires a pattern made with search_compile"))?;
    let options = pattern
        .dictionary_get("options")
        .ok_or_else(|| error("search requires a pattern made with search_compile"))?;
    let settings = match_settings(&options, terminator)?;
    let matcher = cached_matcher(pattern_strings(&patterns)?, settings)?;
    Ok((matcher, settings))
}

pub(super) fn path_value(path: &Path) -> Result<Value> {
    if let Some(path) = path.to_str() {
        return Ok(Value::str_ref(path));
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Ok(Value::bytes(path.as_os_str().as_bytes().to_vec()))
    }
    #[cfg(not(unix))]
    {
        Err(error("search encountered a path that Kujo cannot represent"))
    }
}

pub(super) fn path_from_value(value: &Value) -> Result<PathBuf> {
    match value {
        Value::Str(path) => Ok(PathBuf::from(path.as_str())),
        #[cfg(unix)]
        Value::Bytes(path) => {
            use std::os::unix::ffi::OsStrExt;
            Ok(PathBuf::from(std::ffi::OsStr::from_bytes(path)))
        }
        _ => Err(error("search path must be a string or native path bytes on Unix")),
    }
}

#[derive(Clone)]
struct Budget {
    start: Instant,
    timeout: Option<Duration>,
    cancelled: Option<Arc<AtomicBool>>,
}

impl Budget {
    fn new(interp: &Interpreter, options: &Options<'_>) -> Result<Self> {
        Ok(Self {
            start: Instant::now(),
            timeout: options.number("timeout_ms")?.map(Duration::from_millis),
            cancelled: interp.task_cancellation.clone(),
        })
    }

    fn check(&self) -> io::Result<()> {
        if self.cancelled.as_ref().is_some_and(|flag| flag.load(Ordering::Acquire)) {
            return Err(io::Error::other("search cancelled"));
        }
        if self.timeout.is_some_and(|timeout| self.start.elapsed() >= timeout) {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "search deadline exceeded"));
        }
        Ok(())
    }
}

/// Reject an artificial EOF at the budget boundary. Reporting EOF there could
/// turn a truncated line into an apparent match for an end-of-line anchor.
struct CheckedReader<R> {
    reader: R,
    budget: Budget,
    remaining: u64,
}

impl<R: BufRead> Read for CheckedReader<R> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if output.is_empty() {
            return Ok(0);
        }
        let mut input = self.fill_buf()?;
        let read = input.read(output)?;
        self.consume(read);
        Ok(read)
    }
}

impl<R: BufRead> BufRead for CheckedReader<R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.budget.check()?;
        let bytes = self.reader.fill_buf()?;
        if self.remaining == 0 && !bytes.is_empty() {
            return Err(io::Error::other("search byte limit exceeded"));
        }
        let length = bytes.len().min(usize::try_from(self.remaining).unwrap_or(usize::MAX));
        Ok(&bytes[..length])
    }

    fn consume(&mut self, length: usize) {
        self.remaining -= length as u64;
        self.reader.consume(length);
    }
}

fn invoke(
    callback: &mut callbacks::Callback<'_>,
    interp: &mut Interpreter,
    event: Value,
) -> Result<ControlFlow<()>> {
    match callback.invoke(interp, &[event]) {
        Value::Bool(false) => Ok(ControlFlow::Break(())),
        Value::Bool(true) | Value::Null => Ok(ControlFlow::Continue(())),
        failure @ (Value::Error(_) | Value::ErrorObject { .. }) => Err(failure),
        _ => Err(error("search visitor must return true, false or null")),
    }
}

fn record_value(
    record: Record<'_>,
    path: &Value,
    encoding: &Value,
    matcher: &Matcher,
    options: &ScanOptions,
    capture_groups: bool,
) -> Result<Value> {
    let spans = if record.selected { record.matches } else { &[] };
    let subject = record_content(record.bytes, options);
    let mut remaining_groups = MAX_CAPTURE_GROUPS_PER_RECORD;
    let ranges = spans
        .iter()
        .map(|span| {
            let start = value_u64(span.start as u64);
            let end = value_u64(span.end as u64);
            if !capture_groups {
                return Ok(dict([("start", start), ("end", end)]));
            }
            let ranges = matcher.capture_ranges(subject, span.start);
            if !matches!(ranges.first(), Some((_, Some(full))) if full == span) {
                return Err(error("search capture spans differ from the matched span"));
            }
            remaining_groups = remaining_groups
                .checked_sub(ranges.len())
                .ok_or_else(|| error("search capture group limit exceeded"))?;
            let groups = ranges.into_iter().enumerate().map(|(index, (name, range))| {
                let (start, end) = match range {
                    Some(range) => (value_u64(range.start as u64), value_u64(range.end as u64)),
                    None => (Value::Null, Value::Null),
                };
                dict([
                    ("index", value_u64(index as u64)),
                    ("name", name.as_deref().map(Value::str_ref).unwrap_or(Value::Null)),
                    ("start", start),
                    ("end", end),
                ])
            });
            Ok(dict([("start", start), ("end", end), ("groups", Value::array(groups.collect()))]))
        })
        .collect::<Result<Vec<_>>>()?;
    let column = spans.first().map(|span| value_u64(span.start as u64 + 1));
    Ok(dict([
        ("kind", Value::str_ref(if record.selected { "match" } else { "context" })),
        ("path", path.clone()),
        ("encoding", encoding.clone()),
        ("line", value_u64(record.line)),
        ("column", column.unwrap_or(Value::Null)),
        ("offset", value_u64(record.offset)),
        ("bytes", Value::bytes(record.bytes.to_vec())),
        ("submatches", Value::array(ranges)),
    ]))
}

struct ScanSummary {
    bytes_scanned: u64,
    matched_lines: u64,
    matches: u64,
    binary_offset: Option<u64>,
    stopped: bool,
}

impl ScanSummary {
    fn value(self) -> Value {
        dict([
            ("bytes_scanned", value_u64(self.bytes_scanned)),
            ("matched_lines", value_u64(self.matched_lines)),
            ("matches", value_u64(self.matches)),
            ("binary_offset", self.binary_offset.map(value_u64).unwrap_or(Value::Null)),
            ("stopped", Value::Bool(self.stopped)),
        ])
    }
}

fn scan_reader(
    interp: &mut Interpreter,
    reader: impl BufRead,
    path: Value,
    encoding: &str,
    pattern: &Value,
    options: &Value,
    callback: &Value,
) -> Result<ScanSummary> {
    if !callbacks::callable(callback) {
        return Err(error("search visitor must be a synchronous function"));
    }
    let options = Options::parse(options, SCAN_OPTIONS)?;
    let terminator = if options.0.dictionary_get("null_data").is_some() {
        Some(if options.boolean("null_data", false)? { 0 } else { b'\n' })
    } else {
        None
    };
    let (matcher, settings) = prepare(pattern, terminator)?;
    let capture_groups = options.boolean("captures", false)?;
    if capture_groups && settings.options.multiline {
        return Err(error("search captures require line-oriented matching"));
    }
    let encoding = Value::str_ref(encoding);
    let before = options.number("before")?.unwrap_or(0);
    let after = options.number("after")?.unwrap_or(0);
    if before.max(after) > MAX_CONTEXT_RECORDS {
        return Err(error(format!("search context exceeds {MAX_CONTEXT_RECORDS} records")));
    }
    let limit = options.number("max_matches")?;
    let contextual = before != 0 || after != 0;
    let scan_options = ScanOptions {
        invert: options.boolean("invert", false)?,
        terminator: settings.terminator,
        max_matches: if contextual && limit != Some(0) { None } else { limit },
        max_bytes: None,
        max_submatches_per_record: Some(MAX_SUBMATCHES_PER_RECORD),
        skip_binary: options.boolean("skip_binary", false)?,
        crlf: settings.options.crlf,
        ..ScanOptions::default()
    };
    let budget = Budget::new(interp, &options)?;
    let maximum = options.number("max_bytes")?.unwrap_or(DEFAULT_SCAN_BYTES);
    let reader = CheckedReader { reader, budget: budget.clone(), remaining: maximum };
    let mut callback = callbacks::Callback::new(callback);
    let mut visitor_error = None;
    let mut stopped = false;
    let mut selected = 0;
    let mut matches = 0;
    let mut context = Context::new(before as usize, after as usize, limit)
        .bounded_before(NATIVE_BEFORE_CONTEXT_BYTES)
        .map_err(|failure| error(failure.to_string()))?;
    let stats = scan(reader, &matcher, &scan_options, |record| {
        budget.check()?;
        let emit = |record: Record<'_>| {
            if record.selected {
                matches += record.matches.len() as u64;
                selected +=
                    record.bytes.iter().filter(|&&byte| byte == scan_options.terminator).count()
                        as u64;
                if !record.bytes.ends_with(&[scan_options.terminator]) {
                    selected += 1;
                }
            }
            let result =
                record_value(record, &path, &encoding, &matcher, &scan_options, capture_groups)
                    .and_then(|value| invoke(&mut callback, interp, value));
            match result {
                Ok(next) => {
                    stopped = next.is_break();
                    Ok(next)
                }
                Err(failure) => {
                    visitor_error = Some(failure);
                    Ok(ControlFlow::Break(()))
                }
            }
        };
        if contextual {
            context.push(record, emit)
        } else if record.selected {
            let mut emit = emit;
            emit(record)
        } else {
            Ok(ControlFlow::Continue(()))
        }
    })
    .map_err(|failure| error(failure.to_string()))?;
    if let Some(failure) = visitor_error {
        return Err(failure);
    }
    Ok(ScanSummary {
        bytes_scanned: stats.bytes,
        matched_lines: selected,
        matches,
        binary_offset: stats.binary_offset,
        stopped,
    })
}

type WalkEntry = std::result::Result<SearchFile, WalkDiagnostic>;

fn entry_value(entry: WalkEntry) -> Result<Value> {
    match entry {
        Ok(file) => Ok(dict([
            ("kind", Value::str_ref("file")),
            ("path", path_value(&file.path)?),
            ("explicit", Value::Bool(file.explicit)),
        ])),
        Err(diagnostic) => Ok(dict([
            ("kind", Value::str_ref("diagnostic")),
            ("message", Value::str_ref(&diagnostic.message)),
            ("ignore_rule", Value::Bool(diagnostic.ignore)),
        ])),
    }
}

fn walk_events(
    interp: &mut Interpreter,
    roots: &Value,
    options: &Value,
    mut visitor: impl FnMut(&mut Interpreter, WalkEntry) -> Result<ControlFlow<()>>,
) -> Result<Value> {
    let Value::Array(roots) = roots else {
        return Err(error("search roots must be a nonempty array of paths"));
    };
    if roots.is_empty() || roots.len() > DEFAULT_WALK_FILES as usize {
        return Err(error("search roots must contain between 1 and 100000 paths"));
    }
    let roots = roots.iter().map(path_from_value).collect::<Result<Vec<_>>>()?;
    let options = Options::parse(options, WALK_OPTIONS)?;
    let walk_options = WalkOptions {
        hidden: options.boolean("hidden", false)?,
        follow: options.boolean("follow", false)?,
        ignore: options.boolean("ignore", true)?,
        require_git: options.boolean("require_git", true)?,
        one_file_system: options.boolean("one_file_system", false)?,
        max_depth: options.number("max_depth")?.map(|n| usize::try_from(n).unwrap_or(usize::MAX)),
        max_filesize: options.number("max_filesize")?,
        globs: options
            .strings("globs")?
            .into_iter()
            .map(|value| (value, false))
            .chain(options.strings("iglob")?.into_iter().map(|value| (value, true)))
            .collect(),
        type_changes: options
            .strings("types")?
            .into_iter()
            .map(TypeChange::Select)
            .chain(options.strings("types_not")?.into_iter().map(TypeChange::Negate))
            .collect(),
        sorted: true,
        ..Default::default()
    };
    let budget = Budget::new(interp, &options)?;
    let limit = options.number("max_files")?.unwrap_or(DEFAULT_WALK_FILES);
    let mut files = 0;
    let mut diagnostics = 0;
    let mut stopped = limit == 0;
    if !stopped {
        let mut entries = walk(&roots, &walk_options).map_err(error)?;
        while !stopped && files < limit {
            budget.check().map_err(|failure| error(failure.to_string()))?;
            let Some(entry) = entries.next() else {
                break;
            };
            if entry.is_ok() {
                files += 1;
            } else {
                diagnostics += 1;
            }
            stopped = visitor(interp, entry)?.is_break();
        }
    }
    Ok(dict([
        ("files", value_u64(files)),
        ("diagnostics", value_u64(diagnostics)),
        ("stopped", Value::Bool(stopped || files == limit)),
    ]))
}

fn encoding_label(options: &Value) -> Result<Option<Arc<String>>> {
    match options.dictionary_get("encoding") {
        None => Ok(None),
        Some(Value::Str(label)) => Ok(Some(label)),
        _ => Err(error("search option encoding must be a string")),
    }
}

fn scan_buffer(
    interp: &mut Interpreter,
    reader: &[u8],
    pattern: &Value,
    options: &Value,
    callback: &Value,
) -> Result<ScanSummary> {
    let label = encoding_label(options)?;
    let encoding = label.as_ref().map_or("none", |label| label.as_str());
    if encoding == "none" {
        return scan_reader(interp, reader, Value::Null, encoding, pattern, options, callback);
    }
    let reader = decode_input(reader, Some(encoding)).map_err(error)?;
    scan_reader(interp, reader, Value::Null, encoding, pattern, options, callback)
}

fn scan_stream(
    interp: &mut Interpreter,
    reader: impl Read,
    path: Value,
    pattern: &Value,
    options: &Value,
    callback: &Value,
) -> Result<ScanSummary> {
    let label = encoding_label(options)?;
    let encoding = label.as_ref().map_or("auto", |label| label.as_str());
    let reader = decode_input(reader, Some(encoding)).map_err(error)?;
    scan_reader(interp, reader, path, encoding, pattern, options, callback)
}

pub(super) fn handle(interp: &mut Interpreter, name: &str, args: &[Value]) -> Option<Value> {
    let result = match (name, args) {
        ("search_compile", [patterns, options]) => pattern_strings(patterns)
            .and_then(|sources| cached_matcher(sources, match_settings(options, None)?))
            .map(|_| dict([("patterns", patterns.clone()), ("options", options.clone())])),
        ("search_scan", [Value::Str(input), pattern, options, callback]) => {
            scan_buffer(interp, input.as_bytes(), pattern, options, callback)
                .map(ScanSummary::value)
        }
        ("search_scan", [Value::Bytes(input), pattern, options, callback]) => {
            scan_buffer(interp, input.as_slice(), pattern, options, callback)
                .map(ScanSummary::value)
        }
        ("search_scan", _) => Err(error("search input must be a string or bytes")),
        ("search_scan_file", [path, pattern, options, callback]) => {
            scan_file(interp, path, pattern, options, callback).map(ScanSummary::value)
        }
        ("search_scan_stdin", [pattern, options, callback]) => {
            scan_stream(interp, io::stdin(), Value::Null, pattern, options, callback)
                .map(ScanSummary::value)
        }
        ("search_walk", [roots, options, callback]) if callbacks::callable(callback) => {
            let mut callback = callbacks::Callback::new(callback);
            walk_events(interp, roots, options, |interp, entry| {
                invoke(&mut callback, interp, entry_value(entry)?)
            })
        }
        ("search_walk" | "search_scan_files", args)
            if !args.last().is_some_and(callbacks::callable) =>
        {
            Err(error("search visitor must be a synchronous function"))
        }
        ("search_scan_files", [roots, pattern, walk_options, scan_options, callback]) => {
            scan_files(interp, roots, pattern, walk_options, scan_options, callback)
        }
        _ => return None,
    };
    Some(result.unwrap_or_else(|failure| failure))
}

fn scan_file(
    interp: &mut Interpreter,
    path: &Value,
    pattern: &Value,
    options: &Value,
    callback: &Value,
) -> Result<ScanSummary> {
    let native_path = path_from_value(path)?;
    let (file, _) = open_regular_file(&native_path)
        .map_err(|failure| error(format!("search {}: {failure}", native_path.display())))?;
    scan_stream(interp, file, path.clone(), pattern, options, callback)
}

fn scan_files(
    interp: &mut Interpreter,
    roots: &Value,
    pattern: &Value,
    walk_options: &Value,
    scan_options: &Value,
    visitor: &Value,
) -> Result<Value> {
    let mut diagnostic_visitor = callbacks::Callback::new(visitor);
    let mut files_searched = 0;
    let mut bytes_scanned = 0;
    let mut matched_lines = 0;
    let mut matches = 0;
    let traversal = walk_events(interp, roots, walk_options, |interp, entry| match entry {
        Ok(file) => {
            let path = path_value(&file.path)?;
            let scan = scan_file(interp, &path, pattern, scan_options, visitor)?;
            files_searched += 1;
            add_stat(&mut bytes_scanned, scan.bytes_scanned)?;
            add_stat(&mut matched_lines, scan.matched_lines)?;
            add_stat(&mut matches, scan.matches)?;
            Ok(if scan.stopped { ControlFlow::Break(()) } else { ControlFlow::Continue(()) })
        }
        diagnostic => invoke(&mut diagnostic_visitor, interp, entry_value(diagnostic)?),
    })?;
    Ok(dict([
        ("files_searched", value_u64(files_searched)),
        ("bytes_scanned", value_u64(bytes_scanned)),
        ("matched_lines", value_u64(matched_lines)),
        ("matches", value_u64(matches)),
        ("traversal", traversal),
    ]))
}

fn add_stat(counter: &mut u64, value: u64) -> Result<()> {
    *counter = counter
        .checked_add(value)
        .filter(|&total| total <= i64::MAX as u64)
        .ok_or_else(|| error("search statistics exceed the Kujo integer range"))?;
    Ok(())
}
