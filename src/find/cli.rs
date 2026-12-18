use super::{
    visit_cli, Case, CliPath, Diagnostic, Discovery, Entry, ErrorCode, Kind, Options, PatternKind,
    Size,
};
use clap::{Parser, ValueEnum};
use lexopt::Arg;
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

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
enum Prefix {
    #[default]
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
enum Color {
    #[default]
    Auto,
    Always,
    Never,
}

#[derive(Debug, Default, Parser)]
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

// Ordinary searches use the same lean token reader as native grep.
// Clap handles help, diagnostics and options outside this subset.
fn parse_simple(args: &[OsString]) -> Option<Args> {
    parse_simple_args(args.iter().cloned())
}

fn parse_simple_args(args: impl IntoIterator<Item = OsString>) -> Option<Args> {
    let mut parsed = Args::default();
    let mut parser = lexopt::Parser::from_args(args);
    while let Some(arg) = parser.next().ok()? {
        match arg {
            Arg::Value(value) => {
                if parsed.pattern.is_none() {
                    parsed.pattern = Some(value.into_string().ok()?);
                } else if value.is_empty() {
                    return None;
                } else {
                    parsed.roots.push(value.into());
                }
            }
            Arg::Short(short) => apply_simple(short_flag(short)?, &mut parser, &mut parsed)?,
            Arg::Long(name) => {
                let name = name.to_owned();
                apply_simple(&name, &mut parser, &mut parsed)?;
            }
        }
    }
    let modes = u8::from(parsed.glob) + u8::from(parsed.fixed_strings) + u8::from(parsed.regex);
    (modes <= 1
        && !(parsed.case_sensitive && parsed.ignore_case)
        && !(parsed.quiet && parsed.print0))
        .then_some(parsed)
}

fn short_flag(flag: char) -> Option<&'static str> {
    Some(match flag {
        'g' => "glob",
        'F' => "fixed-strings",
        's' => "case-sensitive",
        'i' => "ignore-case",
        'H' => "hidden",
        'I' => "no-ignore",
        'u' => "unrestricted",
        'L' => "follow",
        'p' => "full-path",
        'a' => "absolute-path",
        'E' => "exclude",
        'e' => "extension",
        't' => "type",
        'S' => "size",
        'd' => "max-depth",
        'j' => "threads",
        '0' => "print0",
        'q' => "quiet",
        _ => return None,
    })
}

fn apply_simple(name: &str, parser: &mut lexopt::Parser, args: &mut Args) -> Option<()> {
    let mut value = || {
        let value = parser.value().ok()?.into_string().ok()?;
        (name == "size" || !value.starts_with('-')).then_some(value)
    };
    let flag = match name {
        "glob" => &mut args.glob,
        "regex" => &mut args.regex,
        "fixed-strings" => &mut args.fixed_strings,
        "case-sensitive" => &mut args.case_sensitive,
        "ignore-case" => &mut args.ignore_case,
        "hidden" => &mut args.hidden,
        "no-ignore" => &mut args.no_ignore,
        "no-ignore-vcs" => &mut args.no_ignore_vcs,
        "no-require-git" => &mut args.no_require_git,
        "unrestricted" => &mut args.unrestricted,
        "follow" => &mut args.follow,
        "full-path" => &mut args.full_path,
        "absolute-path" => &mut args.absolute_path,
        "print0" => &mut args.print0,
        "quiet" | "has-results" => &mut args.quiet,
        "sort" => &mut args.sort,
        _ => {
            match name {
                "and" => args.and.push(value()?),
                "exclude" => args.exclude.push(value()?),
                "extension" => args.extension.push(value()?),
                "type" => args.kinds.push(parse_type(&value()?).ok()?),
                "size" => args.size.push(parse_size(&value()?).ok()?),
                "max-depth" if args.max_depth.is_none() => {
                    args.max_depth = Some(value()?.parse().ok()?);
                }
                "threads" if args.threads.is_none() => {
                    let threads = value()?.parse().ok()?;
                    if !(1..=32).contains(&threads) {
                        return None;
                    }
                    args.threads = Some(threads);
                }
                _ => return None,
            }
            return Some(());
        }
    };
    (!std::mem::replace(flag, true)).then_some(())
}

