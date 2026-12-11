use std::ffi::{OsStr, OsString};
use std::io::{self, BufWriter, IsTerminal, Read, Seek, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use base64::Engine as _;
use rayon::prelude::*;
use serde_json::{json, Value};

use super::args::{self, Action, Case, Config, Output};
use super::input;
use super::scan::{scan, MatchCase, Matcher, PatternOptions, Record, ScanOptions};
use super::walk::{type_definitions, walk, SearchFile, WalkOptions};
use super::Context;

const HELP: &str = include_str!("help.txt");

pub fn cli(args: impl IntoIterator<Item = OsString>, name: &str) -> ExitCode {
    let stdout = io::stdout();
    let terminal = stdout.is_terminal();
    let config = match args::parse(args) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("rg: {error}");
            return ExitCode::from(2);
        }
    };
    let mut out = BufWriter::with_capacity(64 * 1024, stdout.lock());
    match run(config, name, terminal, &mut out) {
        Ok(status) => match out.flush() {
            Ok(()) => ExitCode::from(status),
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::from(status),
            Err(error) => {
                eprintln!("rg: {error}");
                ExitCode::from(2)
            }
        },
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::from(1),
        Err(error) => {
            eprintln!("rg: {error}");
            ExitCode::from(2)
        }
    }
}

