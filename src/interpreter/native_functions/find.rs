//! Value bindings for the native discovery cursor and streaming operations.
use super::{callbacks, Interpreter, Value};
use crate::find::{
    cli::{parse_size, parse_type, unix_millis, TypeFilter},
    Case, Diagnostic, Discovery, Entry, Kind, Options, PatternKind,
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, OnceLock},
    time::{Duration, SystemTime},
};

pub(crate) const BUILTINS: &[(&str, usize)] = &[
    ("find_open", 2),
    ("find_next", 1),
    ("find_close", 1),
    ("find_visit", 3),
    ("find_collect", 3),
];

const DEFAULT_MAX_VISITS: u64 = 1_000_000;
const MAX_COLLECT: i64 = 10_000;
const COLLECT_BYTES: usize = 8 << 20;
const KEYS: &[&str] = &[
    "patterns",
    "mode",
    "case",
    "full_path",
    "hidden",
    "ignore",
    "vcs_ignore",
    "require_git",
    "follow",
    "one_file_system",
    "min_depth",
    "max_depth",
    "types",
    "extensions",
    "exclusions",
    "sizes",
    "modified_after_ms",
    "modified_before_ms",
    "metadata",
    "sorted",
    "max_sort_bytes",
    "threads",
    "max_results",
    "max_visits",
    "timeout_ms",
    "confined_to",
];

fn dict<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::dict(entries.into_iter().map(|(key, value)| (Arc::<str>::from(key), value)).collect())
}

fn record<const N: usize>(
    keys: &OnceLock<Arc<Vec<Arc<str>>>>,
    names: [&str; N],
    values: [Value; N],
) -> Value {
    let keys = keys.get_or_init(|| Arc::new(names.into_iter().map(Arc::<str>::from).collect()));
    Value::FixedDict { keys: keys.clone(), values: Arc::new(Vec::from(values)) }
}

fn diagnostic(code: &str, message: impl ToString, path: Value) -> Value {
    dict([
        ("kind", Value::str_ref("diagnostic")),
        ("code", Value::str_ref(code)),
        ("message", Value::str_ref(&message.to_string())),
        ("path", path),
    ])
}

fn invalid(message: impl ToString) -> Value {
    diagnostic("invalid_options", message, Value::Null)
}

fn path_value(path: &Path) -> Value {
    if let Some(path) = path.to_str() {
        return Value::str_ref(path);
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        dict([
            ("encoding", Value::str_ref("windows-utf16")),
            (
                "units",
                Value::array(
                    path.as_os_str().encode_wide().map(|n| Value::Int(i64::from(n))).collect(),
                ),
            ),
        ])
    }
    #[cfg(not(windows))]
    Value::bytes(path.as_os_str().as_encoded_bytes().to_vec())
}

fn path_from_value(value: &Value) -> Result<PathBuf, Value> {
    match value {
        Value::Str(path) => Ok(PathBuf::from(path.as_str())),
        #[cfg(unix)]
        Value::Bytes(path) => {
            use std::os::unix::ffi::OsStrExt;
            Ok(PathBuf::from(std::ffi::OsStr::from_bytes(path)))
        }
        #[cfg(windows)]
        value if matches!(value.dictionary_get("encoding"), Some(Value::Str(encoding)) if encoding.as_str() == "windows-utf16") =>
        {
            use std::os::windows::ffi::OsStringExt;
            if let Some(Value::Array(units)) = value.dictionary_get("units") {
                let units = units
                    .iter()
                    .map(|unit| match unit {
                        Value::Int(n) => u16::try_from(*n).ok(),
                        _ => None,
                    })
                    .collect::<Option<Vec<_>>>();
                if let Some(units) = units {
                    return Ok(PathBuf::from(std::ffi::OsString::from_wide(&units)));
                }
            }
            Err(invalid("invalid Windows UTF-16 path"))
        }
        _ => Err(invalid("expected a string or a platform-native path")),
    }
}

struct Config<'a>(&'a Value);