pub fn cli(args: impl IntoIterator<Item = OsString>, name: &'static str) -> ExitCode {
    ExitCode::from(cli_status(args, name))
}

/// Run Find with process arguments already positioned after the command name.
/// `skipped` is the number of consumed arguments, including the executable.
pub fn cli_from_process_args(
    args: std::iter::Skip<std::env::ArgsOs>,
    skipped: usize,
    name: &'static str,
) -> ExitCode {
    let mut args = args.peekable();
    let first = args.next();
    if first.as_deref().is_some_and(is_version) && args.peek().is_none() {
        return ExitCode::from(print_version(name));
    }
    // The lean parser can take ownership. Only the canonical fallback
    // needs to read the process arguments again.
    let status = if let Some(parsed) = parse_simple_args(first.into_iter().chain(args)) {
        run_cli_args::<false>(parsed, name, false)
    } else {
        run_canonical_args(std::env::args_os().skip(skipped).collect(), name)
    };
    ExitCode::from(status)
}

#[doc(hidden)]
pub fn cli_status(args: impl IntoIterator<Item = OsString>, name: &'static str) -> u8 {
    let mut args = args.into_iter();
    let first = args.next();
    let second = args.next();
    if second.is_none() && first.as_deref().is_some_and(is_version) {
        return print_version(name);
    }
    let args: Vec<_> = first.into_iter().chain(second).chain(args).collect();
    if let Some(parsed) = parse_simple(&args) {
        return run_cli_args::<false>(parsed, name, false);
    }
    run_canonical_args(args, name)
}

fn run_canonical_args(args: Vec<OsString>, name: &'static str) -> u8 {
    let json_errors = args.iter().take_while(|arg| *arg != "--").any(|arg| arg == "--json");
    match Args::try_parse_from(std::iter::once(OsString::from(name)).chain(args)) {
        Ok(parsed) => run_cli_args::<false>(parsed, name, json_errors),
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
            status as u8
        }
    }
}

#[doc(hidden)]
pub fn try_simple_cli(args: impl Iterator<Item = OsString>, name: &'static str) -> Option<u8> {
    let mut args = args.peekable();
    let first = args.next();
    if first.as_deref().is_some_and(is_version) && args.peek().is_none() {
        return Some(print_version(name));
    }
    let parsed = parse_simple_args(first.into_iter().chain(args))?;
    // This entry point is used by the Linux bundle. These options always
    // take the plain streaming path, regardless of worker count. Keeping a
    // separate monomorphization lets the launcher omit result collection and
    // execution code while the embedded runtime retains normal CLI behavior.
    if !cfg!(target_os = "linux") || parsed.sort || parsed.follow {
        return None;
    }
    Some(run_cli_args::<true>(parsed, name, false))
}

fn is_version(arg: &std::ffi::OsStr) -> bool {
    arg == "--version" || arg == "-V"
}

fn run_cli_args<const STREAM_ONLY: bool>(args: Args, name: &'static str, json_errors: bool) -> u8 {
    if args.version {
        return print_version(name);
    }
    if !STREAM_ONLY
        && (!args.exec.is_empty() || !args.exec_batch.is_empty())
        && !args.allow_process_exec
    {
        let _ = report(
            &Diagnostic::new(
                ErrorCode::PermissionDenied,
                "execution requires --allow-process-exec",
            ),
            args.json,
        );
        return 2;
    }
    let quiet = args.quiet;
    let color = !quiet
        && !args.print0
        && (matches!(args.color, Color::Always)
            || matches!(args.color, Color::Auto)
                && io::stdout().is_terminal()
                && std::env::var_os("NO_COLOR").is_none());
    let capacity = if quiet { 0 } else { 64 * 1024 };
    let stdout = FindStdout {
        stdout: None,
        #[cfg(unix)]
        raw: args.print0 && !args.json,
    };
    let mut output = BufWriter::with_capacity(capacity, stdout);
    let result = run::<STREAM_ONLY>(args, &mut output, color).and_then(|status| {
        if !quiet {
            output.flush()?;
        }
        Ok(status)
    });
    match result {
        Ok(status) => status,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => 0,
        Err(error) => {
            let _ = report(&Diagnostic::new(ErrorCode::Io, error), json_errors);
            5
        }
    }
}