fn diagnostic(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn run(mut config: Config, name: &str, terminal: bool, out: &mut impl Write) -> io::Result<u8> {
    let start = Instant::now();
    match config.action {
        Action::Help => {
            writeln!(out, "Usage: {name} [OPTIONS] PATTERN [PATH ...]")?;
            writeln!(out, "       {name} --files [PATH ...]\n\n{HELP}")?;
            return Ok(0);
        }
        Action::Version => {
            writeln!(
                out,
                "Kujo native search {}\nreference: ripgrep 16.0.0",
                env!("CARGO_PKG_VERSION")
            )?;
            writeln!(
                out,
                "features:{}pcre2",
                if cfg!(feature = "search-pcre2") { '+' } else { '-' }
            )?;
            return Ok(0);
        }
        Action::PcreVersion => return pcre_version(out),
        _ => {}
    }
    for warning in &config.warnings {
        eprintln!("rg: {warning}");
    }
    if config.action == Action::Search && config.max_count == Some(0) {
        return Ok(1);
    }
    let sort_path = config.sort.as_ref().is_some_and(|(kind, _)| kind == "path");
    let reverse = config.sort.as_ref().is_some_and(|(kind, reverse)| kind == "path" && *reverse);
    let mut walk_options = WalkOptions {
        hidden: config.hidden,
        follow: config.follow,
        ignore_parent: !config.no_ignore_parent,
        ignore_dot: !config.no_ignore_dot,
        ignore_exclude: !config.no_ignore_exclude,
        ignore_global: !config.no_ignore_global,
        ignore_vcs: !config.no_ignore_vcs,
        ignore_explicit_files: !config.no_ignore_files,
        ignore_files_case_insensitive: config.ignore_files_case_insensitive,
        require_git: !config.no_require_git,
        globs: std::mem::take(&mut config.globs),
        type_changes: std::mem::take(&mut config.type_changes),
        ignore_files: std::mem::take(&mut config.ignore_files),
        one_file_system: config.one_file_system,
        max_depth: config.max_depth,
        max_filesize: config.max_filesize,
        sorted: sort_path && !reverse,
        skip_stdout: config.action != Action::Files,
        stdin: true,
        ..WalkOptions::default()
    };
    if config.action == Action::TypeList {
        for definition in type_definitions(&walk_options).map_err(diagnostic)? {
            writeln!(out, "{}: {}", definition.name(), definition.globs().join(", "))?;
        }
        return Ok(0);
    }
    let implicit_root = config.roots.is_empty();
    if implicit_root {
        let stdin = config.action != Action::Files && !config.stdin_consumed && stdin_input();
        config.roots.push(PathBuf::from(if stdin { "-" } else { "." }));
    }
    let many_inputs = config.roots.len() > 1 || config.roots[0].is_dir();
    let threads = config
        .threads
        .filter(|count| *count != 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, usize::from).min(12));
    walk_options.terse_io_errors = threads > 1 && !sort_path && many_inputs;
    let show_path = config
        .with_filename
        .unwrap_or(config.vimgrep || config.roots.len() > 1 || config.roots[0].is_dir());
    let lines = config.line_number.unwrap_or(
        config.column || config.vimgrep || terminal && config.roots[0].as_os_str() != "-",
    );
    let heading = show_path && config.with_heading.unwrap_or(terminal && !config.vimgrep);
    let matcher = Matcher::compile_with_engine(
        &config.patterns,
        &PatternOptions {
            fixed: config.fixed,
            case: match config.case {
                Case::Sensitive => MatchCase::Sensitive,
                Case::Insensitive => MatchCase::Insensitive,
                Case::Smart => MatchCase::Smart,
            },
            word: config.word,
            whole_line: config.whole_line,
            multiline: config.multiline,
            dotall: config.multiline_dotall,
            unicode: !config.no_unicode,
            crlf: config.crlf,
        },
        config.engine,
        if config.null_data { 0 } else { b'\n' },
    )
    .map_err(diagnostic)?;
    if let Some(encoding) = &config.encoding {
        let _ = input::reader(io::empty(), Some(encoding)).map_err(diagnostic)?;
    }
    let paths = walk(&config.roots, &walk_options).map_err(diagnostic)?;
    let mut result = Outcome::default();
    let paths = paths.filter_map(|file| match file {
        Ok(mut file) => {
            if implicit_root && !file.stdin {
                if let Ok(relative) = file.path.strip_prefix(".") {
                    file.path = relative.to_path_buf();
                }
            }
            Some(file)
        }
        Err(error) => {
            if !config.no_messages && !(error.ignore && config.no_ignore_messages) {
                eprintln!("rg: {error}");
            }
            result.error |= !error.ignore;
            None
        }
    });
    let mut paths: Box<dyn Iterator<Item = SearchFile>> = if reverse {
        let mut collected: Vec<_> = paths.collect();
        collected.sort_unstable_by(|left, right| left.path.cmp(&right.path));
        collected.reverse();
        Box::new(collected.into_iter())
    } else {
        Box::new(paths)
    };
    // Traversal errors are recorded outside the search workers. Keep this
    // independent of whether the consumer requests serial or parallel output.
    let color = match config.color.as_deref() {
        Some("always" | "ansi") => true,
        Some("never") => false,
        _ => {
            terminal
                && std::env::var_os("NO_COLOR").is_none()
                && std::env::var_os("TERM").as_deref() != Some(OsStr::new("dumb"))
        }
    };
    let format = Format { show_path, lines, heading, color };
    let pool = if threads > 1
        && !sort_path
        && !config.quiet
        && !config.line_buffered
        && config.action == Action::Search
        && !config.roots.iter().any(|path| path.as_os_str() == "-")
        && many_inputs
    {
        Some(
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads.min(rayon::max_num_threads()))
                .build()
                .map_err(|e| diagnostic(e.to_string()))?,
        )
    } else {
        None
    };

    let separator = if config.output != Output::Normal {
        None
    } else if heading {
        Some(&b""[..])
    } else if (config.before > 0 || config.after > 0) && !config.no_context_separator {
        Some(config.context_separator.as_deref().unwrap_or("--").as_bytes())
    } else {
        None
    };
    let mut totals = Outcome::default();
    if let Some(pool) = pool {
        loop {
            let batch: Vec<_> = paths.by_ref().take(pool.current_num_threads() * 2).collect();
            if batch.is_empty() {
                break;
            }
            // Delay writes until each worker has completed a file to avoid
            // mixing file records. Spools bound resident memory per worker.
            let results: Vec<_> = pool.install(|| {
                batch
                    .into_par_iter()
                    .map(|file| {
                        let mut spool = tempfile::spooled_tempfile(128 * 1024);
                        let outcome = search_file(&file, &config, format, &matcher, &mut spool);
                        (file, outcome, spool)
                    })
                    .collect()
            });
            for (file, outcome, mut spool) in results {
                let was_printed = totals.printed;
                if let Some(report) = integrate(&file, &config, outcome, &mut totals)? {
                    if report.printed {
                        if let Some(separator) = separator.filter(|_| was_printed) {
                            out.write_all(separator)?;
                            out.write_all(b"\n")?;
                        }
                        spool.rewind()?;
                        io::copy(&mut spool, out)?;
                    }
                }
            }
        }
    } else {
        for file in paths.by_ref() {
            if config.action == Action::Files {
                totals.found = true;
                if !config.quiet {
                    write_path(out, &file, &config)?;
                }
            } else {
                let mut writer = HeadedWriter::new(out, separator.filter(|_| totals.printed));
                let outcome = search_file(&file, &config, format, &matcher, &mut writer);
                integrate(&file, &config, outcome, &mut totals)?;
            }
            if config.quiet && !config.stats && config.output != Output::Json && totals.found {
                break;
            }
        }
    }
    drop(paths);
    totals.error |= result.error;
    if config.action == Action::Search && config.output == Output::Json {
        json_line(
            out,
            "summary",
            json!({"elapsed_total": duration(start.elapsed()), "stats": totals.stats.json()}),
        )?;
    } else if config.stats && config.action == Action::Search {
        totals.stats.print(out, start.elapsed())?;
    }
    Ok(if config.quiet && totals.found {
        0
    } else if totals.error {
        2
    } else if totals.found {
        0
    } else {
        1
    })
}