impl Config<'_> {
    fn bool(&self, key: &str, default: bool) -> Result<bool, Value> {
        match self.0.dictionary_get(key) {
            None => Ok(default),
            Some(Value::Bool(value)) => Ok(value),
            _ => Err(invalid(format!("{key} must be boolean"))),
        }
    }

    fn int(&self, key: &str) -> Result<Option<i64>, Value> {
        match self.0.dictionary_get(key) {
            None => Ok(None),
            Some(Value::Int(value)) => Ok(Some(value)),
            _ => Err(invalid(format!("{key} must be an integer"))),
        }
    }

    fn unsigned(&self, key: &str) -> Result<Option<u64>, Value> {
        self.int(key)?
            .map(u64::try_from)
            .transpose()
            .map_err(|_| invalid(format!("{key} must be nonnegative")))
    }

    fn usize(&self, key: &str) -> Result<Option<usize>, Value> {
        self.unsigned(key)?
            .map(usize::try_from)
            .transpose()
            .map_err(|_| invalid(format!("{key} exceeds platform range")))
    }

    fn strings(&self, key: &str) -> Result<Vec<String>, Value> {
        let Some(value) = self.0.dictionary_get(key) else {
            return Ok(Vec::new());
        };
        if let Value::Array(values) = value {
            if values.len() <= 1024 {
                let mut bytes = 0;
                let mut result = Vec::with_capacity(values.len());
                for value in values.iter() {
                    let Value::Str(text) = value else {
                        return Err(invalid(format!("{key} requires strings")));
                    };
                    bytes += text.len();
                    if bytes > 1 << 20 {
                        return Err(invalid(format!("{key} exceeds its byte budget")));
                    }
                    result.push(text.as_ref().clone());
                }
                return Ok(result);
            }
        }
        Err(invalid(format!("{key} requires an array of at most 1024 strings")))
    }

    fn time(&self, key: &str) -> Result<Option<SystemTime>, Value> {
        self.int(key)?
            .map(|ms| {
                let offset = Duration::from_millis(ms.unsigned_abs());
                let time = if ms < 0 {
                    SystemTime::UNIX_EPOCH.checked_sub(offset)
                } else {
                    SystemTime::UNIX_EPOCH.checked_add(offset)
                };
                time.ok_or_else(|| invalid(format!("{key} exceeds platform range")))
            })
            .transpose()
    }
}