fn print_version(name: &str) -> u8 {
    println!("{name} (Kujo {})", env!("CARGO_PKG_VERSION"));
    0
}

fn run<const STREAM_ONLY: bool>(
    args: Args,
    output: &mut (impl Write + Send),
    color: bool,
) -> io::Result<u8> {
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
    if STREAM_ONLY
        || direct_walk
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
        let writer = Mutex::new(SharedOutput::new(output));
        let found = AtomicBool::new(false);
        let result = visit_cli(options, !strip_prefix && !color, || {
            let mut chunk = PathOutput::new(&writer);
            let found = &found;
            move |path| {
                if args.quiet {
                    found.store(true, Relaxed);
                    return false;
                }
                match path {
                    CliPath::Path(path, kind) => {
                        write_entry(&mut chunk.bytes, path, kind, args.print0, color, strip_prefix)
                            .expect("writing to a Vec is infallible");
                    }
                    #[cfg(target_os = "linux")]
                    CliPath::Parts(prefix, name) => {
                        chunk.bytes.extend_from_slice(prefix);
                        chunk.bytes.extend_from_slice(name);
                        chunk.bytes.push(if args.print0 { 0 } else { b'\n' });
                    }
                }
                chunk.flush_when_ready()
            }
        });
        if let Err(error) = result {
            report(&error, false)?;
            return Ok(if error.code == ErrorCode::InvalidOptions { 2 } else { 1 });
        }
        if let Some(error) = writer.into_inner().unwrap().error {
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

// NUL-delimited records are binary. On Unix, bypass stdout's line buffer
// so batches go through a single buffering layer even when paths contain newlines.
struct FindStdout {
    stdout: Option<io::Stdout>,
    #[cfg(unix)]
    raw: bool,
}

impl Write for FindStdout {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        #[cfg(unix)]
        let first_write = self.stdout.is_none();
        let stdout = self.stdout.get_or_insert_with(io::stdout);
        #[cfg(unix)]
        if self.raw {
            if first_write {
                stdout.flush()?;
            }
            return rustix::io::write(&*stdout, bytes).map_err(Into::into);
        }
        stdout.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        #[cfg(unix)]
        if self.raw {
            return Ok(());
        }
        self.stdout.as_mut().map_or(Ok(()), Write::flush)
    }
}

struct SharedOutput<'a, W> {
    output: &'a mut W,
    error: Option<io::Error>,
    started: bool,
}

impl<'a, W> SharedOutput<'a, W> {
    fn new(output: &'a mut W) -> Self {
        Self { output, error: None, started: false }
    }
}

// Workers render complete records locally and serialize only the bounded writes.
struct PathOutput<'a, 'out, W: Write> {
    writer: &'a Mutex<SharedOutput<'out, W>>,
    bytes: Vec<u8>,
    threshold: usize,
}

impl<'a, 'out, W: Write> PathOutput<'a, 'out, W> {
    const FIRST_BYTES: usize = 4096;
    const CHUNK_BYTES: usize = 64 * 1024;
    const MAX_PENDING_BYTES: usize = 2 * Self::CHUNK_BYTES;

    fn new(writer: &'a Mutex<SharedOutput<'out, W>>) -> Self {
        Self { writer, bytes: Vec::new(), threshold: Self::FIRST_BYTES }
    }