fn stdin_input() -> bool {
    if io::stdin().is_terminal() {
        return false;
    }
    #[cfg(unix)]
    {
        use rustix::fs::{fstat, FileType};
        fstat(io::stdin()).is_ok_and(|stat| {
            matches!(FileType::from_raw_mode(stat.st_mode), FileType::RegularFile | FileType::Fifo)
        })
    }
    #[cfg(not(unix))]
    {
        true
    }
}

#[derive(Clone, Copy)]
struct Format {
    show_path: bool,
    lines: bool,
    heading: bool,
    color: bool,
}

#[derive(Default)]
struct Outcome {
    error: bool,
    found: bool,
    printed: bool,
    stats: Stats,
}

fn integrate(
    file: &SearchFile,
    config: &Config,
    result: io::Result<Outcome>,
    totals: &mut Outcome,
) -> io::Result<Option<Outcome>> {
    match result {
        Ok(report) => {
            totals.found |= report.found;
            totals.printed |= report.printed;
            totals.stats.add(&report.stats);
            Ok(Some(report))
        }
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Err(error),
        Err(error) => {
            if !config.no_messages {
                eprintln!("rg: {}: {error}", file.path.display());
            }
            totals.error = true;
            Ok(None)
        }
    }
}

fn search_file(
    file: &SearchFile,
    config: &Config,
    format: Format,
    matcher: &Matcher,
    out: &mut impl Write,
) -> io::Result<Outcome> {
    let start = Instant::now();
    let source: Box<dyn Read> = if file.stdin {
        Box::new(io::stdin().lock())
    } else {
        Box::new(crate::path_security::open_regular_file(&file.path)?.0)
    };
    let reader = input::reader(source, config.encoding.as_deref()).map_err(diagnostic)?;
    let terminator = if config.null_data { 0 } else { b'\n' };
    let binary = !config.text && !config.null_data;
    let convert_binary = binary && (file.explicit || config.binary);
    let binary_offset = std::cell::Cell::new(None);
    let counts_only = !matches!(config.output, Output::Normal | Output::Json);
    let existence_only = config.quiet && !config.stats && config.output != Output::Json
        || matches!(config.output, Output::FilesWithMatches | Output::FilesWithoutMatch);
    let options = ScanOptions {
        invert: config.invert,
        terminator,
        crlf: config.crlf,
        skip_binary: binary && !convert_binary,
        skip_unmatched_records: config.before == 0 && config.after == 0,
        max_matches: if counts_only { config.max_count.map(|count| count as u64) } else { None },
        ..ScanOptions::default()
    };
    let mut printer = Printer {
        out: Counter { out, bytes: 0 },
        file,
        config,
        format,
        matcher,
        options: &options,
        last_line: None,
    };
    let mut context = Context::new(config.before, config.after, config.max_count.map(|n| n as u64))
        .classify_trailing_matches();
    let mut matched_lines = 0;
    let mut matches = 0;
    let mut matched_records = 0;
    let mut last_match_end = 0;
    let scanned = scan(
        input::BinaryReader::new(reader, convert_binary, &binary_offset),
        matcher,
        &options,
        |record| {
            use std::ops::ControlFlow::{Break, Continue};
            let record = strip_terminal_empty_match(record, terminator);
            let binary_summary = config.output == Output::Normal && binary_offset.get().is_some();
            if (existence_only || binary_summary) && record.selected {
                matched_lines = 1;
                matches = record.matches.len() as u64;
                return Ok(Break(()));
            }
            if existence_only || binary_summary || counts_only {
                return Ok(Continue(()));
            }
            context.push(record, |filtered| {
                if filtered.selected {
                    matched_lines += record_lines(filtered.bytes, terminator);
                    matches += filtered.matches.len() as u64;
                    matched_records += 1;
                    last_match_end = filtered.offset + filtered.bytes.len() as u64;
                }
                if !config.quiet {
                    printer.record(filtered)?;
                }
                Ok(Continue(()))
            })
        },
    )?;
    if counts_only && !existence_only {
        matched_lines = scanned.matched_lines;
        matches = scanned.matches;
    }
    let binary_offset = binary_offset.get();
    let mut found = matched_lines != 0;
    if config.output == Output::FilesWithoutMatch {
        found = !found;
    }
    if !config.quiet {
        let out = &mut printer.out;
        match config.output {
            Output::Normal if found && binary_offset.is_some() => {
                if format.show_path {
                    out.write_all(&path_bytes(file, config))?;
                    out.write_all(if config.null { b"\0" } else { b":" })?;
                }
                writeln!(
                    out,
                    "binary file matches (found \"\\0\" byte around offset {})",
                    binary_offset.unwrap_or_default()
                )?;
            }
            Output::Count | Output::CountMatches if found => {
                if format.show_path {
                    out.write_all(&path_bytes(file, config))?;
                    out.write_all(if config.null { b"\0" } else { b":" })?;
                }
                let count = if config.output == Output::CountMatches && !config.invert {
                    matches
                } else {
                    matched_lines
                };
                writeln!(out, "{count}")?;
            }
            Output::FilesWithMatches | Output::FilesWithoutMatch if found => {
                write_path(out, file, config)?
            }
            _ => {}
        }
    }
    let stats = Stats {
        elapsed: start.elapsed(),
        searches: 1,
        searches_with_match: u64::from(matched_lines > 0),
        bytes_searched: if config.max_count.is_some_and(|limit| matched_records >= limit) {
            last_match_end
        } else {
            scanned.bytes
        },
        bytes_printed: printer.out.bytes,
        matched_lines,
        matches,
    };
    if config.output == Output::Json && matched_lines > 0 && !config.quiet {
        json_line(
            &mut printer.out,
            "end",
            json!({
                "path": arbitrary(&path_bytes(file, config)),
                "binary_offset": binary_offset.or(scanned.binary_offset),
                "stats": stats.json(),
            }),
        )?;
    }
    Ok(Outcome { found, printed: printer.out.bytes != 0, stats, ..Outcome::default() })
}