fn open(interp: &Interpreter, roots: &Value, config: &Value) -> Result<Discovery, Value> {
    let Value::Array(roots) = roots else {
        return Err(invalid("roots must be an array of paths"));
    };
    if roots.is_empty() || roots.len() > 1024 {
        return Err(invalid("provide between 1 and 1024 roots"));
    }
    let keys = config.dictionary_keys().ok_or_else(|| invalid("options must be a dictionary"))?;
    if let Some(key) = keys.iter().find(|key| !KEYS.contains(&key.as_str())) {
        return Err(invalid(format!("unknown discovery option {key}")));
    }
    let c = Config(config);
    let pattern_kind = match config.dictionary_get("mode") {
        None => PatternKind::Regex,
        Some(Value::Str(mode)) if mode.as_str() == "regex" => PatternKind::Regex,
        Some(Value::Str(mode)) if mode.as_str() == "glob" => PatternKind::Glob,
        Some(Value::Str(mode)) if mode.as_str() == "fixed" => PatternKind::Fixed,
        _ => return Err(invalid("mode must be regex, glob or fixed")),
    };
    let case = match config.dictionary_get("case") {
        None => Case::Smart,
        Some(Value::Str(case)) if case.as_str() == "smart" => Case::Smart,
        Some(Value::Str(case)) if case.as_str() == "sensitive" => Case::Sensitive,
        Some(Value::Str(case)) if case.as_str() == "insensitive" => Case::Insensitive,
        _ => return Err(invalid("case must be smart, sensitive or insensitive")),
    };
    let mut kinds = Vec::new();
    let mut empty = false;
    let mut executable = false;
    for kind in c.strings("types")? {
        match parse_type(&kind).map_err(invalid)? {
            TypeFilter::Kind(kind) => kinds.push(kind),
            TypeFilter::Empty => empty = true,
            TypeFilter::Executable => executable = true,
        }
    }
    let opts = Options {
        roots: roots.iter().map(path_from_value).collect::<Result<_, _>>()?,
        patterns: c.strings("patterns")?,
        pattern_kind,
        case,
        full_path: c.bool("full_path", false)?,
        hidden: c.bool("hidden", false)?,
        ignore: c.bool("ignore", true)?,
        vcs_ignore: c.bool("vcs_ignore", true)?,
        require_git: c.bool("require_git", true)?,
        follow: c.bool("follow", false)?,
        one_file_system: c.bool("one_file_system", false)?,
        min_depth: c.usize("min_depth")?.unwrap_or(1),
        max_depth: c.usize("max_depth")?,
        kinds,
        empty,
        executable,
        extensions: c.strings("extensions")?,
        exclusions: c.strings("exclusions")?,
        sizes: c
            .strings("sizes")?
            .iter()
            .map(|size| parse_size(size).map_err(invalid))
            .collect::<Result<_, _>>()?,
        modified_after: c.time("modified_after_ms")?,
        modified_before: c.time("modified_before_ms")?,
        metadata: c.bool("metadata", false)?,
        sorted: c.bool("sorted", false)?,
        max_sort_bytes: c.usize("max_sort_bytes")?.unwrap_or(crate::find::DEFAULT_SORT_BYTES),
        threads: c.usize("threads")?.unwrap_or(1),
        max_results: c.unsigned("max_results")?,
        max_visits: Some(c.unsigned("max_visits")?.unwrap_or(DEFAULT_MAX_VISITS)),
        timeout: c.unsigned("timeout_ms")?.map(Duration::from_millis),
        cancellation: interp.task_cancellation.clone(),
        confined_to: config
            .dictionary_get("confined_to")
            .as_ref()
            .map(path_from_value)
            .transpose()?,
    };
    Discovery::open(opts).map_err(diagnostic_value)
}

fn diagnostic_value(error: Diagnostic) -> Value {
    diagnostic(
        error.code.as_str(),
        error.message,
        error.path.as_deref().map_or(Value::Null, path_value),
    )
}

fn entry_kind_value(kind: Kind) -> Value {
    // Results own their dictionary but share these immutable runtime strings.
    static KINDS: LazyLock<[Value; Kind::Other as usize + 1]> = LazyLock::new(|| {
        [
            Kind::File,
            Kind::Directory,
            Kind::Symlink,
            Kind::Socket,
            Kind::Pipe,
            Kind::BlockDevice,
            Kind::CharDevice,
            Kind::Other,
        ]
        .map(|kind| Value::str_ref(kind.as_str()))
    });
    KINDS[kind as usize].clone()
}

fn entry_value(entry: Entry) -> Value {
    static ENTRY_KEYS: OnceLock<Arc<Vec<Arc<str>>>> = OnceLock::new();
    static METADATA_KEYS: OnceLock<Arc<Vec<Arc<str>>>> = OnceLock::new();
    static ENTRY_TAG: LazyLock<Value> = LazyLock::new(|| Value::str_ref("entry"));

    let metadata = entry.metadata.map_or(Value::Null, |meta| {
        record(
            &METADATA_KEYS,
            ["modified_unix_ms", "readonly", "size"],
            [
                meta.modified()
                    .ok()
                    .map_or(Value::Null, |time| Value::Int(unix_millis(time.into_std()))),
                Value::Bool(meta.permissions().readonly()),
                Value::Int(i64::try_from(meta.len()).unwrap_or(i64::MAX)),
            ],
        )
    });
    let path = match entry.path.into_os_string().into_string() {
        Ok(path) => Value::str(path),
        #[cfg(windows)]
        Err(path) => path_value(Path::new(&path)),
        #[cfg(not(windows))]
        Err(path) => Value::bytes(path.into_encoded_bytes()),
    };
    record(
        &ENTRY_KEYS,
        ["depth", "file_type", "kind", "metadata", "path", "symlink"],
        [
            Value::Int(entry.depth as i64),
            entry_kind_value(entry.kind),
            ENTRY_TAG.clone(),
            metadata,
            path,
            Value::Bool(entry.symlink),
        ],
    )
}

