use super::{
    visit_cli, Case, Diagnostic, Discovery, Entry, ErrorCode, Kind, Options, PatternKind, Size,
};
use clap::{Parser, ValueEnum};
use serde_json::json;
use std::{
    ffi::OsString,
    io::{self, BufWriter, IsTerminal, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Mutex,
    },
    time::{Duration, SystemTime},
};

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Prefix {
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Color {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Parser)]
#[command(disable_version_flag = true, about = "Discover files and directories")]
struct Args {
    /// Search expression. An empty expression matches all names.
    pattern: Option<String>,
    /// Directory roots. Defaults to the current directory.
    roots: Vec<PathBuf>,
    /// Add a pattern that every result must also match.
    #[arg(long = "and")]
    and: Vec<String>,
    /// Provide a root without a positional path.
    #[arg(long = "search-path", conflicts_with = "roots")]
    search_paths: Vec<PathBuf>,
    #[arg(short = 'g', long, conflicts_with = "fixed_strings")]
    glob: bool,
    #[arg(long, conflicts_with_all = ["glob", "fixed_strings"])]
    regex: bool,
    #[arg(short = 'F', long)]
    fixed_strings: bool,
    #[arg(short = 's', long, conflicts_with = "ignore_case")]
    case_sensitive: bool,
    #[arg(short = 'i', long)]
    ignore_case: bool,
    #[arg(short = 'H', long)]
    hidden: bool,
    #[arg(short = 'I', long)]
    no_ignore: bool,
    #[arg(long)]
    no_ignore_vcs: bool,
    #[arg(long)]
    no_require_git: bool,
    #[arg(short = 'u', long = "unrestricted")]
    unrestricted: bool,
    #[arg(short = 'L', long)]
    follow: bool,
    #[arg(long, visible_alias = "mount", visible_alias = "xdev")]
    one_file_system: bool,
    #[arg(short = 'p', long)]
    full_path: bool,
    #[arg(short = 'a', long)]
    absolute_path: bool,
    #[arg(short = 'E', long)]
    exclude: Vec<String>,
    #[arg(short = 'e', long)]
    extension: Vec<String>,
    #[arg(short = 't', long = "type", value_parser = parse_type)]
    kinds: Vec<TypeFilter>,
    #[arg(short = 'S', long, allow_hyphen_values = true, value_parser = parse_size)]
    size: Vec<Size>,
    #[arg(short = 'd', long, conflicts_with = "exact_depth")]
    max_depth: Option<usize>,
    #[arg(long, conflicts_with = "exact_depth")]
    min_depth: Option<usize>,
    #[arg(long)]
    exact_depth: Option<usize>,
    #[arg(long, visible_aliases = ["change-newer-than", "newer", "changed-after"], value_parser = parse_time)]
    changed_within: Option<SystemTime>,
    #[arg(long, visible_aliases = ["change-older-than", "older"], value_parser = parse_time)]
    changed_before: Option<SystemTime>,
    #[arg(short = 'j', long, value_parser = clap::value_parser!(u8).range(1..=32))]
    threads: Option<u8>,
    #[arg(long)]
    max_results: Option<u64>,
    #[arg(short = '1')]
    first: bool,
    #[arg(long)]
    max_visits: Option<u64>,
    #[arg(long)]
    timeout_ms: Option<u64>,
    #[arg(long, conflicts_with_all = ["exec", "exec_batch"])]
    confined_to: Option<PathBuf>,
    /// Return paths in deterministic native order.
    #[arg(long)]
    sort: bool,
    /// Maximum retained sort bytes.
    #[arg(long, requires = "sort")]
    max_sort_bytes: Option<usize>,
    #[arg(short = '0', long, conflicts_with = "json")]
    print0: bool,
    #[arg(long, value_enum, require_equals = true, num_args = 0..=1, default_value = "auto", default_missing_value = "always")]
    strip_cwd_prefix: Prefix,
    /// Print JSON Lines with structured entries and diagnostics.
    #[arg(long)]
    json: bool,
    #[arg(long, requires = "json")]
    metadata: bool,
    #[arg(short = 'c', long, value_enum, default_value = "auto")]
    color: Color,
    #[arg(short = 'q', long, visible_alias = "has-results", conflicts_with_all = ["json", "print0"])]
    quiet: bool,
    #[arg(long)]
    show_errors: bool,
    /// Grant argv-only execution when using --exec or --exec-batch.
    #[arg(long)]
    allow_process_exec: bool,
    /// Execute a command per result. Place this option after all search options.
    #[arg(short = 'x', long, num_args = 1.., allow_hyphen_values = true, conflicts_with = "exec_batch")]
    exec: Vec<OsString>,
    /// Execute a command over bounded batches. Place this option last.
    #[arg(short = 'X', long, num_args = 1.., allow_hyphen_values = true)]
    exec_batch: Vec<OsString>,
    #[arg(short = 'V', long)]
    version: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum TypeFilter {
    Kind(Kind),
    Empty,
    Executable,
}

pub(crate) fn parse_type(input: &str) -> Result<TypeFilter, String> {
    let kind = match input {
        "f" | "file" => Kind::File,
        "d" | "dir" | "directory" => Kind::Directory,
        "l" | "symlink" => Kind::Symlink,
        "s" | "socket" => Kind::Socket,
        "p" | "pipe" => Kind::Pipe,
        "b" | "block-device" => Kind::BlockDevice,
        "c" | "char-device" => Kind::CharDevice,
        "e" | "empty" => return Ok(TypeFilter::Empty),
        "x" | "executable" => return Ok(TypeFilter::Executable),
        _ => return Err(format!("unknown entry type {input:?}")),
    };
    Ok(TypeFilter::Kind(kind))
}

pub(crate) fn parse_size(input: &str) -> Result<Size, String> {
    let (ctor, number): (fn(u64) -> Size, _) = match input.as_bytes().first() {
        Some(b'+') => (Size::AtLeast, &input[1..]),
        Some(b'-') => (Size::AtMost, &input[1..]),
        _ => (Size::Exact, input),
    };
    let end = number.find(|c: char| !c.is_ascii_digit()).ok_or("size requires a unit")?;
    let (digits, unit) = number.split_at(end);
    let scale = match unit.to_ascii_lowercase().as_str() {
        "b" => 1,
        "k" | "kb" => 1_000,
        "m" | "mb" => 1_000_000,
        "g" | "gb" => 1_000_000_000,
        "t" | "tb" => 1_000_000_000_000,
        "ki" | "kib" => 1 << 10,
        "mi" | "mib" => 1 << 20,
        "gi" | "gib" => 1 << 30,
        "ti" | "tib" => 1 << 40,
        _ => return Err(format!("invalid size unit {unit:?}")),
    };
    let size = digits
        .parse::<u64>()
        .ok()
        .and_then(|n| n.checked_mul(scale))
        .ok_or("invalid or overflowing size")?;
    Ok(ctor(size))
}

fn parse_time(input: &str) -> Result<SystemTime, String> {
    if let Some(epoch) = input.strip_prefix('@') {
        let epoch = epoch.parse::<i64>().map_err(|error| error.to_string())?;
        let duration = Duration::from_secs(epoch.unsigned_abs());
        let timestamp = if epoch < 0 {
            SystemTime::UNIX_EPOCH.checked_sub(duration)
        } else {
            SystemTime::UNIX_EPOCH.checked_add(duration)
        };
        return timestamp.ok_or_else(|| "timestamp exceeds platform range".to_owned());
    }
    if let Ok(timestamp) = input.parse::<jiff::Timestamp>() {
        return Ok(timestamp.into());
    }
    if let Ok(date) = input.parse::<jiff::civil::Date>() {
        return date
            .at(0, 0, 0, 0)
            .to_zoned(jiff::tz::TimeZone::system())
            .map(|zoned| zoned.timestamp().into())
            .map_err(|error| error.to_string());
    }
    if let Ok(date) = input.parse::<jiff::civil::DateTime>() {
        return date
            .to_zoned(jiff::tz::TimeZone::system())
            .map(|zoned| zoned.timestamp().into())
            .map_err(|error| error.to_string());
    }
    let span = input.parse::<jiff::Span>().map_err(|err| err.to_string())?;
    if span.is_negative() {
        return Err("relative time must be nonnegative".into());
    }
    jiff::Zoned::now()
        .checked_sub(span)
        .map(|zoned| zoned.timestamp().into())
        .map_err(|err| err.to_string())
}

pub fn cli(args: impl IntoIterator<Item = OsString>, name: &'static str) -> ExitCode {
    let mut args = args.into_iter();
    let first = args.next();
    let second = args.next();
    if second.is_none() && first.as_deref().is_some_and(|arg| arg == "--version" || arg == "-V") {
        return print_version(name);
    }
    let args: Vec<_> = first.into_iter().chain(second).chain(args).collect();
    let json_errors = args.iter().take_while(|arg| *arg != "--").any(|arg| arg == "--json");
    let parsed = Args::try_parse_from(std::iter::once(OsString::from(name)).chain(args));
    let args = match parsed {
        Ok(parsed) => parsed,
        Err(error) => {
            let status = error.exit_code();
            if json_errors && status != 0 {
                eprintln!(
                    "{}",
                    json!({"kind": "diagnostic", "code": "usage", "message": error.to_string()})
                );
            } else {
                let _ = error.print();
            }
            return ExitCode::from(status as u8);
        }
    };
    if args.version {
        return print_version(name);
    }
    if (!args.exec.is_empty() || !args.exec_batch.is_empty()) && !args.allow_process_exec {
        let _ = report(
            &Diagnostic::new(
                ErrorCode::PermissionDenied,
                "execution requires --allow-process-exec",
            ),
            args.json,
        );
        return ExitCode::from(2);
    }
    let stdout = io::stdout();
    let color = matches!(args.color, Color::Always)
        || matches!(args.color, Color::Auto)
            && stdout.is_terminal()
            && std::env::var_os("NO_COLOR").is_none();
    let mut output = BufWriter::with_capacity(64 * 1024, stdout);
    match run(args, &mut output, color).and_then(|status| output.flush().map(|()| status)) {
        Ok(status) => ExitCode::from(status),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            let _ = report(&Diagnostic::new(ErrorCode::Io, error), json_errors);
            ExitCode::from(5)
        }
    }
}