#[derive(Default)]
struct Stats {
    elapsed: Duration,
    searches: u64,
    searches_with_match: u64,
    bytes_searched: u64,
    bytes_printed: u64,
    matched_lines: u64,
    matches: u64,
}

impl Stats {
    fn add(&mut self, other: &Self) {
        self.elapsed += other.elapsed;
        self.searches += other.searches;
        self.searches_with_match += other.searches_with_match;
        self.bytes_searched += other.bytes_searched;
        self.bytes_printed += other.bytes_printed;
        self.matched_lines += other.matched_lines;
        self.matches += other.matches;
    }

    fn json(&self) -> Value {
        json!({
            "elapsed": duration(self.elapsed),
            "searches": self.searches,
            "searches_with_match": self.searches_with_match,
            "bytes_searched": self.bytes_searched,
            "bytes_printed": self.bytes_printed,
            "matched_lines": self.matched_lines,
            "matches": self.matches,
        })
    }

    fn print(&self, out: &mut impl Write, elapsed: Duration) -> io::Result<()> {
        writeln!(out, "\n{} matches", self.matches)?;
        writeln!(out, "{} matched lines", self.matched_lines)?;
        writeln!(out, "{} files contained matches", self.searches_with_match)?;
        writeln!(out, "{} files searched", self.searches)?;
        writeln!(out, "{} bytes printed", self.bytes_printed)?;
        writeln!(out, "{} bytes searched", self.bytes_searched)?;
        writeln!(out, "{:.6} seconds spent searching", self.elapsed.as_secs_f64())?;
        writeln!(out, "{:.6} seconds total", elapsed.as_secs_f64())
    }
}