fn visit(interp: &mut Interpreter, roots: &Value, options: &Value, callback: &Value) -> Value {
    if !callbacks::callable(callback) {
        return invalid("visitor must be a synchronous function");
    }
    let entries = match open(interp, roots, options) {
        Ok(entries) => entries,
        Err(error) => return error,
    };
    let mut callback = callbacks::Callback::new(callback);
    let mut count = 0;
    let mut diagnostics = 0;
    let mut stopped = false;
    for result in entries {
        let event = match result {
            Ok(entry) => {
                count += 1;
                entry_value(entry)
            }
            Err(error) => {
                diagnostics += 1;
                diagnostic_value(error)
            }
        };
        match callback.invoke(interp, &[event]) {
            Value::Bool(true) | Value::Null => {}
            Value::Bool(false) => {
                stopped = true;
                break;
            }
            failure @ (Value::Error(_) | Value::ErrorObject { .. }) => return failure,
            _ => return invalid("visitor must return true, false or null"),
        }
    }
    dict([
        ("entries", Value::Int(count)),
        ("diagnostics", Value::Int(diagnostics)),
        ("stopped", Value::Bool(stopped)),
    ])
}

fn collect(interp: &Interpreter, roots: &Value, options: &Value, limit: i64) -> Value {
    if !(1..=MAX_COLLECT).contains(&limit) {
        return invalid("collection limit must be between 1 and 10000");
    }
    let entries = match open(interp, roots, options) {
        Ok(entries) => entries,
        Err(error) => return error,
    };
    let mut values = Vec::new();
    let mut budget = COLLECT_BYTES;
    let mut truncated = false;
    for event in entries {
        let size = match &event {
            Ok(entry) => entry.path.as_os_str().as_encoded_bytes().len() * 8,
            Err(error) => {
                error.message.len()
                    + error
                        .path
                        .as_ref()
                        .map_or(0, |path| path.as_os_str().as_encoded_bytes().len() * 8)
            }
        } + 2048;
        if values.len() == limit as usize || size > budget {
            truncated = true;
            break;
        }
        budget -= size;
        values.push(event.map_or_else(diagnostic_value, entry_value));
    }
    dict([("events", Value::array(values)), ("truncated", Value::Bool(truncated))])
}

pub(super) fn handle(interp: &mut Interpreter, name: &str, args: &[Value]) -> Option<Value> {
    Some(match (name, args) {
        ("find_open", [roots, options]) => open(interp, roots, options).map_or_else(
            |error| error,
            |entries| Value::FindStream(Arc::new(Mutex::new(Some(entries)))),
        ),
        ("find_next", [Value::FindStream(cursor)]) => {
            let Ok(mut cursor) = cursor.lock() else {
                return Some(invalid("discovery cursor failed"));
            };
            cursor
                .as_mut()
                .and_then(Iterator::next)
                .map_or(Value::Null, |event| event.map_or_else(diagnostic_value, entry_value))
        }
        ("find_close", [Value::FindStream(cursor)]) => {
            let Ok(mut cursor) = cursor.lock() else {
                return Some(invalid("discovery cursor failed"));
            };
            cursor.take();
            Value::Null
        }
        ("find_next" | "find_close", [_]) => invalid("expected a discovery cursor"),
        ("find_visit", [roots, options, callback]) => visit(interp, roots, options, callback),
        ("find_collect", [roots, options, Value::Int(limit)]) => {
            collect(interp, roots, options, *limit)
        }
        ("find_collect", [_, _, _]) => invalid("collection limit must be an integer"),
        _ => return None,
    })
}