fn print_version(name: &str) -> ExitCode {
    println!("{name} (Kujo {})", env!("CARGO_PKG_VERSION"));
    ExitCode::SUCCESS
}

fn run(args: Args, output: &mut (impl Write + Send), color: bool) -> io::Result<u8> {
    let mut roots = if args.search_paths.is_empty() { args.roots } else { args.search_paths };
    let explicit_roots = !roots.is_empty();
    if roots.is_empty() {
        roots.push(PathBuf::from("."));
    }
    for root in &mut roots {
        if args.absolute_path && args.confined_to.is_none() {
            *root = std::path::absolute(&root)?;
        }
        if args.confined_to.is_none() && !root.is_dir() {
            report(
                &Diagnostic::new(
                    ErrorCode::InvalidOptions,
                    "search root must be an existing directory",
                )
                .at(root),
                args.json,
            )?;
            return Ok(1);
        }
    }
    let strip_prefix = match args.strip_cwd_prefix {
        Prefix::Always => true,
        Prefix::Never => false,
        Prefix::Auto => !args.print0 && !explicit_roots,
    };
    let mut options = Options {
        roots,
        patterns: args.pattern.into_iter().chain(args.and).collect(),
        pattern_kind: if args.glob {
            PatternKind::Glob
        } else if args.fixed_strings {
            PatternKind::Fixed
        } else {
            PatternKind::Regex
        },
        case: if args.case_sensitive {
            Case::Sensitive
        } else if args.ignore_case {
            Case::Insensitive
        } else {
            Case::Smart
        },
        full_path: args.full_path,
        hidden: args.hidden || args.unrestricted,
        ignore: !args.no_ignore && !args.unrestricted,
        vcs_ignore: !args.no_ignore_vcs,
        require_git: !args.no_require_git,
        follow: args.follow,
        one_file_system: args.one_file_system,
        min_depth: args.exact_depth.or(args.min_depth).unwrap_or(1),
        max_depth: args.exact_depth.or(args.max_depth),
        kinds: args
            .kinds
            .iter()
            .filter_map(|kind| match kind {
                TypeFilter::Kind(kind) => Some(*kind),
                _ => None,
            })
            .collect(),
        empty: args.kinds.iter().any(|kind| matches!(kind, TypeFilter::Empty)),
        executable: args.kinds.iter().any(|kind| matches!(kind, TypeFilter::Executable)),
        extensions: args.extension,
        exclusions: args.exclude,
        sizes: args.size,
        modified_after: args.changed_within,
        modified_before: args.changed_before,
        metadata: args.metadata,
        sorted: args.sort,
        max_sort_bytes: args.max_sort_bytes.unwrap_or(super::DEFAULT_SORT_BYTES),
        threads: args.threads.map_or_else(
            || std::thread::available_parallelism().map_or(1, |n| n.get().min(8)),
            usize::from,
        ),
        max_results: if args.quiet || args.first {
            Some(1)
        } else {
            args.max_results.filter(|limit| *limit != 0)
        },
        max_visits: args.max_visits,
        timeout: args.timeout_ms.map(Duration::from_millis),
        confined_to: args.confined_to,
        cancellation: None,
    };
    if args.quiet
        && options.threads > 1
        && !options.sorted
        && !args.show_errors
        && !args.json
        && options.max_visits.is_none()
        && options.timeout.is_none()
        && options.max_depth.is_none_or(|depth| depth <= super::PARALLEL_MAX_DEPTH)
    {
        // A single matching path suffices for quiet mode. Avoid launching a
        // worker pool just to cancel it as soon as it starts.
        options.threads = 1;
        options.max_depth = options.max_depth.or(Some(super::PARALLEL_MAX_DEPTH));
    }
    let direct_walk = options.threads > 1
        || cfg!(target_os = "linux") && !options.follow && !options.one_file_system;
    if direct_walk
        && !options.sorted
        && options.confined_to.is_none()
        && (options.max_results.is_none() || args.quiet && options.threads == 1)
        && options.timeout.is_none()
        && options.max_visits.is_none()
        && !args.json
        && !args.show_errors
        && args.exec.is_empty()
        && args.exec_batch.is_empty()
    {
        let writer = Mutex::new((output, None));
        let found = AtomicBool::new(false);
        let result = visit_cli(options, || {
            let mut chunk = PathOutput { writer: &writer, bytes: Vec::new() };
            let found = &found;
            move |path: &Path, kind| {
                if args.quiet {
                    found.store(true, Relaxed);
                    return false;
                }
                // Vec writes cannot fail.
                write_entry(&mut chunk.bytes, path, kind, args.print0, color, strip_prefix)
                    .expect("writing to a Vec is infallible");
                chunk.bytes.len() < 64 * 1024 || chunk.flush()
            }
        });
        if let Err(error) = result {
            report(&error, false)?;
            return Ok(if error.code == ErrorCode::InvalidOptions { 2 } else { 1 });
        }
        if let Some(error) = writer.into_inner().unwrap().1 {
            return Err(error);
        }
        return Ok(u8::from(args.quiet && !found.load(Relaxed)));
    }
    let batch_size = if options.max_results.is_some()
        || options.timeout.is_some()
        || !args.exec.is_empty()
        || !args.exec_batch.is_empty()
    {
        1
    } else {
        32
    };
    let entries = match Discovery::open_with_batch(options, batch_size) {
        Ok(entries) => entries,
        Err(error) => {
            report(&error, args.json)?;
            return Ok(if error.code == ErrorCode::InvalidOptions { 2 } else { 1 });
        }
    };
    let mut found = false;
    let mut failed = false;
    let mut batch = Vec::new();
    let mut batch_bytes = 0usize;
    // Keep the argv storage bounded and leave room for the user's fixed arguments.
    let batch_limit = if cfg!(windows) { 4096 } else { 16384 };
    for result in entries {
        let entry = match result {
            Ok(entry) => entry,
            Err(error) => {
                let fatal = matches!(
                    error.code,
                    ErrorCode::Cancelled
                        | ErrorCode::Deadline
                        | ErrorCode::VisitLimit
                        | ErrorCode::SortLimit
                );
                if fatal || args.show_errors || args.json {
                    report(&error, args.json)?;
                }
                failed |= fatal;
                continue;
            }
        };
        found = true;
        if args.quiet {
            return Ok(0);
        }
        if !args.exec.is_empty() {
            failed |= !execute(&args.exec, std::slice::from_ref(&entry.path), args.json)?;
        } else if !args.exec_batch.is_empty() {
            let bytes = entry.path.as_os_str().as_encoded_bytes().len() + 1;
            if !batch.is_empty() && batch_bytes + bytes > batch_limit {
                failed |= !execute(&args.exec_batch, &batch, args.json)?;
                batch.clear();
                batch_bytes = 0;
            }
            batch.push(entry.path);
            batch_bytes += bytes;
        } else if args.json {
            write_json(output, &entry)?;
        } else {
            write_entry(output, &entry.path, entry.kind, args.print0, color, strip_prefix)?;
        }
    }
    if !batch.is_empty() {
        failed |= !execute(&args.exec_batch, &batch, args.json)?;
    }
    Ok(u8::from(failed || args.quiet && !found))
}