    fn flush_when_ready(&mut self) -> bool {
        if self.bytes.len() < self.threshold {
            return true;
        }
        if self.bytes.len() >= Self::MAX_PENDING_BYTES {
            self.threshold = Self::CHUNK_BYTES;
            return self.flush();
        }
        match self.writer.try_lock() {
            Ok(mut shared) => {
                self.threshold = Self::CHUNK_BYTES;
                if shared.started && self.bytes.len() < Self::CHUNK_BYTES {
                    return shared.error.is_none();
                }
                Self::write_pending(&mut self.bytes, &mut shared)
            }
            // Keep traversing during an overlapping write. Block at the
            // upper limit to bound memory and propagate output failures.
            Err(std::sync::TryLockError::WouldBlock) => {
                self.threshold = Self::MAX_PENDING_BYTES;
                true
            }
            Err(std::sync::TryLockError::Poisoned(error)) => panic!("{error}"),
        }
    }

    fn flush(&mut self) -> bool {
        if self.bytes.is_empty() {
            return true;
        }
        let mut shared = self.writer.lock().unwrap();
        Self::write_pending(&mut self.bytes, &mut shared)
    }

    fn write_pending(
        bytes: &mut Vec<u8>,
        SharedOutput { output, error, started }: &mut SharedOutput<'_, W>,
    ) -> bool {
        if error.is_none() {
            *error = output.write_all(bytes).err();
            // Let a downstream reader start while workers keep walking.
            if !*started && bytes.len() >= Self::FIRST_BYTES && error.is_none() {
                *started = true;
                *error = output.flush().err();
            }
        }
        bytes.clear();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_releases_one_complete_batch_before_the_steady_state_threshold() {
        let mut sink = BufWriter::with_capacity(65536, Vec::new());
        let writer = Mutex::new(SharedOutput::new(&mut sink));
        let mut first = PathOutput::new(&writer);
        let mut peer = PathOutput::new(&writer);
        let record = b"dir/embedded\nnewline\0";
        for chunk in [&mut first, &mut peer] {
            while chunk.bytes.len() < 4096 {
                chunk.bytes.extend_from_slice(record);
            }
            assert!(chunk.flush_when_ready());
        }
        assert!(first.bytes.is_empty());
        assert_eq!(*writer.lock().unwrap().output.get_ref(), peer.bytes);
        let expected = peer.bytes.repeat(2);
        drop((first, peer));
        assert!(writer.into_inner().unwrap().error.is_none());
        assert_eq!(sink.into_inner().unwrap(), expected);
    }

    #[test]
    fn output_propagates_first_batch_flush_failure() {
        struct Closed;
        impl Write for Closed {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                Ok(buf.len())
            }

            fn flush(&mut self) -> io::Result<()> {
                Err(io::ErrorKind::BrokenPipe.into())
            }
        }
        let mut sink = Closed;
        let writer = Mutex::new(SharedOutput::new(&mut sink));
        let mut chunk = PathOutput::new(&writer);
        chunk.bytes = b"dir/name\0".repeat(512);
        assert!(!chunk.flush_when_ready());
        drop(chunk);
        assert_eq!(writer.into_inner().unwrap().error.unwrap().kind(), io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn output_contention_defers_once_then_flushes_complete_records() {
        let mut output = Vec::new();
        let writer = Mutex::new(SharedOutput::new(&mut output));
        let mut chunk = PathOutput::new(&writer);
        let blocked = writer.lock().unwrap();
        let record = b"path with a newline\ninside\0";
        while chunk.bytes.len() < PathOutput::<Vec<u8>>::CHUNK_BYTES {
            chunk.bytes.extend_from_slice(record);
        }
        assert!(chunk.flush_when_ready());
        assert_eq!(chunk.threshold, PathOutput::<Vec<u8>>::MAX_PENDING_BYTES);
        assert!(blocked.output.is_empty());
        drop(blocked);

        while chunk.bytes.len() < chunk.threshold {
            chunk.bytes.extend_from_slice(record);
        }
        let expected = chunk.bytes.clone();
        assert!(chunk.flush_when_ready());
        assert!(chunk.bytes.is_empty());
        assert_eq!(chunk.threshold, PathOutput::<Vec<u8>>::CHUNK_BYTES);
        drop(chunk);
        assert_eq!(output, expected);
    }

    #[test]
    fn simple_search_parser_matches_clap_and_defers_conflicts() {
        for input in [
            vec![],
            vec!["-j1", "-u", "-t", "f", "-S", "+1b", "-e", "rs", "", "-0", "."],
            vec!["--threads=4", "-Hip", "--extension=.rs", "--and", "mod", ".", "src"],
            vec!["-F", "-0", "--", "-dash", "dir with spaces"],
            vec!["--has-results", "--no-ignore-vcs", "ready", "."],
        ] {
            let input = input.into_iter().map(OsString::from).collect::<Vec<_>>();
            let fast = parse_simple(&input).unwrap();
            let canonical =
                Args::try_parse_from(std::iter::once(OsString::from("fd")).chain(input)).unwrap();
            assert_eq!(format!("{fast:?}"), format!("{canonical:?}"));
        }
        for input in [
            vec!["-q", "-0"],
            vec!["--help"],
            vec!["--json"],
            vec!["--max-results", "5"],
            vec!["-F", "-g"],
            vec!["-j0"],
            vec!["-H", "-H"],
            vec!["--sort=true"],
        ] {
            let input = input.into_iter().map(OsString::from).collect::<Vec<_>>();
            assert!(parse_simple(&input).is_none(), "{input:?}");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn lean_streaming_uses_the_same_output_and_status() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("one.rs"), b"x").unwrap();
        std::fs::write(root.path().join("two.txt"), []).unwrap();
        std::fs::write(root.path().join(".hidden.rs"), b"xx").unwrap();
        std::fs::write(root.path().join(".fdignore"), b"two.txt\n").unwrap();
        for flags in [
            &["-j1", "-0", ""][..],
            &["-j4", "-0", "-u", "-t", "f", "-S", "+1b", "-e", "rs", ""][..],
            &["-j4", "-q", "one"][..],
            &["-j4", "-q", "missing"][..],
        ] {
            let mut args = flags.iter().map(OsString::from).collect::<Vec<_>>();
            args.push(root.path().as_os_str().into());
            let mut normal = Vec::new();
            let mut lean = Vec::new();
            let normal_status = run::<false>(parse_simple(&args).unwrap(), &mut normal, false);
            let lean_status = run::<true>(parse_simple(&args).unwrap(), &mut lean, false);
            assert_eq!(lean_status.unwrap(), normal_status.unwrap(), "{args:?}");
            let records = |bytes: &[u8]| {
                let mut records = bytes.split(|&byte| byte == 0).map(Vec::from).collect::<Vec<_>>();
                records.sort_unstable();
                records
            };
            assert_eq!(records(&lean), records(&normal), "{args:?}");
        }
        for flag in ["--sort", "--follow", "--json", "--help"] {
            assert!(try_simple_cli(std::iter::once(OsString::from(flag)), "fd").is_none());
        }
    }

    #[test]
    fn every_accepted_shortcut_matches_the_canonical_parser() {
        let tokens = [
            "-H",
            "--hidden",
            "--sort=",
            "--quiet",
            "-u",
            "-0",
            "-j2",
            "-j",
            "8",
            "--threads=1",
            "-d3",
            "--max-depth",
            "-S",
            "-1b",
            "+1b",
            "-t=f",
            "--type",
            "f",
            "-e",
            ".rs",
            "--extension=rs",
            "-g",
            "-F",
            "-i",
            "-s",
            "--and",
            "--",
            "-",
            "foo",
            "src",
            "",
            "--json",
            "--help",
            "--size=-2k",
        ];
        let mut state = 51u64;
        for round in 0..3000 {
            let input = (0..1 + round % 8)
                .map(|_| {
                    state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                    OsString::from(tokens[(state >> 32) as usize % tokens.len()])
                })
                .collect::<Vec<_>>();
            if let Some(fast) = parse_simple(&input) {
                let canonical = Args::try_parse_from(
                    std::iter::once(OsString::from("fd")).chain(input.iter().cloned()),
                )
                .unwrap_or_else(|error| panic!("shortcut accepted {input:?}: {error}"));
                assert_eq!(format!("{fast:?}"), format!("{canonical:?}"), "{input:?}");
            }
        }
    }
}