fn duration(elapsed: Duration) -> Value {
    json!({
        "secs": elapsed.as_secs(), "nanos": elapsed.subsec_nanos(),
        "human": format!("{:.6}s", elapsed.as_secs_f64()),
    })
}

fn json_line(out: &mut impl Write, kind: &str, data: Value) -> io::Result<()> {
    serde_json::to_writer(&mut *out, &json!({"type": kind, "data": data}))?;
    out.write_all(b"\n")
}

fn arbitrary(bytes: &[u8]) -> Value {
    match std::str::from_utf8(bytes) {
        Ok(text) => json!({"text": text}),
        Err(_) => json!({"bytes": base64::engine::general_purpose::STANDARD.encode(bytes)}),
    }
}

fn os_bytes(value: &OsStr) -> std::borrow::Cow<'_, [u8]> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        std::borrow::Cow::Borrowed(value.as_bytes())
    }
    #[cfg(not(unix))]
    {
        match value.to_string_lossy() {
            std::borrow::Cow::Borrowed(text) => std::borrow::Cow::Borrowed(text.as_bytes()),
            std::borrow::Cow::Owned(text) => std::borrow::Cow::Owned(text.into_bytes()),
        }
    }
}

fn path_bytes(file: &SearchFile, config: &Config) -> Vec<u8> {
    if file.stdin {
        return b"<stdin>".to_vec();
    }
    let path = os_bytes(file.path.as_os_str());
    let separator = std::path::MAIN_SEPARATOR as u8;
    match config.path_separator {
        Some(replacement) => {
            path.iter().map(|c| if *c == separator { replacement } else { *c }).collect()
        }
        None => path.into_owned(),
    }
}

fn write_path(out: &mut impl Write, file: &SearchFile, config: &Config) -> io::Result<()> {
    out.write_all(&path_bytes(file, config))?;
    out.write_all(if config.null { b"\0" } else { b"\n" })
}

fn strip_terminal_empty_match(record: Record<'_>, terminator: u8) -> Record<'_> {
    if !record.bytes.ends_with(&[terminator])
        && record.matches.last().is_some_and(|span| span.start == record.bytes.len())
    {
        Record { matches: &record.matches[..record.matches.len() - 1], ..record }
    } else {
        record
    }
}

fn record_lines(bytes: &[u8], terminator: u8) -> u64 {
    memchr::memchr_iter(terminator, bytes).count() as u64
        + u64::from(!bytes.ends_with(&[terminator]))
}

struct Counter<'a, W> {
    out: &'a mut W,
    bytes: u64,
}
impl<W: Write> Write for Counter<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let n = self.out.write(bytes)?;
        self.bytes += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

struct HeadedWriter<'a, W> {
    out: &'a mut W,
    separator: Option<&'a [u8]>,
}
impl<'a, W> HeadedWriter<'a, W> {
    fn new(out: &'a mut W, separator: Option<&'a [u8]>) -> Self {
        Self { out, separator }
    }
}
impl<W: Write> Write for HeadedWriter<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if !bytes.is_empty() {
            if let Some(separator) = self.separator.take() {
                self.out.write_all(separator)?;
                self.out.write_all(b"\n")?;
            }
        }
        self.out.write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

struct Printer<'a, 'w, W> {
    out: Counter<'w, W>,
    file: &'a SearchFile,
    config: &'a Config,
    format: Format,
    matcher: &'a Matcher,
    options: &'a ScanOptions,
    last_line: Option<u64>,
}