fn path_json(path: &Path) -> serde_json::Value {
    if let Some(path) = path.to_str() {
        return json!(path);
    }
    #[cfg(unix)]
    {
        json!({"encoding": "unix-bytes", "units": path.as_os_str().as_encoded_bytes()})
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        json!({"encoding": "windows-utf16", "units": path.as_os_str().encode_wide().collect::<Vec<_>>()})
    }
    #[cfg(not(any(unix, windows)))]
    json!({"encoding": "platform-bytes", "units": path.as_os_str().as_encoded_bytes()})
}

fn report(error: &Diagnostic, json_mode: bool) -> io::Result<()> {
    let stderr = io::stderr();
    let mut output = stderr.lock();
    if json_mode {
        writeln!(
            output,
            "{}",
            json!({
                "kind": "diagnostic", "code": error.code, "message": error.message,
                "path": error.path.as_deref().map(path_json),
            })
        )
    } else {
        writeln!(output, "find: {error}")
    }
}

fn write_json(output: &mut impl Write, entry: &Entry) -> io::Result<()> {
    let metadata = entry.metadata.as_ref().map(|meta| {
        json!({
            "size": meta.len(), "readonly": meta.permissions().readonly(),
            "modified_unix_ms": meta.modified().ok().map(|time| unix_millis(time.into_std())),
        })
    });
    serde_json::to_writer(
        &mut *output,
        &json!({
            "kind": "entry", "path": path_json(&entry.path), "depth": entry.depth,
            "file_type": entry.kind, "symlink": entry.symlink, "metadata": metadata,
        }),
    )?;
    output.write_all(b"\n")
}