impl<W: Write> Printer<'_, '_, W> {
    fn record(&mut self, record: Record<'_>) -> io::Result<()> {
        if self.config.output == Output::Json {
            return self.json_record(record);
        }
        let only = self.config.only_matching
            && !self.config.invert
            && record.selected
            && !record.matches.is_empty();
        if self.last_line.is_none() && self.format.heading {
            styled(
                &mut self.out,
                self.format.color,
                b"\x1b[35m",
                &path_bytes(self.file, self.config),
            )?;
            self.out.write_all(if self.config.null { b"\0" } else { b"\n" })?;
        }
        if (self.config.before > 0 || self.config.after > 0)
            && !self.config.no_context_separator
            && self.last_line.is_some_and(|last| record.line > last + 1)
        {
            let separator = self.config.context_separator.as_deref().unwrap_or("--");
            self.out.write_all(separator.as_bytes())?;
            self.out.write_all(&[self.options.terminator])?;
        }
        let terminator = [self.options.terminator];
        let bytes = record.bytes.strip_suffix(&terminator).unwrap_or(record.bytes);
        if !only
            && !self.config.vimgrep
            && record.selected
            && self.config.replace.is_some()
            && record
                .matches
                .iter()
                .any(|span| record.bytes[span.clone()].contains(&self.options.terminator))
        {
            self.prefix(true, record.line, record.matches[0].start as u64 + 1, record.offset)?;
            let end = record.matches.last().map_or(bytes.len(), |span| bytes.len().max(span.end));
            let expanded = self.replaced(&record.bytes[..end], record.matches);
            self.out.write_all(&expanded)?;
            self.out.write_all(&terminator)?;
        } else if only || self.config.vimgrep && record.selected && !record.matches.is_empty() {
            for span in record.matches {
                let preceding = &bytes[..span.start.min(bytes.len())];
                let offset = record.offset + span.start as u64;
                let line = record.line
                    + memchr::memchr_iter(self.options.terminator, preceding).count() as u64;
                let column = preceding.len()
                    - memchr::memrchr(self.options.terminator, preceding).map_or(0, |i| i + 1)
                    + 1;
                self.prefix(true, line, column as u64, if only { offset } else { record.offset })?;
                if !only {
                    if self.config.replace.is_some() {
                        let replacement = self.replaced(
                            &record.bytes[..bytes.len().max(span.end)],
                            std::slice::from_ref(span),
                        );
                        self.out.write_all(&replacement)?;
                    } else {
                        self.out.write_all(bytes)?;
                    }
                } else {
                    let expanded;
                    let matched = if let Some(replacement) = &self.config.replace {
                        expanded = self.matcher.replace(
                            &record.bytes[..bytes.len().max(span.end)],
                            span.start,
                            replacement.as_bytes(),
                        );
                        expanded.as_slice()
                    } else {
                        &record.bytes[span.clone()]
                    };
                    styled(&mut self.out, self.format.color, b"\x1b[1m\x1b[31m", matched)?;
                    if matched.ends_with(&terminator) {
                        continue;
                    }
                }
                self.out.write_all(&terminator)?;
            }
        } else {
            let mut byte_offset = record.offset;
            for (index, part) in bytes
                .split_inclusive(|byte| *byte == self.options.terminator)
                .chain(bytes.is_empty().then_some(bytes))
                .enumerate()
            {
                let start = (byte_offset - record.offset) as usize;
                let part = part.strip_suffix(&terminator).unwrap_or(part);
                let column = record
                    .matches
                    .iter()
                    .find(|span| span.end > start || span.start >= start)
                    .map_or(1, |span| span.start.saturating_sub(start) + 1);
                self.prefix(
                    record.selected,
                    record.line + index as u64,
                    column as u64,
                    byte_offset,
                )?;
                if let Some(replacement) = self.config.replace.as_ref().filter(|_| record.selected)
                {
                    let mut cursor = start;
                    let end = start + part.len();
                    for span in
                        record.matches.iter().filter(|span| span.start >= start && span.end <= end)
                    {
                        self.out.write_all(&bytes[cursor..span.start])?;
                        self.out.write_all(&self.matcher.replace(
                            bytes,
                            span.start,
                            replacement.as_bytes(),
                        ))?;
                        cursor = span.end;
                    }
                    self.out.write_all(&bytes[cursor..end])?;
                } else if self.format.color && record.selected {
                    let end = start + part.len();
                    let mut cursor = start;
                    for span in
                        record.matches.iter().filter(|span| span.start < end && span.end > start)
                    {
                        let match_start = span.start.max(start);
                        let match_end = span.end.min(end);
                        self.out.write_all(&bytes[cursor..match_start])?;
                        styled(
                            &mut self.out,
                            true,
                            b"\x1b[1m\x1b[31m",
                            &bytes[match_start..match_end],
                        )?;
                        cursor = match_end;
                    }
                    self.out.write_all(&bytes[cursor..end])?;
                } else {
                    self.out.write_all(part)?;
                }
                self.out.write_all(&terminator)?;
                byte_offset += part.len() as u64 + 1;
            }
        }
        self.last_line =
            Some(record.line + record_lines(record.bytes, self.options.terminator) - 1);
        if self.config.line_buffered {
            self.out.flush()?;
        }
        Ok(())
    }