pub(crate) fn unix_millis(time: SystemTime) -> i64 {
    let millis = time
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or_else(|err| -(err.duration().as_millis() as i128), |span| span.as_millis() as i128);
    millis.clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

// Workers render complete records locally and serialize only the bounded writes.
struct PathOutput<'a, 'out, W: Write> {
    writer: &'a Mutex<(&'out mut W, Option<io::Error>)>,
    bytes: Vec<u8>,
}

impl<W: Write> PathOutput<'_, '_, W> {
    fn flush(&mut self) -> bool {
        if self.bytes.is_empty() {
            return true;
        }
        let mut shared = self.writer.lock().unwrap();
        let (output, error) = &mut *shared;
        if error.is_none() {
            *error = output.write_all(&self.bytes).err();
        }
        self.bytes.clear();
        error.is_none()
    }
}

impl<W: Write> Drop for PathOutput<'_, '_, W> {
    fn drop(&mut self) {
        self.flush();
    }
}

fn write_entry(
    output: &mut impl Write,
    path: &Path,
    kind: Kind,
    nul: bool,
    color: bool,
    strip_prefix: bool,
) -> io::Result<()> {
    let path = if strip_prefix { path.strip_prefix(".").unwrap_or(path) } else { path };
    let code: &[u8] = match kind {
        Kind::Directory => b"\x1b[34m",
        Kind::Symlink => b"\x1b[36m",
        _ => b"\x1b[0m",
    };
    if color && !nul {
        output.write_all(code)?;
    }
    output.write_all(path.as_os_str().as_encoded_bytes())?;
    if kind == Kind::Directory {
        output.write_all(std::path::MAIN_SEPARATOR_STR.as_bytes())?;
    }
    if color && !nul {
        output.write_all(b"\x1b[0m")?;
    }
    output.write_all(if nul { b"\0" } else { b"\n" })
}