    fn replaced(&self, bytes: &[u8], spans: &[std::ops::Range<usize>]) -> Vec<u8> {
        let mut expanded = Vec::new();
        let mut cursor = 0;
        if let Some(replacement) = &self.config.replace {
            for span in spans {
                expanded.extend_from_slice(&bytes[cursor..span.start]);
                expanded.extend(self.matcher.replace(bytes, span.start, replacement.as_bytes()));
                cursor = span.end;
            }
        }
        expanded.extend_from_slice(&bytes[cursor..]);
        expanded
    }

    fn prefix(&mut self, selected: bool, line: u64, column: u64, offset: u64) -> io::Result<()> {
        let delimiter = if selected { b":" } else { b"-" };
        if self.format.show_path && !self.format.heading {
            styled(
                &mut self.out,
                self.format.color,
                b"\x1b[35m",
                &path_bytes(self.file, self.config),
            )?;
            self.out.write_all(if self.config.null { b"\0" } else { delimiter })?;
        }
        if self.format.lines {
            if self.format.color {
                write!(self.out, "\x1b[0m\x1b[32m{line}\x1b[0m")?;
            } else {
                write!(self.out, "{line}")?;
            }
            self.out.write_all(delimiter)?;
        }
        if self.config.column && selected {
            if self.format.color {
                write!(self.out, "\x1b[0m{column}\x1b[0m")?;
            } else {
                write!(self.out, "{column}")?;
            }
            self.out.write_all(delimiter)?;
        }
        if self.config.byte_offset {
            write!(self.out, "{offset}")?;
            self.out.write_all(delimiter)?;
        }
        Ok(())
    }

    fn json_record(&mut self, record: Record<'_>) -> io::Result<()> {
        let path = arbitrary(&path_bytes(self.file, self.config));
        if self.last_line.is_none() {
            json_line(&mut self.out, "begin", json!({"path": path}))?;
        }
        let submatches: Vec<_> = record
            .matches
            .iter()
            .map(|span| {
                json!({
                    "match": arbitrary(&record.bytes[span.clone()]),
                    "start": span.start,
                    "end": span.end,
                })
            })
            .collect();
        let kind = if record.selected { "match" } else { "context" };
        json_line(
            &mut self.out,
            kind,
            json!({
                "path": path,
                "lines": arbitrary(record.bytes),
                "line_number": self.config.line_number.unwrap_or(true).then_some(record.line),
                "absolute_offset": record.offset,
                "submatches": submatches,
            }),
        )?;
        self.last_line = Some(record.line);
        if self.config.line_buffered {
            self.out.flush()?;
        }
        Ok(())
    }
}

fn styled(out: &mut impl Write, color: bool, style: &[u8], bytes: &[u8]) -> io::Result<()> {
    if color && !bytes.is_empty() {
        out.write_all(b"\x1b[0m")?;
        out.write_all(style)?;
        out.write_all(bytes)?;
        out.write_all(b"\x1b[0m")
    } else {
        out.write_all(bytes)
    }
}

#[cfg(feature = "search-pcre2")]
fn pcre_version(out: &mut impl Write) -> io::Result<u8> {
    let (major, minor) = pcre2::version();
    writeln!(
        out,
        "PCRE2 {major}.{minor} is available (JIT is {})",
        if pcre2::is_jit_available() { "available" } else { "unavailable" }
    )?;
    Ok(0)
}

#[cfg(not(feature = "search-pcre2"))]
fn pcre_version(_: &mut impl Write) -> io::Result<u8> {
    Err(diagnostic("PCRE2 is unavailable in this build (enable search-pcre2)"))
}