fn execute(template: &[OsString], paths: &[PathBuf], json_mode: bool) -> io::Result<bool> {
    #[cfg(windows)]
    let program = {
        let target = Path::new(&template[0]);
        match target.extension() {
            None => target.with_extension("exe"),
            Some(ext) if ext.eq_ignore_ascii_case("exe") || ext.eq_ignore_ascii_case("com") => {
                target.to_owned()
            }
            Some(_) => {
                report(
                    &Diagnostic::invalid(
                        "Windows execution requires a native .exe or .com program",
                    )
                    .at(target),
                    json_mode,
                )?;
                return Ok(false);
            }
        }
    };
    #[cfg(not(windows))]
    let program = &template[0];
    let mut command = Command::new(program);
    let mut replaced = false;
    for arg in &template[1..] {
        if matches!(arg.to_str(), Some("{}" | "{.}" | "{/}" | "{//}" | "{/.}")) {
            replaced = true;
            for path in paths {
                let replacement = match arg.to_str() {
                    Some("{.}") => path.with_extension("").into_os_string(),
                    Some("{/}") => path.file_name().unwrap_or(path.as_os_str()).to_owned(),
                    Some("{//}") => path.parent().unwrap_or(Path::new(".")).as_os_str().to_owned(),
                    Some("{/.}") => Path::new(path.file_name().unwrap_or(path.as_os_str()))
                        .with_extension("")
                        .into_os_string(),
                    _ => execution_path(path),
                };
                command.arg(replacement);
            }
        } else if arg == ";" {
            break;
        } else {
            command.arg(arg);
        }
    }
    if !replaced {
        command.args(paths.iter().map(|path| execution_path(path)));
    }
    match command.status() {
        Ok(status) if status.success() => Ok(true),
        Ok(status) => {
            report(
                &Diagnostic::new(ErrorCode::Io, format!("child returned {status}"))
                    .at(Path::new(&template[0])),
                json_mode,
            )?;
            Ok(false)
        }
        Err(error) => {
            report(&Diagnostic::new(ErrorCode::Io, error).at(Path::new(&template[0])), json_mode)?;
            Ok(false)
        }
    }
}

fn execution_path(path: &Path) -> OsString {
    if path.is_relative() && path.as_os_str().as_encoded_bytes().starts_with(b"-") {
        Path::new(".").join(path).into_os_string()
    } else {
        path.as_os_str().to_owned()
    }
}
