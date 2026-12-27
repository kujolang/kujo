use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::fs::{File, Metadata};
use std::io::{self, BufWriter, IsTerminal, Seek, Write};
use std::ops::Range;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Mutex,
};
use std::time::{Duration, Instant, SystemTime};

use base64::Engine as _;
use bstr::ByteSlice;
use ignore::WalkState;
use serde_json::{json, Value};

use super::args::{self, Action, BufferMode, Case, Config, Output, SortKey};
use super::input;
use super::scan::{
    scan, scan_count, scan_literal_existence, scan_literal_runs, scan_numbered_selection,
    scan_selection, LiteralSelection, MatchCase, Matcher, PatternOptions, Record, RegexLimits,
    ScanOptions, ScanStats,
};
use super::walk::{
    type_definitions, walk_parallel, walk_with_preview, SearchFile, TreeTask, WalkDiagnostic,
    WalkOptions,
};
use super::Context;
use super::{
    generate,
    presentation::{self, Hyperlink},
};

#[cfg(all(target_os = "linux", feature = "search-worker-eof"))]
#[path = "worker_eof.rs"]
mod worker_eof;

const OUTPUT_BUFFER_CAPACITY: usize = 64 * 1024;
const PREFIXED_FILE_BUFFER_CAPACITY: usize = 256 * 1024;
const HELP: &str = include_str!("help.txt");
const PARALLEL_OUTPUT_MEMORY: usize = 16 * 1024 * 1024;
const MAX_IN_MEMORY_FILE_OUTPUT: usize = 4 * 1024 * 1024;
const TREE_OUTPUT_BATCH: usize = 16 * 1024;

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
    config.diagnostics.enable();
    let mut regular = false;
    let capacity = output_capacity(&config, terminal, || {
        regular = stdout_is_regular(&stdout);
        regular
    });
    let mut out = BufWriter::with_capacity(capacity, SearchStdout { stdout, regular });
    let result = run(for_sink(config, out.get_ref()), name, terminal, &mut out);
    if let Some(status) = input::termination_status() {
        return ExitCode::from(status);
    }
    match result {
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

fn output_capacity(config: &Config, terminal: bool, is_regular: impl FnOnce() -> bool) -> usize {
    if line_buffered(config, terminal) {
        0
    } else if config.output == Output::Normal && is_regular() {
        // Ordinary redirected output can bypass stdout's inner line buffer.
        // Pipes retain their usual flush and broken-pipe boundaries.
        if config.line_number == Some(true) || config.byte_offset {
            PREFIXED_FILE_BUFFER_CAPACITY
        } else {
            OUTPUT_BUFFER_CAPACITY
        }
    } else {
        OUTPUT_BUFFER_CAPACITY
    }
}

fn stdout_is_regular(stdout: &io::Stdout) -> bool {
    #[cfg(unix)]
    {
        use rustix::fs::{fstat, FileType};

        fstat(stdout)
            .is_ok_and(|stat| FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile)
    }
    #[cfg(not(unix))]
    {
        let _ = stdout;
        false
    }
}

// The bulk buffer can join short records without asking Stdout about
// vectored writes. Stdout locks even when asked about its capabilities.
struct SearchStdout {
    stdout: io::Stdout,
    regular: bool,
}

#[cfg(unix)]
struct StdoutFd<'a>(&'a io::Stdout);

#[cfg(unix)]
impl Write for StdoutFd<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        rustix::io::write(self.0, bytes).map_err(io::Error::from)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Write for SearchStdout {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        #[cfg(unix)]
        if self.regular {
            // This stream is owned by the outer bulk buffer and the CLI
            // serializes its writes. Skip Stdout's inner line buffer.
            return StdoutFd(&self.stdout).write(bytes);
        }
        self.stdout.write(bytes)
    }

    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        #[cfg(unix)]
        if self.regular {
            return StdoutFd(&self.stdout).write_all(bytes);
        }
        self.stdout.write_all(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.regular {
            Ok(())
        } else {
            self.stdout.flush()
        }
    }
}

fn diagnostic(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn line_buffered(config: &Config, terminal: bool) -> bool {
    match config.buffer {
        BufferMode::Auto => terminal,
        BufferMode::Line => true,
        BufferMode::Block => false,
    }
}

fn default_worker_count() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from).min(12)
}

// Short-circuit listings and compressed trees trade one worker for
// lower launch, synchronization and buffer costs on Linux.
// Only tune automatic parallelism. Explicit -j and smaller pools are intact.
fn tree_workers(config: &Config, available: usize) -> usize {
    if cfg!(target_os = "linux")
        && config.threads.unwrap_or(0) == 0
        && available >= 4
        && (config.search_zip
            || matches!(config.output, Output::FilesWithMatches | Output::FilesWithoutMatch))
    {
        available - 1
    } else {
        available
    }
}

fn run(
    mut config: Config,
    name: &str,
    terminal: bool,
    out: &mut (impl RecordWrite + Send),
) -> io::Result<u8> {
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
        Action::Generate(kind) => {
            generate::write(kind, name, out)?;
            return Ok(0);
        }
        _ => {}
    }
    for warning in &config.warnings {
        eprintln!("rg: {warning}");
    }
    if config.action == Action::Search && config.max_count == Some(0) {
        return Ok(1);
    }
    if let Some((key, _)) = config.sort {
        check_sort_supported(key)?;
    }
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
        sorted: config.sort == Some((SortKey::Path, false)),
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
    let single_root_type = match config.roots.as_slice() {
        [path] if path.as_os_str() != "-" => path.metadata().ok().map(|meta| meta.file_type()),
        _ => None,
    };
    let many_inputs = config.roots.len() > 1 || single_root_type.is_some_and(|kind| kind.is_dir());
    let requested_threads = config.threads.filter(|count| *count != 0);
    let debug = log::log_enabled!(log::Level::Debug);
    // Default listings use the serial walker. Only an I/O diagnostic needs
    // the default worker count to select the upstream error presentation.
    let deferred_listing_workers =
        config.action == Action::Files && requested_threads.is_none() && !debug;
    let threads = requested_threads.unwrap_or_else(|| {
        if !deferred_listing_workers && (many_inputs || debug) {
            default_worker_count()
        } else {
            1
        }
    });
    walk_options.terse_io_errors = threads > 1 && config.sort.is_none() && many_inputs;
    let show_path = config.with_filename.unwrap_or(config.vimgrep || many_inputs);
    let lines = config.line_number.unwrap_or(
        config.column || config.vimgrep || terminal && config.roots[0].as_os_str() != "-",
    );
    let heading = show_path && config.with_heading.unwrap_or(terminal && !config.vimgrep);
    let matcher = Matcher::compile_with_limits(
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
        RegexLimits { compiled: config.regex_size_limit, dfa: config.dfa_size_limit },
    )
    .map_err(diagnostic)?;
    if let Some(encoding) = &config.encoding {
        let _ = input::reader(io::empty(), Some(encoding)).map_err(diagnostic)?;
    }
    // On platforms where upstream automatically maps a few ordinary files,
    // JSON exposes embedded NUL bytes and their original line offsets. Preserve
    // that layout with safe buffered reads, keeping the decoder for BOM input.
    let encoding = config.encoding.as_deref();
    let preserve_binary_layout = !cfg!(target_os = "macos")
        && config.output == Output::Json
        && !config.no_mmap
        && !config.text
        && !config.null_data
        && matches!(encoding, None | Some("auto" | "none"))
        && config.roots.len() <= 10
        && config.roots.iter().all(|path| path.is_file());
    // Full record output from compressed inputs can use the same workers
    // as ordinary files. Search modes that stop consuming helpers early
    // retain their existing execution path.
    let direct_inputs = config.preprocessor.is_none()
        && (!config.search_zip
            || config.output == Output::Normal
                && config.max_count.is_none()
                && !config.stop_on_nonmatch
                && !config.binary);
    let inputs = input::SearchInputs::new(
        config.preprocessor.take(),
        &config.pre_globs,
        config.search_zip,
        preserve_binary_layout,
        encoding != Some("none"),
        config.max_bytes,
    )?;
    let color = match config.color.as_deref() {
        Some("always" | "ansi") => true,
        Some("never") => false,
        _ => {
            terminal
                && std::env::var_os("NO_COLOR").is_none()
                && std::env::var_os("TERM").as_deref() != Some(OsStr::new("dumb"))
        }
    };
    if color {
        config.hyperlink.configure(config.hostname_bin.as_deref());
    }
    log::trace!("effective configuration: {config:?}");
    let format = Format {
        show_path,
        lines,
        heading,
        color,
        line_buffered: line_buffered(&config, terminal),
    };
    let search = SearchPlan::new(&config, &inputs, format, &matcher, direct_inputs);
    let independent_records = config.output == Output::Normal
        && !format.heading
        && config.before == 0
        && config.after == 0;
    let parallel_listing =
        config.action == Action::Files && config.threads.is_some_and(|requested| requested > 1);
    if (2..=12).contains(&threads)
        && config.roots.len() == 1
        && many_inputs
        && config.sort.is_none()
        && !config.quiet
        && !config.stats
        && !format.line_buffered
        && (parallel_listing
            || (direct_inputs
                && config.action == Action::Search
                && (independent_records
                    || matches!(
                        config.output,
                        Output::FilesWithMatches
                            | Output::FilesWithoutMatch
                            | Output::Count
                            | Output::CountMatches
                    ))))
    {
        let threads = tree_workers(&config, threads).min(rayon::max_num_threads());
        log::debug!("searching {:?} with {threads} worker(s)", config.roots);
        #[cfg(target_os = "linux")]
        let mut search = search;
        #[cfg(target_os = "linux")]
        {
            search.cache = super::miss_cache::MissCache::open(&config, direct_inputs);
            if let Some(cache) = &mut search.cache {
                if !implicit_root && !stdout_is_regular(&io::stdout()) {
                    match std::env::var_os("KUJO_GREP_WATCH").as_deref().and_then(OsStr::to_str) {
                        Some("serve") => {
                            search.watch = Some(super::watch::Watch::start(
                                &config,
                                &walk_options,
                                &cache.dir,
                            )?);
                        }
                        Some("use") => {
                            search.candidates =
                                super::watch::candidates(&config, &walk_options, &cache.dir);
                        }
                        _ => {}
                    }
                }
                if search.watch.is_none() && search.candidates.is_none() {
                    let _ = cache.load();
                }
            }
        }
        let totals =
            search_parallel_tree(&config, &walk_options, &search, threads, implicit_root, out)?;
        #[cfg(target_os = "linux")]
        if !totals.error && input::termination_status().is_none() {
            if let Some(watch) = search.watch {
                out.flush()?;
                watch.serve()?;
            } else if let Some(cache) = search.cache {
                let _ = cache.publish();
            }
        }
        return finish_run(&config, totals, start, out);
    }

    log::debug!("searching {:?} with {threads} worker(s)", config.roots);
    #[cfg(target_os = "linux")]
    if let [root] = config.roots.as_slice() {
        if threads == 1
            && single_root_type.is_some_and(|kind| kind.is_dir())
            && search.directory_reader(&walk_options)
        {
            let mut file = SearchFile { path: root.clone(), explicit: false, stdin: false };
            let mut totals = Outcome::default();
            super::raw_walk::visit(&mut file, &walk_options, |entry| {
                match entry {
                    Ok((file, opened)) => {
                        let outcome =
                            opened.and_then(|input| search.scan_open_file(file, input, out));
                        if input::termination_status().is_some() {
                            return Ok(std::ops::ControlFlow::Break(()));
                        }
                        integrate(file, &config, outcome, &mut totals)?;
                    }
                    Err(error) => record_walk_error(&config, error, &mut totals),
                }
                Ok(std::ops::ControlFlow::Continue(()))
            })?;
            return finish_run(&config, totals, start, out);
        }
    }

    let default_parallel_diagnostics =
        deferred_listing_workers && many_inputs && config.sort.is_none();
    let terse = walk_options.terse_io_errors;
    let detected_terse = std::cell::OnceCell::new();
    let paths = walk_with_preview(
        &config.roots,
        &walk_options,
        !config.quiet,
        single_root_type,
        move || {
            *detected_terse
                .get_or_init(|| terse || default_parallel_diagnostics && default_worker_count() > 1)
        },
    )
    .map_err(diagnostic)?;
    let mut result = Outcome::default();
    let paths = paths.filter_map(|file| match file {
        Ok(mut file) => {
            normalize_implicit_path(&mut file, implicit_root);
            Some(file)
        }
        Err(error) => {
            record_walk_error(&config, error, &mut result);
            None
        }
    });
    let mut paths = order_paths(paths, config.sort);
    // Traversal errors are recorded outside the search workers. Keep this
    // independent of whether the consumer requests serial or parallel output.
    let pool = if threads > 1
        && config.sort.is_none()
        && !config.quiet
        && !format.line_buffered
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
        Some(config.context_separator.as_deref().unwrap_or(b"--"))
    } else {
        None
    };
    let mut totals = Outcome::default();
    if let Some(pool) = pool {
        while input::termination_status().is_none() {
            let batch: Vec<_> = paths.by_ref().take(pool.current_num_threads() * 2).collect();
            if batch.is_empty() {
                break;
            }
            // Keep a bounded amount of completed output in memory. Large
            // results can still spill without mixing or losing file records.
            let memory_limit = spool_memory_limit(batch.len());
            pool.in_place_scope_fifo(|scope| -> io::Result<()> {
                let mut results = Vec::with_capacity(batch.len());
                for file in batch {
                    // Each result has its own one-item channel. Workers can
                    // finish out of order without waiting on the output writer.
                    let (sender, receiver) = mpsc::sync_channel(1);
                    results.push(receiver);
                    let search = &search;
                    scope.spawn_fifo(move |_| {
                        if input::termination_status().is_some() {
                            return;
                        }
                        let mut spool = FileOutput::new(memory_limit);
                        let outcome = search.file(&file, &mut spool).and_then(|report| {
                            spool.flush()?;
                            Ok(report)
                        });
                        let _ = sender.send((file, outcome, spool));
                    });
                }
                for receiver in results {
                    if input::termination_status().is_some() {
                        break;
                    }
                    let (file, outcome, spool) = match receiver.recv() {
                        Ok(result) => result,
                        Err(_) if input::termination_status().is_some() => break,
                        Err(_) => {
                            return Err(io::Error::other("search worker did not return a result"))
                        }
                    };
                    if input::termination_status().is_some() {
                        break;
                    }
                    let was_printed = totals.printed;
                    if let Some(report) = integrate(&file, &config, outcome, &mut totals)? {
                        if report.printed {
                            if let Some(separator) = separator.filter(|_| was_printed) {
                                out.write_all(separator)?;
                                out.write_all(b"\n")?;
                            }
                            spool.drain(out)?;
                        }
                    }
                }
                Ok(())
            })?;
        }
    } else {
        while input::termination_status().is_none() {
            let Some(file) = paths.next() else {
                break;
            };
            if config.action == Action::Files {
                totals.found = true;
                if !config.quiet {
                    write_path(out, &file, &config, format.color)?;
                }
            } else {
                let mut writer = HeadedWriter::new(out, separator.filter(|_| totals.printed));
                let outcome = search.file(&file, &mut writer);
                if input::termination_status().is_some() {
                    break;
                }
                integrate(&file, &config, outcome, &mut totals)?;
            }
            if config.quiet && !config.stats && config.output != Output::Json && totals.found {
                break;
            }
        }
    }
    drop(paths);
    totals.error |= result.error;
    finish_run(&config, totals, start, out)
}

fn normalize_implicit_path(file: &mut SearchFile, implicit_root: bool) {
    if implicit_root && !file.stdin {
        if let Ok(relative) = file.path.strip_prefix(".") {
            file.path = relative.to_path_buf();
        }
    }
}

fn record_walk_error(config: &Config, error: WalkDiagnostic, totals: &mut Outcome) {
    if !config.no_messages && !(error.ignore && config.no_ignore_messages) {
        eprintln!("rg: {error}");
    }
    totals.error |= !error.ignore;
}

#[derive(Default)]
struct TreeOutput {
    bytes: Vec<u8>,
    found: bool,
    error: bool,
}

// The traversal workers publish complete batches or file spools. Only
// publication takes the sink lock, and the first write failure stops the walk.
struct TreeSink<W> {
    state: Mutex<TreeSinkState<W>>,
    stopped: AtomicBool,
}

struct TreeSinkState<W> {
    out: W,
    totals: Outcome,
    write_error: Option<io::Error>,
}

impl<W: Write> TreeSink<W> {
    fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Relaxed) || input::termination_status().is_some()
    }

    fn publish(&self, write: impl FnOnce(&mut TreeSinkState<W>) -> io::Result<()>) -> WalkState {
        if self.is_stopped() {
            return WalkState::Quit;
        }
        let Ok(mut state) = self.state.lock() else {
            self.stopped.store(true, Ordering::Relaxed);
            return WalkState::Quit;
        };
        if self.is_stopped() {
            return WalkState::Quit;
        }
        if let Err(error) = write(&mut state) {
            state.write_error = Some(error);
            self.stopped.store(true, Ordering::Relaxed);
            return WalkState::Quit;
        }
        WalkState::Continue
    }
}

impl TreeOutput {
    fn write_into(&self, sink: &mut TreeSinkState<impl Write>) -> io::Result<()> {
        sink.totals.found |= self.found;
        sink.totals.error |= self.error;
        sink.out.write_all(&self.bytes)
    }

    fn clear(&mut self) {
        self.bytes.clear();
        self.found = false;
        self.error = false;
    }
}

struct TreePublisher<'a, W: Write> {
    sink: &'a TreeSink<W>,
    output: TreeOutput,
}

impl<W: Write> TreePublisher<'_, W> {
    fn report(&mut self, report: Outcome) {
        self.output.found |= report.found;
        self.output.error |= report.error;
    }

    fn record(
        &mut self,
        file: &SearchFile,
        config: &Config,
        write: impl FnOnce(&mut Vec<u8>) -> io::Result<Outcome>,
    ) -> WalkState {
        let bytes = &mut self.output.bytes;
        let start = bytes.len();
        let outcome = write(bytes);
        match outcome {
            Ok(report) => {
                if !report.printed {
                    bytes.truncate(start);
                }
                self.report(report);
                if self.output.bytes.len() >= TREE_OUTPUT_BATCH {
                    return self.flush();
                }
                WalkState::Continue
            }
            Err(error) => {
                bytes.truncate(start);
                self.sink.publish(|shared| {
                    integrate(file, config, Err(error), &mut shared.totals).map(|_| ())
                })
            }
        }
    }

    fn publish_file(&mut self, spool: &mut FileOutput, limit: usize) -> WalkState {
        if let FileOutput::Memory { bytes, .. } = spool {
            if bytes.len() < TREE_OUTPUT_BATCH {
                if self.output.bytes.is_empty() && bytes.capacity() <= TREE_OUTPUT_BATCH {
                    // Reuse a small file buffer as the batch. Leave larger
                    // allocations with the spool that reserved them.
                    std::mem::swap(&mut self.output.bytes, bytes);
                } else {
                    self.output.bytes.extend_from_slice(bytes);
                    bytes.clear();
                }
                return if self.output.bytes.len() >= TREE_OUTPUT_BATCH {
                    self.flush()
                } else {
                    WalkState::Continue
                };
            }
        }
        // Keep the pending records and the complete large spool in one
        // publication. Another worker cannot take the output lock between them.
        let output = &mut self.output;
        let state = self.sink.publish(|sink| {
            output.write_into(sink)?;
            match spool {
                FileOutput::Memory { bytes, .. } => sink.out.write_all(bytes),
                FileOutput::Disk(_) => {
                    std::mem::replace(spool, FileOutput::new(limit)).drain(&mut sink.out)
                }
            }
        });
        output.clear();
        if let FileOutput::Memory { bytes, .. } = spool {
            bytes.clear();
        }
        state
    }

    fn flush(&mut self) -> WalkState {
        let output = &mut self.output;
        if output.bytes.is_empty() && !output.found && !output.error {
            return WalkState::Continue;
        }
        let state = self.sink.publish(|sink| output.write_into(sink));
        output.clear();
        state
    }
}

impl<W: Write> Drop for TreePublisher<'_, W> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.flush();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn search_parallel_tree(
    config: &Config,
    walk_options: &WalkOptions,
    search: &SearchPlan<'_>,
    threads: usize,
    implicit_root: bool,
    out: &mut (impl Write + Send),
) -> io::Result<Outcome> {
    let memory_limit = spool_memory_limit(threads + 2);
    let sink = TreeSink {
        state: Mutex::new(TreeSinkState { out, totals: Outcome::default(), write_error: None }),
        stopped: AtomicBool::new(false),
    };
    let output = &sink;
    #[cfg(all(target_os = "linux", feature = "search-worker-eof"))]
    let batch_eof = worker_eof::enabled(search);
    #[cfg(all(target_os = "linux", not(feature = "search-worker-eof")))]
    let batch_eof = false;
    #[cfg(target_os = "linux")]
    let schedule = {
        use super::walk::Schedule;
        if let Some(paths) = &search.candidates {
            Schedule::Candidates(paths)
        } else if batch_eof {
            Schedule::Files
        } else if walk_options.globs.is_empty() && search.directory_reader(walk_options) {
            Schedule::Subtrees
        } else if search.stream_directory(walk_options, threads) {
            let filter = (search.format.lines
                && !config.stats
                && !config.invert
                && !config.binary
                && search.matcher.has_prefilter()
                && plain_records(
                    config,
                    search.format,
                    search.matcher,
                    needs_match_spans(config, search.format),
                ))
            .then_some(search.matcher);
            Schedule::Streaming(filter)
        } else {
            Schedule::Files
        }
    };
    #[cfg(target_os = "linux")]
    let stdout = &std::sync::OnceLock::new();
    let walked = walk_parallel(
        &config.roots,
        walk_options,
        threads,
        #[cfg(target_os = "linux")]
        schedule,
        || output.is_stopped(),
        || {
            let mut publisher = TreePublisher { sink: output, output: TreeOutput::default() };
            let mut prefix = Vec::new();
            let mut spool = FileOutput::new(memory_limit);
            #[cfg(all(target_os = "linux", feature = "search-worker-eof"))]
            let mut eof = batch_eof.then(|| worker_eof::Batch::new(search, output, memory_limit));
            move |result| {
                let mut opened = None;
                let mut file = match result {
                    Ok(TreeTask::File(file)) => file,
                    Ok(TreeTask::Opened(file, input)) => {
                        opened = Some(input);
                        file
                    }
                    #[cfg(target_os = "linux")]
                    Ok(TreeTask::Subtree(mut dir, rules)) => {
                        let result = super::raw_walk::visit_subtree(
                            &mut dir,
                            walk_options,
                            (!config.no_ignore).then_some(&rules),
                            stdout.get_or_init(super::raw_walk::stdout_stat).as_ref(),
                            &|| output.is_stopped(),
                            |entry| {
                                use std::ops::ControlFlow;
                                if output.is_stopped() {
                                    return Ok(ControlFlow::Break(()));
                                }
                                let state = match entry {
                                    Ok((file, input)) => publisher.record(file, config, |bytes| {
                                        search.scan_open_file(file, input?, bytes)
                                    }),
                                    Err(error) => output.publish(|shared| {
                                        record_walk_error(config, error, &mut shared.totals);
                                        Ok(())
                                    }),
                                };
                                Ok(if state == WalkState::Quit {
                                    ControlFlow::Break(())
                                } else {
                                    ControlFlow::Continue(())
                                })
                            },
                        );
                        return match result {
                            Ok(state) if state.is_break() => WalkState::Quit,
                            Ok(_) => WalkState::Continue,
                            Err(error) => output.publish(|shared| {
                                integrate(&dir, config, Err(error), &mut shared.totals).map(|_| ())
                            }),
                        };
                    }
                    Err(error) => {
                        return output.publish(|shared| {
                            record_walk_error(config, error, &mut shared.totals);
                            Ok(())
                        });
                    }
                };
                normalize_implicit_path(&mut file, implicit_root);
                #[cfg(all(target_os = "linux", feature = "search-worker-eof"))]
                if let Some(eof) = &mut eof {
                    return eof.scan(file);
                }
                if config.action == Action::Search && config.output == Output::Normal {
                    let scan = |spool: &mut FileOutput| {
                        if let Some(input) = opened {
                            return search_source(
                                &mut prefix,
                                &file,
                                config,
                                search.format,
                                search.matcher,
                                spool,
                                input?,
                                false,
                                None,
                            );
                        }
                        search.file(&file, spool)
                    };
                    let outcome = scan(&mut spool).and_then(|report| {
                        spool.flush()?;
                        Ok(report)
                    });
                    match outcome {
                        Ok(report) => {
                            #[cfg(target_os = "linux")]
                            if report.found || report.printed {
                                if let Some(watch) = &search.watch {
                                    watch.include(&file.path);
                                }
                            }
                            let printed = report.printed;
                            publisher.report(report);
                            if printed {
                                return publisher.publish_file(&mut spool, memory_limit);
                            }
                        }
                        Err(error) => {
                            spool.clear(memory_limit);
                            return output.publish(|shared| {
                                integrate(&file, config, Err(error), &mut shared.totals).map(|_| ())
                            });
                        }
                    }
                    spool.clear(memory_limit);
                    return WalkState::Continue;
                }
                publisher.record(&file, config, |bytes| {
                    if config.action == Action::Files {
                        write_path(bytes, &file, config, search.format.color).map(|()| Outcome {
                            found: true,
                            printed: true,
                            ..Outcome::default()
                        })
                    } else {
                        search.file(&file, bytes)
                    }
                })
            }
        },
    );
    let state = sink.state.into_inner().unwrap();
    if let Some(error) = state.write_error {
        // Parallel ripgrep keeps the match status when its reader closes.
        if error.kind() != io::ErrorKind::BrokenPipe {
            return Err(error);
        }
    }
    walked.map_err(diagnostic)?;
    Ok(state.totals)
}

fn finish_run(
    config: &Config,
    totals: Outcome,
    start: Instant,
    out: &mut impl Write,
) -> io::Result<u8> {
    if let Some(status) = input::termination_status() {
        return Ok(status);
    }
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

fn spool_memory_limit(files: usize) -> usize {
    (PARALLEL_OUTPUT_MEMORY / files).min(MAX_IN_MEMORY_FILE_OUTPUT)
}

// Once the spool has grown well beyond the normal small-file buffer, reserve
// its worker's existing budget in one step. The allocator does not need to
// copy or remap the already formatted output at every subsequent doubling.
#[inline]
fn reserve_dense_spool(bytes: &mut Vec<u8>, limit: usize, incoming: usize) {
    const DENSE_SPOOL_THRESHOLD: usize = 128 * 1024;
    let capacity = bytes.capacity();
    let needed = bytes.len() + incoming;
    if needed > capacity && capacity >= DENSE_SPOOL_THRESHOLD && capacity < limit {
        let _ = bytes.try_reserve_exact(limit - bytes.len());
    }
}

enum FileOutput {
    Memory { bytes: Vec<u8>, limit: usize },
    Disk(BufWriter<File>),
}

impl FileOutput {
    fn new(limit: usize) -> Self {
        Self::Memory { bytes: Vec::new(), limit }
    }

    fn clear(&mut self, limit: usize) {
        match self {
            Self::Memory { bytes, .. } => bytes.clear(),
            Self::Disk(_) => *self = Self::new(limit),
        }
    }

    fn drain(self, out: &mut impl Write) -> io::Result<()> {
        match self {
            Self::Memory { bytes, .. } => out.write_all(&bytes),
            Self::Disk(file) => {
                // The worker flushed its output before returning success.
                let (mut file, _) = file.into_parts();
                file.rewind()?;
                io::copy(&mut file, out)?;
                Ok(())
            }
        }
    }
}

impl Write for FileOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn write_all(&mut self, incoming: &[u8]) -> io::Result<()> {
        match self {
            Self::Memory { bytes, limit } if incoming.len() <= *limit - bytes.len() => {
                reserve_dense_spool(bytes, *limit, incoming.len());
                bytes.extend_from_slice(incoming);
                Ok(())
            }
            Self::Memory { bytes, .. } => {
                let mut file = BufWriter::with_capacity(16 * 1024, tempfile::tempfile()?);
                file.write_all(bytes)?;
                file.write_all(incoming)?;
                *self = Self::Disk(file);
                Ok(())
            }
            Self::Disk(file) => file.write_all(incoming),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Memory { .. } => Ok(()),
            Self::Disk(file) => file.flush(),
        }
    }
}

fn timestamp(key: SortKey, metadata: &Metadata) -> io::Result<SystemTime> {
    match key {
        SortKey::Modified => metadata.modified(),
        SortKey::Accessed => metadata.accessed(),
        SortKey::Created => metadata.created(),
        SortKey::Path => unreachable!("path sorting does not use timestamps"),
    }
}

fn check_sort_supported(key: SortKey) -> io::Result<()> {
    let attribute = match key {
        SortKey::Path => return Ok(()),
        SortKey::Modified => "last modified",
        SortKey::Accessed => "last accessed",
        SortKey::Created => "creation time",
    };
    std::env::current_exe()
        .and_then(|path| path.metadata())
        .and_then(|metadata| timestamp(key, &metadata))
        .map(|_| ())
        .map_err(|error| diagnostic(format!("sorting by {attribute} isn't supported: {error}")))
}

fn order_paths<'a>(
    paths: impl Iterator<Item = SearchFile> + 'a,
    order: Option<(SortKey, bool)>,
) -> Box<dyn Iterator<Item = SearchFile> + 'a> {
    match order {
        None | Some((SortKey::Path, false)) => Box::new(paths),
        Some((SortKey::Path, true)) => {
            let mut paths: Vec<_> = paths.collect();
            paths.sort_by(|left, right| right.path.cmp(&left.path));
            Box::new(paths.into_iter())
        }
        Some((key, reverse)) => {
            let mut paths: Vec<_> = paths
                .map(|file| {
                    let time =
                        file.path.metadata().and_then(|metadata| timestamp(key, &metadata)).ok();
                    (file, (time.is_none(), time))
                })
                .collect();
            // Stable ordering preserves traversal/input order when times tie.
            paths.sort_by(
                |(_, left), (_, right)| {
                    if reverse {
                        right.cmp(left)
                    } else {
                        left.cmp(right)
                    }
                },
            );
            Box::new(paths.into_iter().map(|(file, _)| file))
        }
    }
}

fn stdin_input() -> bool {
    if io::stdin().is_terminal() {
        return false;
    }
    #[cfg(unix)]
    {
        use rustix::fs::{fstat, FileType};
        fstat(io::stdin()).is_ok_and(|stat| {
            matches!(
                FileType::from_raw_mode(stat.st_mode),
                FileType::RegularFile | FileType::Fifo | FileType::Socket
            )
        })
    }
    #[cfg(windows)]
    {
        winx::winapi_util::file::typ(io::stdin()).is_ok_and(|kind| kind.is_disk() || kind.is_pipe())
    }
    #[cfg(not(any(unix, windows)))]
    {
        false
    }
}

#[derive(Clone, Copy)]
struct Format {
    show_path: bool,
    lines: bool,
    heading: bool,
    color: bool,
    line_buffered: bool,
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
            totals.error |= report.error;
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

#[derive(Clone, Copy)]
struct LiteralExistence<'a> {
    finder: &'a memchr::memmem::Finder<'a>,
    skip_binary: bool,
}

impl<'a> LiteralExistence<'a> {
    fn prepare(
        config: &Config,
        matcher: &'a Matcher,
        needs_matches: bool,
        skip_binary: bool,
    ) -> Option<Self> {
        if needs_matches
            || config.invert
            || config.null_data
            || config.crlf
            || config.stop_on_nonmatch
            || config.passthru
        {
            return None;
        }
        matcher.short_literal().map(|finder| Self { finder, skip_binary })
    }
}

fn needs_match_spans(config: &Config, format: Format) -> bool {
    matches!(config.output, Output::Json | Output::CountMatches)
        || config.stats
        || format.color
        || config.column
        || config.vimgrep
        || config.only_matching
        || config.replace.is_some()
        || config.max_columns.is_some()
}

impl input::CliScan<LiteralSelection> for LiteralExistence<'_> {
    fn scan(self, reader: impl io::BufRead) -> io::Result<LiteralSelection> {
        scan_literal_existence(reader, self.finder, self.skip_binary)
    }
}

struct SearchPlan<'a> {
    config: &'a Config,
    inputs: &'a input::SearchInputs,
    format: Format,
    matcher: &'a Matcher,
    #[cfg(unix)]
    literal_listing: Option<LiteralExistence<'a>>,
    #[cfg(target_os = "linux")]
    cache: Option<super::miss_cache::MissCache>,
    #[cfg(target_os = "linux")]
    watch: Option<super::watch::Watch>,
    #[cfg(target_os = "linux")]
    candidates: Option<Vec<PathBuf>>,
    #[cfg(unix)]
    line_count: Option<ScanOptions>,
}

impl<'a> SearchPlan<'a> {
    fn new(
        config: &'a Config,
        inputs: &'a input::SearchInputs,
        format: Format,
        matcher: &'a Matcher,
        direct_inputs: bool,
    ) -> Self {
        #[cfg(not(unix))]
        let _ = direct_inputs;
        #[cfg(unix)]
        let literal_listing =
            if matches!(config.output, Output::FilesWithMatches | Output::FilesWithoutMatch)
                && direct_inputs
                && !config.search_zip
                && config.max_bytes.is_none()
                && matches!(config.encoding.as_deref(), None | Some("auto"))
                && !config.binary
            {
                LiteralExistence::prepare(
                    config,
                    matcher,
                    needs_match_spans(config, format),
                    !config.text,
                )
            } else {
                None
            };
        #[cfg(unix)]
        let line_count = (config.output == Output::Count
            && direct_inputs
            && !config.search_zip
            && !config.binary
            && !config.quiet
            && !config.passthru
            && !config.stop_on_nonmatch
            && !config.multiline
            && !config.null_data
            && !config.invert
            && !config.crlf
            && config.before == 0
            && config.after == 0
            && config.max_count.is_none()
            && config.max_bytes.is_none()
            && matches!(config.encoding.as_deref(), None | Some("auto"))
            && !needs_match_spans(config, format)
            && matcher.short_literal().is_some())
        .then(|| ScanOptions {
            skip_binary: !config.text,
            skip_unmatched_records: true,
            ..ScanOptions::default()
        });
        Self {
            config,
            inputs,
            format,
            matcher,
            #[cfg(unix)]
            literal_listing,
            #[cfg(target_os = "linux")]
            cache: None,
            #[cfg(target_os = "linux")]
            watch: None,
            #[cfg(target_os = "linux")]
            candidates: None,
            #[cfg(unix)]
            line_count,
        }
    }

    #[cfg(target_os = "linux")]
    fn stream_directory(&self, walk: &WalkOptions, threads: usize) -> bool {
        let config = self.config;
        if self.cache.is_some()
            || config.action != Action::Search
            || config.output != Output::Normal
            || config.search_zip
            || config.max_bytes.is_some()
            || !matches!(config.encoding.as_deref(), None | Some("auto"))
            || walk.follow
            || walk.one_file_system
            || walk.max_depth.is_some()
            || walk.max_filesize.is_some()
            || !walk.type_changes.is_empty()
            || !walk.globs.is_empty()
            || !walk.ignore_files.is_empty()
            || log::log_enabled!(log::Level::Debug)
            || stdout_is_regular(&io::stdout())
        {
            return false;
        }
        // Streaming distributes directories, so keep file-level work stealing
        // for flat roots. The real walk still applies every selection rule.
        let Ok(entries) = std::fs::read_dir(&config.roots[0]) else { return false };
        entries
            .take(64)
            .flatten()
            .filter(|entry| {
                (walk.hidden || !entry.file_name().as_encoded_bytes().starts_with(b"."))
                    && entry.file_type().is_ok_and(|kind| kind.is_dir())
            })
            .take(threads * 2)
            .count()
            >= threads * 2
    }

    #[cfg(target_os = "linux")]
    fn directory_reader(&self, walk_options: &WalkOptions) -> bool {
        let config = self.config;
        config.action == Action::Search
            && self.config.roots[0].is_absolute()
            && config.sort.is_none()
            && !config.quiet
            && !config.stats
            && !self.format.line_buffered
            && !walk_options.follow
            && !walk_options.one_file_system
            && walk_options.max_depth.is_none()
            && walk_options.max_filesize.is_none()
            && walk_options.type_changes.is_empty()
            && (!walk_options.ignore_explicit_files || walk_options.ignore_files.is_empty())
            && !log::log_enabled!(log::Level::Debug)
            && (self.literal_listing.is_some() || self.line_count.is_some())
            && std::env::var_os("KUJO_EXPERIMENT_RAW_DIRECTORY_WALK")
                .is_none_or(|value| value != "0")
    }

    fn file(&self, file: &SearchFile, out: &mut impl RecordWrite) -> io::Result<Outcome> {
        #[cfg(unix)]
        if !file.explicit && !file.stdin {
            if self.literal_listing.is_some() || self.line_count.is_some() {
                if input::termination_status().is_some() {
                    return Ok(Outcome::default());
                }
                let (input, _) = crate::path_security::open_regular_file_with_len(&file.path)?;
                return self.scan_open_file(file, input, out);
            }
        }
        #[cfg(target_os = "linux")]
        if let Some(cache) =
            self.cache.as_ref().filter(|_| self.watch.is_none() && self.candidates.is_none())
        {
            if !file.explicit && !file.stdin {
                if input::termination_status().is_some() || cache.misses(&file.path) {
                    return Ok(Outcome::default());
                }
                let (source, mapped) = self.inputs.open(&file.path, true)?;
                let stamp = match &source {
                    input::SearchInput::AutoFile(handle, _) => cache.before(handle),
                    _ => None,
                };
                let report = search_source(
                    &mut Vec::new(),
                    file,
                    self.config,
                    self.format,
                    self.matcher,
                    out,
                    source,
                    mapped,
                    None,
                )?;
                if !report.found && !report.error && !report.printed {
                    if let Some(stamp) = stamp {
                        cache.remember(&file.path, stamp);
                    }
                }
                return Ok(report);
            }
        }
        search_file(file, self.config, self.inputs, self.format, self.matcher, out)
    }

    #[cfg(unix)]
    fn scan_open_file(
        &self,
        file: &SearchFile,
        input: File,
        out: &mut impl RecordWrite,
    ) -> io::Result<Outcome> {
        if let Some(scan) = self.literal_listing {
            if input::termination_status().is_some() {
                return Ok(Outcome::default());
            }
            let result = input::scan_regular_file(input, scan);
            if input::termination_status().is_some() {
                return Ok(Outcome::default());
            }
            return print_literal_selection(result?, file, self.config, self.format, out);
        }
        if let Some(options) = &self.line_count {
            let scanned = input::scan_regular_file(
                input,
                MatchedLineCount {
                    matcher: self.matcher,
                    options,
                    records: input::BinaryRecords::AsText,
                    binary_offset: &std::cell::Cell::new(None),
                },
            );
            if input::termination_status().is_some() {
                return Ok(Outcome::default());
            }
            let scanned = scanned?;
            if scanned.binary_offset.is_some() {
                return Ok(Outcome::default());
            }
            let count = scanned.matched_lines;
            let found = count != 0;
            let printed = found || self.config.include_zero;
            if printed {
                write_count(out, file, self.config, self.format, count)?;
            }
            return Ok(Outcome { found, printed, ..Outcome::default() });
        }
        unreachable!("only prepared file searches accept an open input")
    }
}

fn write_count(
    out: &mut impl RecordWrite,
    file: &SearchFile,
    config: &Config,
    format: Format,
    count: u64,
) -> io::Result<()> {
    if format.show_path {
        write_painted_path(out, file, config, format.color)?;
        out.write_all(if config.null { b"\0" } else { b":" })?;
    }
    let mut digits = itoa::Buffer::new();
    out.write_record([digits.format(count).as_bytes(), summary_terminator(config), &[]])
}

fn print_literal_selection(
    selected: LiteralSelection,
    file: &SearchFile,
    config: &Config,
    format: Format,
    out: &mut impl RecordWrite,
) -> io::Result<Outcome> {
    let found = match selected {
        LiteralSelection::Matched => config.output != Output::FilesWithoutMatch,
        LiteralSelection::NoMatch => config.output == Output::FilesWithoutMatch,
        LiteralSelection::Binary => config.output == Output::FilesWithoutMatch,
    };
    // ripgrep inverts the search result for status, but suppresses
    // filenames rejected by binary detection even in this mode.
    let printed = found && selected != LiteralSelection::Binary && !config.quiet;
    if printed {
        write_path(out, file, config, format.color)?;
    }
    Ok(Outcome { found, printed, ..Outcome::default() })
}

struct MatchedLineCount<'a> {
    matcher: &'a Matcher,
    options: &'a ScanOptions,
    records: input::BinaryRecords,
    binary_offset: &'a std::cell::Cell<Option<u64>>,
}

impl input::CliScan<ScanStats> for MatchedLineCount<'_> {
    #[cfg(unix)]
    fn read_capacity(&self) -> usize {
        2 * input::BUFFER_CAPACITY
    }

    fn scan(self, reader: impl io::BufRead) -> io::Result<ScanStats> {
        let reader = input::BinaryReader::new(reader, self.records, self.binary_offset);
        scan_count(reader, self.matcher, self.options)
    }
}

fn search_file(
    file: &SearchFile,
    config: &Config,
    inputs: &input::SearchInputs,
    format: Format,
    matcher: &Matcher,
    out: &mut impl RecordWrite,
) -> io::Result<Outcome> {
    if input::termination_status().is_some() {
        return Ok(Outcome::default());
    }
    let start = (config.stats || config.output == Output::Json).then(Instant::now);
    let (source, mapped_layout) = if file.stdin {
        (input::SearchInput::Plain(Box::new(io::stdin().lock())), false)
    } else {
        let allow_read_ahead = (cfg!(unix) || !file.explicit)
            && config.max_bytes.is_none()
            && matches!(config.encoding.as_deref(), None | Some("auto"));
        inputs.open(&file.path, allow_read_ahead)?
    };
    search_source(&mut Vec::new(), file, config, format, matcher, out, source, mapped_layout, start)
}

fn plain_records(config: &Config, format: Format, matcher: &Matcher, needs_matches: bool) -> bool {
    config.output == Output::Normal
        && !needs_matches
        && !config.quiet
        && !config.multiline
        && !matcher.may_match_across_records()
        && !config.passthru
        && !config.stop_on_nonmatch
        && config.max_count.is_none()
        && config.before == 0
        && config.after == 0
        && !config.trim
        && !format.heading
        && !format.line_buffered
}

struct OutputScan<'a, F>(Option<&'a Matcher>, F);

impl<F: FnOnce(&mut dyn io::BufRead) -> io::Result<ScanStats>> input::CliScan<ScanStats>
    for OutputScan<'_, F>
{
    #[cfg(unix)]
    fn file_probe_limit(&self) -> usize {
        if self.0.is_some() {
            input::BULK_CAPACITY
        } else {
            0
        }
    }

    #[cfg(unix)]
    fn complete_miss(&self, prefix: &[u8]) -> Option<ScanStats> {
        self.0?
            .excludes_file(prefix)
            .then(|| ScanStats { bytes: prefix.len() as u64, ..ScanStats::default() })
    }

    fn scan(self, reader: impl io::BufRead) -> io::Result<ScanStats> {
        input::CliScan::scan(input::DynamicScan(self.1), reader)
    }
}

#[allow(clippy::too_many_arguments)]
fn search_source(
    prefix: &mut Vec<u8>,
    file: &SearchFile,
    config: &Config,
    format: Format,
    matcher: &Matcher,
    out: &mut impl RecordWrite,
    mut source: input::SearchInput<'_>,
    mapped_layout: bool,
    start: Option<Instant>,
) -> io::Result<Outcome> {
    if matches!(config.output, Output::FilesWithMatches | Output::FilesWithoutMatch)
        && !config.stats
        && !config.invert
        && !config.crlf
        && !config.null_data
        && !config.binary
    {
        if let Some(search) = matcher.plain_literal_matcher() {
            if let Some((matched, binary)) =
                source.small_literal_match(|bytes| search(bytes, !config.text))?
            {
                if input::termination_status().is_some() {
                    return Ok(Outcome::default());
                }
                let selected = if binary {
                    LiteralSelection::Binary
                } else if matched {
                    LiteralSelection::Matched
                } else {
                    LiteralSelection::NoMatch
                };
                return print_literal_selection(selected, file, config, format, out);
            }
        }
    }
    let mut source = source.with_read_ahead();
    let failed_transform = |error: io::Error, printed| {
        if !config.no_messages {
            eprintln!("rg: {}: {error}", file.path.display());
        }
        Outcome { error: true, printed, ..Outcome::default() }
    };
    let terminator = if config.null_data { 0 } else { b'\n' };
    let binary = !config.text
        && !config.null_data
        && source.verified_text(config.encoding.as_deref(), config.max_bytes).is_none();
    let convert_binary = binary && (file.explicit || config.binary);
    let existence_only = config.quiet && !config.stats && config.output != Output::Json
        || matches!(config.output, Output::FilesWithMatches | Output::FilesWithoutMatch);
    let needs_matches = needs_match_spans(config, format);
    let literal_existence = if existence_only && !convert_binary {
        LiteralExistence::prepare(config, matcher, needs_matches, binary)
    } else {
        None
    };
    if let Some(scan) = literal_existence {
        let scanned = input::with_cli_reader(
            &mut source,
            config.encoding.as_deref(),
            config.max_bytes,
            false,
            scan,
        );
        if input::termination_status().is_some() {
            return Ok(Outcome::default());
        }
        let scanned = match scanned {
            Ok(scanned) => scanned,
            Err(error)
                if error.get_ref().is_some_and(|cause| cause.is::<input::TransformError>()) =>
            {
                return Ok(failed_transform(error, false));
            }
            Err(error) => return Err(error),
        };
        let outcome = print_literal_selection(scanned, file, config, format, out)?;
        let completion = source.finish();
        if input::termination_status().is_some() {
            return Ok(Outcome::default());
        }
        if let Err(error) = completion {
            return Ok(failed_transform(error, outcome.printed));
        }
        return Ok(outcome);
    }
    let preserve_binary_layout = convert_binary
        && config.output == Output::Json
        && (mapped_layout || matcher.may_match_across_records());
    let binary_offset = std::cell::Cell::new(None);
    let binary_records = if preserve_binary_layout {
        input::BinaryRecords::PreserveNul
    } else if convert_binary {
        input::BinaryRecords::SplitAtNul
    } else {
        input::BinaryRecords::AsText
    };
    let counts_only = !matches!(config.output, Output::Normal | Output::Json);
    let options = ScanOptions {
        invert: config.invert,
        terminator,
        crlf: config.crlf,
        skip_binary: binary && !convert_binary,
        skip_unmatched_records: config.before == 0
            && config.after == 0
            && !config.passthru
            && !config.stop_on_nonmatch,
        max_matches: if counts_only && !config.passthru {
            config.max_count.map(|count| count as u64)
        } else {
            None
        },
        ..ScanOptions::default()
    };
    // Streamed siblings reuse storage, never the previous path or counters.
    prefix.clear();
    let mut printer = Printer {
        out: Counter { out, bytes: 0 },
        file,
        config,
        format,
        matcher,
        options: &options,
        plain_path_len: 0,
        plain_prefix: prefix,
        last_line: None,
    };
    let mut context = Context::new(config.before, config.after, config.max_count.map(|n| n as u64))
        .classify_trailing_matches()
        .passthru(config.passthru);
    let mut matched_lines = 0;
    let mut matches = 0;
    let mut matched_records = 0;
    let mut last_match_end = 0;
    let mut seen_selected = false;
    // This output only needs the selected record, not its match spans or
    // context. Keep the generic visitor for modes that report either.
    let plain_output = plain_records(config, format, matcher, needs_matches);
    let count_only = !needs_matches
        && config.output == Output::Count
        && !config.quiet
        && !config.passthru
        && !config.stop_on_nonmatch;
    let mut plain_printed = false;
    let scanned = if count_only {
        input::with_cli_reader(
            &mut source,
            config.encoding.as_deref(),
            config.max_bytes,
            convert_binary,
            MatchedLineCount {
                matcher,
                options: &options,
                records: binary_records,
                binary_offset: &binary_offset,
            },
        )
    } else {
        let filter = (plain_output
            && format.lines
            && matcher.has_prefilter()
            && !file.explicit
            && !config.invert
            && !config.stats
            && !convert_binary)
            .then_some(matcher);
        input::with_cli_reader(
            &mut source,
            config.encoding.as_deref(),
            config.max_bytes,
            convert_binary,
            OutputScan(filter, |reader: &mut dyn io::BufRead| {
                let reader = input::BinaryReader::new(reader, binary_records, &binary_offset);
                if plain_output {
                    use std::ops::ControlFlow::{Break, Continue};

                    let delimiter = config.field_match_separator.as_deref().unwrap_or(b":");
                    let prefix = &mut *printer.plain_prefix;
                    let mut path_len = None;
                    let mut digits = itoa::Buffer::new();
                    let mut line_prefix = LinePrefix::default();
                    let mut visit_plain = |record: Record<'_>, copies: usize| {
                        if record.selected {
                            if convert_binary && binary_offset.get().is_some() {
                                return Ok(Break(()));
                            }
                            // Large or partial inputs reach the scanner even on a miss.
                            // Render the path only when emitting the first selected record.
                            let path_len = *path_len.get_or_insert_with(|| {
                                if format.show_path {
                                    prepare_path_prefix(prefix, file, config, format);
                                    prefix.extend_from_slice(if config.null {
                                        b"\0"
                                    } else {
                                        delimiter
                                    });
                                }
                                prefix.len()
                            });
                            if format.lines && !config.byte_offset {
                                if copies > 1 {
                                    write_numbered_run(
                                        printer.out.out,
                                        prefix,
                                        path_len,
                                        record.line,
                                        delimiter,
                                        record.bytes,
                                        copies,
                                    )?;
                                    // The template has been truncated to the path.
                                    line_prefix = LinePrefix::default();
                                    plain_printed = true;
                                    return Ok(Continue(()));
                                }
                                line_prefix.render(
                                    prefix,
                                    path_len,
                                    record.line,
                                    delimiter,
                                    &mut digits,
                                );
                            } else if config.byte_offset {
                                prefix.truncate(path_len);
                                if format.lines {
                                    prefix.extend_from_slice(digits.format(record.line).as_bytes());
                                    prefix.extend_from_slice(delimiter);
                                }
                                prefix.extend_from_slice(digits.format(record.offset).as_bytes());
                                prefix.extend_from_slice(delimiter);
                            }
                            let end: &[u8] = if record.bytes.ends_with(&[terminator]) {
                                &[]
                            } else if config.crlf && terminator == b'\n' {
                                b"\r\n"
                            } else {
                                &[terminator]
                            };
                            if prefix.is_empty() {
                                printer.out.write_all(record.bytes)?;
                                printer.out.write_all(end)?;
                            } else {
                                // This formatter only needs to know if it printed.
                                // Use the same underlying record writer as the counter.
                                let out = &mut *printer.out.out;
                                if end.is_empty() {
                                    out.write_record([prefix, record.bytes])?;
                                } else {
                                    out.write_record([prefix, record.bytes, end])?;
                                }
                                plain_printed = true;
                            }
                        }
                        Ok(Continue(()))
                    };
                    if !format.show_path && !format.lines && !config.byte_offset {
                        // A multi-record run of capacity bytes would bypass the
                        // buffer and move a broken pipe from final flush to scan.
                        return scan_literal_runs(
                            reader,
                            matcher,
                            &options,
                            OUTPUT_BUFFER_CAPACITY - 1,
                            |r| visit_plain(r, 1),
                        );
                    }
                    if format.lines && !config.byte_offset {
                        return scan_numbered_selection(reader, matcher, &options, visit_plain);
                    }
                    return scan_selection(reader, matcher, &options, format.lines, |r| {
                        visit_plain(r, 1)
                    });
                }
                if config.output == Output::Normal
                    && format.show_path
                    && !format.heading
                    && !format.color
                {
                    prepare_path_prefix(printer.plain_prefix, file, config, format);
                    printer.plain_path_len = printer.plain_prefix.len();
                }
                let visit = |record: Record<'_>| {
                    use std::ops::ControlFlow::{Break, Continue};
                    let record = strip_terminal_empty_match(record, terminator);
                    let stopped = config.stop_on_nonmatch && seen_selected && !record.selected;
                    seen_selected |= record.selected;
                    let binary_summary =
                        config.output == Output::Normal && binary_offset.get().is_some();
                    if (existence_only || binary_summary) && record.selected {
                        matched_lines = 1;
                        matches = record.matches.len() as u64;
                        return Ok(Break(()));
                    }
                    if existence_only || binary_summary || counts_only && !config.passthru {
                        return Ok(if stopped { Break(()) } else { Continue(()) });
                    }
                    let flow = context.push(record, |filtered| {
                        if preserve_binary_layout && binary_offset.get().is_none() {
                            if let Some(position) = memchr::memchr(0, filtered.bytes) {
                                binary_offset.set(Some(filtered.offset + position as u64));
                            }
                        }
                        if filtered.selected {
                            matched_lines += if config.multiline {
                                record_lines(filtered.bytes, terminator)
                            } else {
                                1
                            };
                            matches += filtered.matches.len() as u64;
                            matched_records += 1;
                            last_match_end = filtered.offset + filtered.bytes.len() as u64;
                        }
                        if !config.quiet && !counts_only {
                            printer.record(filtered)?;
                        }
                        Ok(Continue(()))
                    })?;
                    Ok(if stopped { Break(()) } else { flow })
                };
                if needs_matches {
                    scan(reader, matcher, &options, visit)
                } else {
                    // Context uses line gaps even when the printer omits line numbers.
                    let track_line_numbers = !existence_only
                        && (format.lines || config.before != 0 || config.after != 0);
                    scan_selection(reader, matcher, &options, track_line_numbers, visit)
                }
            }),
        )
    };
    if input::termination_status().is_some() {
        return Ok(Outcome::default());
    }
    let scanned = match scanned {
        Ok(stats) => stats,
        Err(error) if error.get_ref().is_some_and(|cause| cause.is::<input::TransformError>()) => {
            return Ok(failed_transform(error, plain_printed || printer.out.bytes != 0));
        }
        Err(error) => return Err(error),
    };
    if plain_output || counts_only && !existence_only && !config.passthru {
        matched_lines = scanned.matched_lines;
        matches = scanned.matches;
    }
    let skipped_binary_count = matches!(config.output, Output::Count | Output::CountMatches)
        && scanned.binary_offset.is_some();
    let binary_offset = binary_offset.get();
    let mut found = matched_lines != 0 && !skipped_binary_count;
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
            Output::Count | Output::CountMatches
                if !skipped_binary_count && (found || config.include_zero) =>
            {
                let count = if config.output == Output::CountMatches && !config.invert {
                    matches
                } else {
                    matched_lines
                };
                write_count(out, file, config, format, count)?;
            }
            Output::FilesWithMatches | Output::FilesWithoutMatch
                if found
                    && (config.output == Output::FilesWithMatches
                        || scanned.binary_offset.is_none()) =>
            {
                write_path(out, file, config, format.color)?
            }
            _ => {}
        }
    }
    let mut bytes_searched =
        if !config.passthru && config.max_count.is_some_and(|limit| matched_records >= limit) {
            last_match_end
        } else {
            scanned.bytes
        };
    if preserve_binary_layout {
        if let Some(offset) = binary_offset {
            bytes_searched = bytes_searched.min(offset);
        }
    }
    let stats = Stats {
        elapsed: start.map_or(Duration::ZERO, |start| start.elapsed()),
        searches: 1,
        searches_with_match: u64::from(matched_lines > 0),
        bytes_searched,
        bytes_printed: if counts_only { 0 } else { printer.out.bytes },
        matched_lines,
        matches,
    };
    if config.output == Output::Json && printer.last_line.is_some() && !config.quiet {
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
    let printed = plain_printed || printer.out.bytes != 0;
    let completion = source.finish();
    if input::termination_status().is_some() {
        return Ok(Outcome::default());
    }
    if let Err(error) = completion {
        return Ok(failed_transform(error, printed));
    }
    Ok(Outcome { found, printed, stats, ..Outcome::default() })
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

fn os_bytes(value: &OsStr) -> Cow<'_, [u8]> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Cow::Borrowed(value.as_bytes())
    }
    #[cfg(not(unix))]
    {
        match value.to_string_lossy() {
            Cow::Borrowed(text) => Cow::Borrowed(text.as_bytes()),
            Cow::Owned(text) => Cow::Owned(text.into_bytes()),
        }
    }
}

fn prepare_path_prefix(prefix: &mut Vec<u8>, file: &SearchFile, config: &Config, format: Format) {
    let path = path_bytes(file, config);
    let delimiter = config.field_match_separator.as_deref().unwrap_or(b":").len().min(64);
    let end = if config.null { 1 } else { delimiter };
    let counters = usize::from(format.lines) + usize::from(config.byte_offset);
    prefix.reserve(path.len() + end + counters * (20 + delimiter));
    prefix.extend_from_slice(&path);
}

fn path_bytes<'a>(file: &'a SearchFile, config: &Config) -> Cow<'a, [u8]> {
    if file.stdin {
        return Cow::Borrowed(b"<stdin>");
    }
    let path = os_bytes(file.path.as_os_str());
    let separator = std::path::MAIN_SEPARATOR as u8;
    match config.path_separator {
        Some(replacement) => Cow::Owned(
            path.iter().map(|c| if *c == separator { replacement } else { *c }).collect(),
        ),
        None => path,
    }
}

fn summary_terminator(config: &Config) -> &'static [u8] {
    if config.null_data {
        b"\0"
    } else if config.crlf {
        b"\r\n"
    } else {
        b"\n"
    }
}

fn write_path(
    out: &mut impl RecordWrite,
    file: &SearchFile,
    config: &Config,
    color: bool,
) -> io::Result<()> {
    let terminator: &[u8] = if config.null {
        b"\0"
    } else if config.action == Action::Search {
        summary_terminator(config)
    } else {
        b"\n"
    };
    if !color {
        return out.write_record([&path_bytes(file, config), terminator, &[]]);
    }
    write_painted_path(out, file, config, color)?;
    out.write_all(terminator)
}

fn write_painted_path(
    out: &mut impl Write,
    file: &SearchFile,
    config: &Config,
    color: bool,
) -> io::Result<()> {
    let linked = config.hyperlink.start(out, color && !file.stdin, &file.path, 1, 1)?;
    presentation::paint(out, color, &config.palette.path, &path_bytes(file, config))?;
    Hyperlink::finish(out, linked)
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

#[derive(Default)]
struct LinePrefix {
    next: u64,
    observed: u8,
    adjacent: u8,
    sparse: bool,
}

impl LinePrefix {
    fn render(
        &mut self,
        prefix: &mut Vec<u8>,
        path_len: usize,
        line: u64,
        delimiter: &[u8],
        digits: &mut itoa::Buffer,
    ) {
        if !self.sparse {
            // Line numbers start at one. Zero is a sentinel before the
            // first line and after the largest representable number.
            let adjacent = line != 0 && self.next == line;
            self.next = line.wrapping_add(1);
            if self.observed < 16 {
                self.observed += 1;
                self.adjacent += u8::from(adjacent);
                self.sparse = self.observed == 16 && self.adjacent < 12;
            }
            // Adjacent output lines usually change one decimal digit.
            // A gap or width change uses ordinary decimal formatting.
            if adjacent {
                let end = prefix.len() - delimiter.len();
                for digit in prefix[path_len..end].iter_mut().rev() {
                    if *digit != b'9' {
                        *digit += 1;
                        return;
                    }
                    *digit = b'0';
                }
            }
        }
        prefix.truncate(path_len);
        prefix.extend_from_slice(digits.format(line).as_bytes());
        prefix.extend_from_slice(delimiter);
    }
}

// Reuse the entire encoded line for identical input, updating only the
// decimal suffix that changes. The scanner supplies complete records only.
#[inline(never)]
fn write_numbered_run(
    out: &mut impl RecordWrite,
    template: &mut Vec<u8>,
    path_len: usize,
    line: u64,
    delimiter: &[u8],
    bytes: &[u8],
    copies: usize,
) -> io::Result<()> {
    template.truncate(path_len);
    template.extend_from_slice(itoa::Buffer::new().format(line).as_bytes());
    let mut end = template.len();
    template.extend_from_slice(delimiter);
    template.extend_from_slice(bytes);
    // A decimal rollover can increase this lower bound. The ordinary
    // per-record spill check remains authoritative.
    out.reserve_run(template.len().saturating_mul(copies));
    let mut i = 0;
    while i < copies {
        if i != 0 {
            let mut pos = end;
            while pos > path_len && template[pos - 1] == b'9' {
                pos -= 1;
                template[pos] = b'0';
            }
            if pos == path_len {
                template.insert(path_len, b'1');
                end += 1;
            } else {
                template[pos - 1] += 1;
            }
        }
        // For long runs, encode the units digits once. A whole decade
        // can then be copied to the output buffer with a single write.
        if copies - i >= 40
            && template[end - 1] == b'0'
            && template.len() <= 512
            && out.numbered_room() >= template.len() * 10
        {
            let width = template.len();
            for digit in 1..10 {
                template.extend_from_within(..width);
                template[digit * width + end - 1] += digit as u8;
            }
            loop {
                out.write_all(template)?;
                i += 10;
                // Leave a crossing group to the normal record writer.
                // Preserve the scalar flush and spill boundaries.
                if copies - i < 10 || end - path_len == 1 || out.numbered_room() < template.len() {
                    break;
                }
                let mut pos = end - 2;
                while pos > path_len && template[pos] == b'9' {
                    pos -= 1;
                }
                if template[pos] == b'9' {
                    // The next number is wider. Let the scalar carry grow it.
                    break;
                }
                for row in template.chunks_exact_mut(width) {
                    row[pos] += 1;
                    row[pos + 1..end - 1].fill(b'0');
                }
            }
            template.truncate(width);
            template[end - 1] = b'9';
        } else {
            out.write_joined(template, end + delimiter.len())?;
            i += 1;
        }
    }
    template.truncate(path_len);
    Ok(())
}

// A record's slices can share a write when they fit in the current
// buffer. At a flush or spill boundary retain the original write order.
trait RecordWrite: Write {
    fn numbered_room(&self) -> usize {
        0
    }

    fn reserve_run(&mut self, _size: usize) {}

    fn write_joined(&mut self, record: &[u8], split: usize) -> io::Result<()> {
        let (prefix, body) = record.split_at(split);
        self.write_record([prefix, body])
    }

    fn write_record<const N: usize>(&mut self, parts: [&[u8]; N]) -> io::Result<()> {
        let length = parts.iter().map(|part| part.len()).sum();
        self.write_record_sized(parts, length)
    }

    fn write_record_sized<const N: usize>(
        &mut self,
        parts: [&[u8]; N],
        _length: usize,
    ) -> io::Result<()> {
        write_record_parts(self, parts, 0)
    }
}

fn write_record_parts<const N: usize>(
    out: &mut (impl Write + ?Sized),
    parts: [&[u8]; N],
    mut written: usize,
) -> io::Result<()> {
    for part in parts {
        let skip = written.min(part.len());
        written -= skip;
        out.write_all(&part[skip..])?;
    }
    Ok(())
}

impl<W: Write> RecordWrite for BufWriter<W> {
    fn numbered_room(&self) -> usize {
        // Only redirected numbered regular files use this capacity. Preserve
        // the existing pipe, terminal and parallel spool flush boundaries.
        if self.capacity() == PREFIXED_FILE_BUFFER_CAPACITY {
            self.capacity() - self.buffer().len()
        } else {
            0
        }
    }

    fn write_joined(&mut self, record: &[u8], split: usize) -> io::Result<()> {
        if record.len() < self.capacity() && record.len() <= self.capacity() - self.buffer().len() {
            return self.write_all(record);
        }
        let (prefix, body) = record.split_at(split);
        write_record_parts(self, [prefix, body], 0)
    }

    fn write_record_sized<const N: usize>(
        &mut self,
        parts: [&[u8]; N],
        length: usize,
    ) -> io::Result<()> {
        if length < self.capacity() && length <= self.capacity() - self.buffer().len() {
            let written = self.write_vectored(&parts.map(io::IoSlice::new))?;
            if written == length {
                return Ok(());
            }
            return write_record_parts(self, parts, written);
        }
        write_record_parts(self, parts, 0)
    }
}

impl RecordWrite for Vec<u8> {
    fn write_record_sized<const N: usize>(
        &mut self,
        parts: [&[u8]; N],
        length: usize,
    ) -> io::Result<()> {
        self.reserve(length);
        for part in parts {
            self.extend_from_slice(part);
        }
        Ok(())
    }
}

impl RecordWrite for FileOutput {
    fn numbered_room(&self) -> usize {
        match self {
            Self::Memory { bytes, limit } => *limit - bytes.len(),
            Self::Disk(_) => 0,
        }
    }

    fn reserve_run(&mut self, size: usize) {
        if let Self::Memory { bytes, limit } = self {
            // A proven large run can skip the spool's small-file growth
            // steps. Keep the same budget and fallback on allocation failure.
            if size >= 64 * 1024
                && size > bytes.capacity() - bytes.len()
                && bytes.capacity() < *limit
            {
                let _ = bytes.try_reserve_exact(*limit - bytes.len());
            }
        }
    }

    fn write_joined(&mut self, record: &[u8], split: usize) -> io::Result<()> {
        match self {
            Self::Memory { bytes, limit } if record.len() <= *limit - bytes.len() => {
                reserve_dense_spool(bytes, *limit, record.len());
                bytes.extend_from_slice(record);
                Ok(())
            }
            Self::Disk(file) => file.write_joined(record, split),
            _ => write_record_parts(self, [&record[..split], &record[split..]], 0),
        }
    }

    fn write_record_sized<const N: usize>(
        &mut self,
        parts: [&[u8]; N],
        length: usize,
    ) -> io::Result<()> {
        match self {
            Self::Memory { bytes, limit } if length <= *limit - bytes.len() => {
                reserve_dense_spool(bytes, *limit, length);
                bytes.reserve(length);
                for part in parts {
                    bytes.extend_from_slice(part);
                }
                Ok(())
            }
            Self::Disk(file) => file.write_record_sized(parts, length),
            _ => write_record_parts(self, parts, 0),
        }
    }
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

impl<W: RecordWrite> RecordWrite for Counter<'_, W> {
    fn write_record_sized<const N: usize>(
        &mut self,
        parts: [&[u8]; N],
        length: usize,
    ) -> io::Result<()> {
        self.out.write_record_sized(parts, length)?;
        self.bytes += length as u64;
        Ok(())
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

impl<W: RecordWrite> RecordWrite for HeadedWriter<'_, W> {
    fn numbered_room(&self) -> usize {
        if self.separator.is_some() {
            0
        } else {
            self.out.numbered_room()
        }
    }

    fn reserve_run(&mut self, size: usize) {
        self.out.reserve_run(size);
    }

    fn write_joined(&mut self, record: &[u8], split: usize) -> io::Result<()> {
        if self.separator.is_some() {
            return self.write_record([&record[..split], &record[split..]]);
        }
        self.out.write_joined(record, split)
    }

    fn write_record_sized<const N: usize>(
        &mut self,
        parts: [&[u8]; N],
        length: usize,
    ) -> io::Result<()> {
        if length == 0 {
            return Ok(());
        }
        if let Some(separator) = self.separator.take() {
            self.out.write_all(separator)?;
            self.out.write_all(b"\n")?;
        }
        self.out.write_record_sized(parts, length)
    }
}

struct Printer<'a, 'w, W> {
    out: Counter<'w, W>,
    file: &'a SearchFile,
    config: &'a Config,
    format: Format,
    matcher: &'a Matcher,
    options: &'a ScanOptions,
    plain_prefix: &'w mut Vec<u8>,
    plain_path_len: usize,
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
            write_painted_path(&mut self.out, self.file, self.config, self.format.color)?;
            self.out.write_all(if self.config.null { b"\0" } else { b"\n" })?;
        }
        if (self.config.before > 0 || self.config.after > 0)
            && !self.config.no_context_separator
            && self.last_line.is_some_and(|last| record.line > last + 1)
        {
            let separator = self.config.context_separator.as_deref().unwrap_or(b"--");
            self.out.write_all(separator)?;
            self.out.write_all(&[self.options.terminator])?;
        }
        let terminator = [self.options.terminator];
        // The scanner has already isolated a complete line. Plain output can
        // forward the bytes with their terminator without splitting them again.
        if !self.config.multiline
            && !self.format.color
            && !self.config.only_matching
            && !self.config.vimgrep
            && !self.config.trim
            && self.config.replace.is_none()
            && self.config.max_columns.is_none()
        {
            let column = record.matches.first().map_or(1, |span| span.start as u64 + 1);
            self.prefix(record.selected, record.line, column, record.offset)?;
            self.out.write_all(record.bytes)?;
            if !record.bytes.ends_with(&terminator) {
                self.write_line_terminator(false)?;
            }
            return self.finish_record(record.line);
        }
        let bytes = record.bytes.strip_suffix(&terminator).unwrap_or(record.bytes);
        let detailed = self.format.color
            || self.config.column
            || self.config.stats
            || self.config.only_matching
            || self.config.vimgrep
            || self.config.replace.is_some();
        let line_matches =
            if detailed && (record.selected || self.config.invert) { record.matches } else { &[] };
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
            let (expanded, matches) =
                self.replaced(&record.bytes[..end], 0..end, record.matches.iter().cloned());
            if !self.write_limited(
                &expanded,
                0..expanded.len(),
                &matches,
                line_matches.len(),
                true,
            )? {
                self.write_trimmed(&expanded)?;
                self.write_line_terminator(record.bytes.ends_with(&terminator))?;
            }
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
                        let end = bytes.len().max(span.end);
                        let (replacement, matches) = self.replaced(
                            &record.bytes[..end],
                            0..end,
                            std::iter::once(span.clone()),
                        );
                        if self.write_limited(
                            &replacement,
                            0..replacement.len(),
                            &matches,
                            line_matches.len(),
                            true,
                        )? {
                            continue;
                        }
                        self.write_rendered_line(
                            &replacement,
                            0..replacement.len(),
                            &matches,
                            true,
                            record.bytes.ends_with(&terminator),
                        )?;
                    } else {
                        let matches = if self.format.color {
                            std::slice::from_ref(span)
                        } else {
                            line_matches
                        };
                        if self.write_limited(
                            record.bytes,
                            0..record.bytes.len(),
                            matches,
                            line_matches.len(),
                            true,
                        )? {
                            continue;
                        }
                        self.write_rendered_line(
                            record.bytes,
                            0..bytes.len(),
                            std::slice::from_ref(span),
                            true,
                            record.bytes.ends_with(&terminator),
                        )?;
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
                    let match_range = [0..matched.len()];
                    let matches = if self.format.color { &match_range[..] } else { line_matches };
                    if self.write_limited(
                        matched,
                        0..matched.len(),
                        matches,
                        line_matches.len(),
                        true,
                    )? {
                        continue;
                    }
                    let matched = &matched[self.trim_range(matched, 0..matched.len())];
                    presentation::paint(
                        &mut self.out,
                        self.format.color && !self.config.palette.matched.is_none(),
                        &self.config.palette.matched,
                        matched,
                    )?;
                    if matched.ends_with(&terminator) {
                        continue;
                    }
                    self.write_line_terminator(false)?;
                }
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
                let end = start + part.len();
                let full_end = (end + 1).min(record.bytes.len());
                let terminated = full_end > end;
                if let Some(replacement) = self.config.replace.as_ref().filter(|_| record.selected)
                {
                    let contained =
                        record.matches.iter().filter(|span| span.start >= start && span.end <= end);
                    if self.config.max_columns.is_some() || self.format.color || self.config.trim {
                        let (expanded, matches) =
                            self.replaced(record.bytes, start..full_end, contained.cloned());
                        if !self.write_limited(
                            &expanded,
                            0..expanded.len(),
                            &matches,
                            line_matches.len(),
                            true,
                        )? {
                            let content = expanded.strip_suffix(&terminator).unwrap_or(&expanded);
                            self.write_rendered_line(
                                content,
                                0..content.len(),
                                &matches,
                                true,
                                terminated,
                            )?;
                        }
                    } else {
                        let mut cursor = start;
                        for span in contained {
                            self.out.write_all(&bytes[cursor..span.start])?;
                            self.out.write_all(&self.matcher.replace(
                                bytes,
                                span.start,
                                replacement.as_bytes(),
                            ))?;
                            cursor = span.end;
                        }
                        self.out.write_all(&bytes[cursor..end])?;
                        self.write_line_terminator(terminated)?;
                    }
                } else if !self.write_limited(
                    record.bytes,
                    start..full_end,
                    line_matches,
                    line_matches.len(),
                    record.selected,
                )? {
                    self.write_rendered_line(
                        record.bytes,
                        start..end,
                        line_matches,
                        record.selected,
                        terminated,
                    )?;
                }
                byte_offset += part.len() as u64 + 1;
            }
        }
        self.finish_record(record.line + record_lines(record.bytes, self.options.terminator) - 1)
    }

    fn finish_record(&mut self, last_line: u64) -> io::Result<()> {
        self.last_line = Some(last_line);
        if self.format.line_buffered {
            self.out.flush()?;
        }
        Ok(())
    }

    fn write_line_terminator(&mut self, source_terminated: bool) -> io::Result<()> {
        // An existing CR is part of the bytes written above. A synthesized
        // terminator uses CRLF only when newline is the configured delimiter.
        if !source_terminated && self.options.crlf && self.options.terminator == b'\n' {
            self.out.write_all(b"\r\n")
        } else {
            self.out.write_all(&[self.options.terminator])
        }
    }

    fn write_rendered_line(
        &mut self,
        bytes: &[u8],
        mut line: Range<usize>,
        matches: &[Range<usize>],
        selected: bool,
        terminated: bool,
    ) -> io::Result<()> {
        let colored_crlf = self.options.crlf
            && self.format.color
            && !self.config.palette.matched.is_none()
            && matches.iter().any(|span| {
                if span.is_empty() {
                    span.start >= line.start && span.start <= line.end
                } else {
                    span.start < line.end && span.end > line.start
                }
            });
        if colored_crlf && terminated && bytes[line.clone()].ends_with(b"\r") {
            line.end -= 1;
        }
        self.write_highlighted(bytes, line, matches, selected)?;
        self.write_line_terminator(terminated && !colored_crlf)
    }

    fn replaced(
        &self,
        bytes: &[u8],
        line: Range<usize>,
        spans: impl IntoIterator<Item = Range<usize>>,
    ) -> (Vec<u8>, Vec<Range<usize>>) {
        let mut expanded = Vec::new();
        let mut matches = Vec::new();
        let mut cursor = line.start;
        if let Some(replacement) = &self.config.replace {
            for span in spans {
                expanded.extend_from_slice(&bytes[cursor..span.start]);
                let match_start = expanded.len();
                expanded.extend(self.matcher.replace(bytes, span.start, replacement.as_bytes()));
                if self.config.max_columns.is_some() || self.format.color || self.config.trim {
                    matches.push(match_start..expanded.len());
                }
                cursor = span.end;
            }
        }
        expanded.extend_from_slice(&bytes[cursor..line.end]);
        (expanded, matches)
    }

    fn trim_range(&self, bytes: &[u8], mut line: Range<usize>) -> Range<usize> {
        if self.config.trim {
            line.start += bytes[line.clone()]
                .iter()
                .take_while(|&&byte| {
                    byte != self.options.terminator
                        && !(self.options.crlf && byte == b'\r')
                        && matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C)
                })
                .count();
        }
        line
    }

    fn write_trimmed(&mut self, bytes: &[u8]) -> io::Result<()> {
        if !self.config.trim {
            return self.out.write_all(bytes);
        }
        for line in bytes.split_inclusive(|&byte| byte == self.options.terminator) {
            self.out.write_all(&line[self.trim_range(line, 0..line.len())])?;
        }
        Ok(())
    }

    fn write_highlighted(
        &mut self,
        bytes: &[u8],
        line: Range<usize>,
        matches: &[Range<usize>],
        selected: bool,
    ) -> io::Result<()> {
        let line = self.trim_range(bytes, line);
        let palette = &self.config.palette;
        if !self.format.color || palette.matched.is_none() {
            return self.out.write_all(&bytes[line]);
        }
        let highlight = selected && !palette.highlight.is_none();
        if highlight {
            presentation::set_color(&mut self.out, &palette.highlight)?;
        }
        let mut cursor = line.start;
        let mut active = false;
        let end_match = |out: &mut Counter<'_, W>| {
            if highlight {
                presentation::set_color(out, &palette.highlight)
            } else {
                presentation::reset_color(out)
            }
        };
        for span in matches
            .iter()
            .filter(|span| !span.is_empty() && span.start < line.end && span.end > line.start)
        {
            let start = span.start.max(line.start);
            let end = span.end.min(line.end);
            if start > cursor {
                if active {
                    end_match(&mut self.out)?;
                    active = false;
                }
                self.out.write_all(&bytes[cursor..start])?;
            }
            if !active {
                presentation::set_color(&mut self.out, &palette.matched)?;
                active = true;
            }
            self.out.write_all(&bytes[start..end])?;
            cursor = end;
        }
        if active {
            end_match(&mut self.out)?;
        }
        self.out.write_all(&bytes[cursor..line.end])?;
        if highlight {
            presentation::reset_color(&mut self.out)?;
        }
        Ok(())
    }

    /// The omission threshold counts bytes, including a present line
    /// terminator. A preview limit instead counts grapheme clusters.
    fn write_limited(
        &mut self,
        bytes: &[u8],
        line: Range<usize>,
        matches: &[Range<usize>],
        original_count: usize,
        selected: bool,
    ) -> io::Result<bool> {
        let Some(limit) = self.config.max_columns else {
            return Ok(false);
        };
        let original_width = line.len();
        let line = self.trim_range(bytes, line);
        // Upstream's colored single-line path measures the record before
        // trimming and then trims the preview. Plain printing measures the
        // trimmed record.
        let width = if self.format.color
            && !self.config.palette.matched.is_none()
            && !matches.is_empty()
            && !self.matcher.may_match_across_records()
        {
            original_width
        } else {
            line.len()
        };
        if width <= limit {
            return Ok(false);
        }
        if self.config.max_columns_preview {
            let preview_end = bytes[line.clone()]
                .grapheme_indices()
                .nth(limit - 1)
                .map_or(line.end, |(_, end, _)| line.start + end);
            let mut render_end = preview_end;
            if bytes[line.start..render_end].ends_with(&[self.options.terminator]) {
                render_end -= 1;
                if self.options.crlf && bytes[line.start..render_end].ends_with(b"\r") {
                    render_end -= 1;
                }
            }
            self.write_highlighted(bytes, line.start..render_end, matches, selected)?;
            if matches.is_empty() {
                self.out.write_all(b" [... omitted end of long line]")?;
            } else {
                let remaining = matches
                    .iter()
                    .filter(|span| span.start >= preview_end && span.start < line.end)
                    .count();
                let kind = if remaining == 1 { "match" } else { "matches" };
                write!(self.out, " [... {remaining} more {kind}]")?;
            }
        } else if original_count != 0 && !self.config.only_matching {
            write!(self.out, "[Omitted long line with {original_count} matches]")?;
        } else if selected {
            self.out.write_all(b"[Omitted long matching line]")?;
        } else {
            self.out.write_all(b"[Omitted long context line]")?;
        }
        if self.options.crlf {
            self.out.write_all(b"\r\n")?;
        } else {
            self.out.write_all(&[self.options.terminator])?;
        }
        Ok(true)
    }

    fn prefix(&mut self, selected: bool, line: u64, column: u64, offset: u64) -> io::Result<()> {
        let path = self.format.show_path && !self.format.heading;
        let show_column = self.config.column && selected;
        if !path && !self.format.lines && !show_column && !self.config.byte_offset {
            return Ok(());
        }
        let delimiter = if selected {
            self.config.field_match_separator.as_deref().unwrap_or(b":")
        } else {
            self.config.field_context_separator.as_deref().unwrap_or(b"-")
        };
        if !self.format.color {
            let prefix = &mut *self.plain_prefix;
            prefix.truncate(self.plain_path_len);
            let mut separator = if !path {
                &b""[..]
            } else if self.config.null {
                b"\0"
            } else {
                delimiter
            };
            let numbers = [
                self.format.lines.then_some(line),
                show_column.then_some(column),
                self.config.byte_offset.then_some(offset),
            ];
            let mut digits = itoa::Buffer::new();
            for number in numbers.into_iter().flatten() {
                prefix.extend_from_slice(separator);
                prefix.extend_from_slice(digits.format(number).as_bytes());
                separator = delimiter;
            }
            prefix.extend_from_slice(separator);
            return self.out.write_all(prefix);
        }
        let linked = self.config.hyperlink.start(
            &mut self.out,
            self.format.color && self.format.show_path && !self.file.stdin,
            &self.file.path,
            if self.format.lines { line } else { 1 },
            column,
        )?;
        let mut separator: &[u8] = b"";
        if path {
            presentation::paint(
                &mut self.out,
                self.format.color,
                &self.config.palette.path,
                &path_bytes(self.file, self.config),
            )?;
            separator = if self.config.null { b"\0" } else { delimiter };
        }
        if self.format.lines {
            self.out.write_all(separator)?;
            presentation::paint_number(
                &mut self.out,
                self.format.color,
                &self.config.palette.line,
                line,
            )?;
            separator = delimiter;
        }
        if show_column {
            self.out.write_all(separator)?;
            presentation::paint_number(
                &mut self.out,
                self.format.color,
                &self.config.palette.column,
                column,
            )?;
            separator = delimiter;
        }
        if self.config.byte_offset {
            self.out.write_all(separator)?;
            presentation::paint_number(
                &mut self.out,
                self.format.color,
                &termcolor::ColorSpec::new(),
                offset,
            )?;
            separator = delimiter;
        }
        Hyperlink::finish(&mut self.out, linked)?;
        self.out.write_all(separator)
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
        if self.format.line_buffered {
            self.out.flush()?;
        }
        Ok(())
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

// Like grep, stop at the first match when only the exit code is observable.
// Keep processing streams, transformations and multiple inputs in full.
fn for_sink(config: Config, out: &SearchStdout) -> Config {
    #[cfg(target_os = "linux")]
    {
        if !out.regular
            && config.action == Action::Search
            && config.fixed
            && config.output == Output::Normal
            && !config.stats
            && !config.search_zip
            && !config.multiline
            && !config.passthru
            && config.encoding.is_none()
            && config.preprocessor.is_none()
            && config.max_bytes.is_none()
            && super::literal_file::discard(&out.stdout)
            && matches!(config.roots.as_slice(), [p] if p.as_os_str() != "-" && p.is_file())
        {
            return Config { quiet: true, ..config };
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = out;
    config
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, FileTimes};

    #[test]
    fn spool_record_copies_match_across_widths_and_spill_boundary() -> io::Result<()> {
        let backing: Vec<_> = (0..512).map(|offset| (offset * 29 + 7) as u8).collect();
        for size in [0, 1, 15, 16, 31, 32, 63, 64, 127, 128, 255] {
            let parts = [&backing[1..1 + size], &[][..], &backing[256..256 + size]];
            let limit = size * 2;
            let mut spool = FileOutput::new(limit);
            spool.write_record(parts)?;
            assert!(matches!(&spool, FileOutput::Memory { bytes, .. } if bytes == &parts.concat()));

            spool.write_record([&b"spill"[..], &[]])?;
            assert!(matches!(spool, FileOutput::Disk(_)));
            spool.flush()?;
            let mut actual = Vec::new();
            spool.drain(&mut actual)?;
            let mut expected = parts.concat();
            expected.extend_from_slice(b"spill");
            assert_eq!(actual, expected);
        }
        Ok(())
    }

    #[test]
    fn line_prefix_matches_decimal_formatting_for_dense_and_sparse_selections() {
        let path = b"path\0";
        let delimiter = b"\xff:";
        for step in [1, 29] {
            let mut renderer = LinePrefix::default();
            let mut prefix = path.to_vec();
            let mut digits = itoa::Buffer::new();
            let lines = (87..1200).step_by(step).chain([u64::MAX - 1, u64::MAX, 0, 1]);
            for line in lines {
                renderer.render(&mut prefix, path.len(), line, delimiter, &mut digits);
                assert_eq!(
                    prefix,
                    [path.as_slice(), line.to_string().as_bytes(), delimiter].concat()
                );
            }
            assert_eq!(renderer.sparse, step != 1);
        }
    }

    #[test]
    fn automatic_tree_workers_respect_explicit_counts_and_small_pools() {
        let mut config = Config::default();
        assert_eq!(tree_workers(&config, 4), 4);
        let automatic = if cfg!(target_os = "linux") { 3 } else { 4 };
        config.search_zip = true;
        assert_eq!(tree_workers(&config, 4), automatic);
        config.search_zip = false;
        config.output = Output::FilesWithMatches;
        assert_eq!(tree_workers(&config, 4), automatic);
        config.threads = Some(0);
        config.output = Output::FilesWithoutMatch;
        assert_eq!(tree_workers(&config, 4), automatic);
        assert_eq!(tree_workers(&config, 6), if cfg!(target_os = "linux") { 5 } else { 6 });
        for count in 1..=3 {
            assert_eq!(tree_workers(&config, count), count);
        }
        for count in 1..=12 {
            config.threads = Some(count);
            assert_eq!(tree_workers(&config, count), count);
        }
    }

    #[test]
    fn larger_stdout_buffer_requires_prefixed_regular_file_output() {
        let config = Config { line_number: Some(true), ..Config::default() };
        assert_eq!(output_capacity(&config, false, || true), 256 * 1024);
        assert_eq!(output_capacity(&config, false, || false), OUTPUT_BUFFER_CAPACITY);
        assert_eq!(output_capacity(&config, true, || panic!("line-buffered")), 0);
        let plain = Config::default();
        assert_eq!(output_capacity(&plain, false, || true), OUTPUT_BUFFER_CAPACITY);
        assert_eq!(output_capacity(&plain, false, || false), OUTPUT_BUFFER_CAPACITY);
        let listing = Config { output: Output::FilesWithMatches, ..Config::default() };
        assert_eq!(
            output_capacity(&listing, false, || panic!("filename listing")),
            OUTPUT_BUFFER_CAPACITY
        );
    }

    #[cfg(unix)]
    #[test]
    fn fused_count_file_windows_preserve_split_hits_and_nuls() {
        use super::input::{BinaryRecords, SearchInput, BUFFER_CAPACITY};
        use std::cell::Cell;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("input");
        let options = ScanOptions::default();
        for pattern in ["Needle", "Needl[A-Z]+e"] {
            let matcher = Matcher::compile(&[pattern.into()], &PatternOptions::default()).unwrap();
            let hit = if pattern == "Needle" { b"Needle".as_slice() } else { b"NeedlAe" };
            for (boundary, split) in [
                BUFFER_CAPACITY,
                2 * BUFFER_CAPACITY + input::BOM_PROBE,
                4 * BUFFER_CAPACITY + input::BOM_PROBE,
            ]
            .into_iter()
            .flat_map(|boundary| (0..=hit.len()).map(move |split| (boundary, split)))
            {
                let mut data = vec![b'x'; boundary - split];
                data.extend_from_slice(hit);
                let nul = data.len();
                data.push(0);
                data.extend_from_slice(hit);
                data.resize(boundary + BUFFER_CAPACITY - split, b'x');
                data.push(10);
                data.extend_from_slice(hit);
                std::fs::write(&path, &data).unwrap();
                // Exercise both layouts and a stale length after truncation.
                for hint in [data.len() as u64, 1024 * 1024, data.len() as u64] {
                    let mut source = SearchInput::AutoFile(File::open(&path).unwrap(), hint);
                    let offset = Cell::new(None);
                    let scan = MatchedLineCount {
                        matcher: &matcher,
                        options: &options,
                        records: BinaryRecords::SplitAtNul,
                        binary_offset: &offset,
                    };
                    let stats =
                        input::with_cli_reader(&mut source, None, None, true, scan).unwrap();
                    assert_eq!(stats.matched_lines, 3);
                    assert_eq!(stats.bytes, data.len() as u64);
                    assert_eq!(offset.get(), Some(nul as u64));
                }
            }
        }
    }

    #[test]
    fn record_parts_preserve_stdout_run_budget() {
        let mut spool = FileOutput::new(128 * 1024);
        let mut path = b"path:".to_vec();
        write_numbered_run(&mut spool, &mut path, 5, 1, b":", b"matching record\n", 4096).unwrap();
        assert!(
            matches!(&spool, FileOutput::Memory { bytes, limit } if bytes.len() <= *limit && bytes.capacity() >= *limit)
        );
        write_numbered_run(&mut spool, &mut path, 5, 4097, b":", b"matching record\n", 4096)
            .unwrap();
        spool.flush().unwrap();
        assert!(matches!(&spool, FileOutput::Disk(_)));
        let mut output = Vec::new();
        spool.drain(&mut output).unwrap();
        let expected: String = (1..=8192).map(|n| format!("path:{n}:matching record\n")).collect();
        assert_eq!(output, expected.as_bytes());
    }

    #[test]
    fn record_parts_preserve_stdout_short_writes_and_errors() {
        #[derive(Debug, Default)]
        struct Blocks(Vec<u8>, Vec<usize>, bool);
        impl Write for Blocks {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                if self.2 && !self.0.is_empty() {
                    return Err(io::Error::other("output full"));
                }
                self.1.push(bytes.len());
                let count = bytes.len().min(7);
                self.0.extend_from_slice(&bytes[..count]);
                Ok(count)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut failing = BufWriter::with_capacity(31, Blocks(Vec::new(), Vec::new(), true));
        failing.write_joined(&[1; 29], 1).unwrap();
        let err = failing.write_joined(&[2; 10], 1).unwrap_err();
        assert_eq!(err.to_string(), "output full");
        assert_eq!(failing.get_ref().0, [1; 7]);

        let mut output = BufWriter::with_capacity(31, Blocks::default());
        let mut expected = Vec::new();
        for n in 89..1024 {
            let record = format!("src:{n}:line\n");
            expected.extend_from_slice(record.as_bytes());
            let bytes = record.as_bytes();
            if n % 2 == 0 {
                output.write_joined(bytes, bytes.len() - 5).unwrap();
            } else {
                let (prefix, body) = bytes.split_at(bytes.len() - 5);
                output.write_record([prefix, body]).unwrap();
            }
        }
        let blocks = output.into_inner().unwrap();
        assert_eq!(blocks.0, expected);
        assert!(blocks.1.iter().any(|&requested| requested > 7));
    }

    #[test]
    fn numbered_spool_batches_preserve_carries_tails_and_spills() {
        for start in [1, 9, 10, 57, 99, 908, 9989, 99990, u64::MAX - 4999] {
            for count in [39, 40, 41, 57, 5000] {
                let body = [b'x'; 85];
                let mut expected = Vec::new();
                for i in 0..count {
                    write!(expected, "src:{}::", start + i as u64).unwrap();
                    expected.extend_from_slice(&body);
                }
                for limit in [expected.len(), expected.len() - 1, 2345] {
                    let mut out = FileOutput::new(limit);
                    let mut path = b"src:".to_vec();
                    write_numbered_run(&mut out, &mut path, 4, start, b"::", &body, count).unwrap();
                    assert_eq!(path, b"src:");
                    assert_eq!(matches!(out, FileOutput::Disk(_)), expected.len() > limit);
                    out.flush().unwrap();
                    let mut bytes = Vec::new();
                    out.drain(&mut bytes).unwrap();
                    assert_eq!(bytes, expected);
                }
            }
        }
    }

    #[test]
    fn redirected_numbered_batches_preserve_carries_tails_and_delimiters() {
        for start in [1, 9, 10, 57, 99, 908, 9989, 99990, u64::MAX - 4999] {
            for count in [39, 40, 41, 57, 5000] {
                let mut out = BufWriter::with_capacity(PREFIXED_FILE_BUFFER_CAPACITY, Vec::new());
                let mut path = b"src:".to_vec();
                let body = [b'x'; 85];
                let mut headed = HeadedWriter::new(&mut out, Some(b"--"));
                assert_eq!(headed.numbered_room(), 0);
                write_numbered_run(&mut headed, &mut path, 4, start, b"::", &body, count).unwrap();
                assert!(headed.numbered_room() > 0);
                assert_eq!(path, b"src:");
                let mut expected =
                    BufWriter::with_capacity(PREFIXED_FILE_BUFFER_CAPACITY, Vec::new());
                expected.write_all(b"--\n").unwrap();
                for i in 0..count {
                    let prefix = format!("src:{}::", start + i as u64);
                    expected.write_all(prefix.as_bytes()).unwrap();
                    expected.write_all(&body).unwrap();
                }
                assert_eq!(out.get_ref(), expected.get_ref());
                assert_eq!(out.buffer(), expected.buffer());
            }
        }
    }

    #[test]
    fn record_parts_preserve_stdout_numbered_runs() {
        for (path, sep, body) in
            [(b"src\0".as_slice(), b"::".as_slice(), b"\xff\r\n".as_slice()), (b"", b"", b"hi\0")]
        {
            for start in [1, 8, 9, 10, 90, 98, 998, 9998, 99_999] {
                let mut template = path.to_vec();
                for cap in 0..32 {
                    let mut a = BufWriter::with_capacity(cap, Vec::new());
                    let mut b = BufWriter::with_capacity(cap, Vec::new());
                    for n in start..start + 15 {
                        let prefix = [path, n.to_string().as_bytes(), sep].concat();
                        write_record_parts(&mut a, [&prefix, body], 0).unwrap();
                    }
                    write_numbered_run(&mut b, &mut template, path.len(), start, sep, body, 15)
                        .unwrap();
                    assert_eq!(template, path);
                    assert_eq!(a.buffer(), b.buffer());
                    assert_eq!(a.get_ref(), b.get_ref());
                    let mut spool = FileOutput::new(cap);
                    write_numbered_run(&mut spool, &mut template, path.len(), start, sep, body, 15)
                        .unwrap();
                    let mut output = Vec::new();
                    spool.flush().unwrap();
                    spool.drain(&mut output).unwrap();
                    assert_eq!(output, a.into_inner().unwrap());
                }
            }
        }
    }

    #[test]
    fn record_parts_preserve_stdout_flush_boundaries() {
        let parts = [&b"src:42:"[..], &b"line"[..], &b"\n"[..]];
        for capacity in 0..24 {
            for pending in 0..=capacity {
                let mut original = BufWriter::with_capacity(capacity, Vec::new());
                let mut candidate = BufWriter::with_capacity(capacity, Vec::new());
                let earlier = vec![b'x'; pending];
                original.write_all(&earlier).unwrap();
                candidate.write_all(&earlier).unwrap();
                write_record_parts(&mut original, parts, 0).unwrap();
                candidate.write_record(parts).unwrap();
                assert_eq!(candidate.buffer(), original.buffer());
                assert_eq!(candidate.get_ref(), original.get_ref());
            }
        }
    }

    #[test]
    fn ordered_output_spools_share_a_bounded_batch_budget() {
        for files in [1, 2, 4, 8, 12, 24, 127] {
            assert!(spool_memory_limit(files) * files <= PARALLEL_OUTPUT_MEMORY);
            assert!(spool_memory_limit(files) <= MAX_IN_MEMORY_FILE_OUTPUT);
        }
        assert_eq!(spool_memory_limit(8), 2 * 1024 * 1024);
    }

    #[test]
    fn ordered_output_preserves_memory_and_spill_bytes() {
        for limit in [3, 32] {
            let mut spool = FileOutput::new(limit);
            spool.write_all(b"one").unwrap();
            spool.write_all(b"two").unwrap();
            assert_eq!(matches!(spool, FileOutput::Disk(_)), limit == 3);
            spool.flush().unwrap();
            let mut output = Vec::new();
            spool.drain(&mut output).unwrap();
            assert_eq!(output, b"onetwo");
        }
    }

    fn temp_search(config: Config, bytes: &[u8]) -> (u8, Vec<u8>) {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(bytes).unwrap();
        let mut out = Vec::new();
        let status =
            run(Config { roots: vec![file.path().to_owned()], ..config }, "rg", false, &mut out)
                .unwrap();
        (status, out)
    }

    #[cfg(unix)]
    #[test]
    fn sparse_directory_scans_inherit_rules_in_parallel() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir(root.join(".git")).unwrap();
        std::fs::write(root.join(".gitignore"), "from-git\n").unwrap();
        std::fs::write(root.join(".ignore"), "from-parent\nignored/\n").unwrap();
        let mut expected = Vec::new();
        for n in 0..12 {
            let sub = root.join(format!("dir-{n}"));
            std::fs::create_dir_all(sub.join("a/b/c/d")).unwrap();
            std::fs::create_dir(sub.join("ignored")).unwrap();
            std::fs::write(sub.join(".ignore"), "!from-parent\nlocal\n").unwrap();
            std::fs::write(sub.join(".rgignore"), "private\n").unwrap();
            for name in ["from-git", "local", "private", "ignored/hit", ".hidden", "a/b/c/d/local"]
            {
                std::fs::write(sub.join(name), "needle\n").unwrap();
            }
            for name in ["from-parent", "a/b/c/d/keep"] {
                let path = sub.join(name);
                std::fs::write(&path, "needle\n").unwrap();
                expected.push(path);
            }
        }
        expected.sort();
        for threads in [1, 4] {
            let config = Config {
                roots: vec![root.to_owned()],
                patterns: vec!["needle".into()],
                output: Output::FilesWithMatches,
                fixed: true,
                no_ignore_parent: true,
                no_ignore_global: true,
                threads: Some(threads),
                ..Config::default()
            };
            let mut out = Vec::new();
            assert_eq!(run(config, "rg", false, &mut out).unwrap(), 0);
            let mut found: Vec<_> =
                String::from_utf8(out).unwrap().lines().map(PathBuf::from).collect();
            found.sort();
            assert_eq!(found, expected);
        }
    }

    #[cfg(unix)]
    #[test]
    fn sparse_directory_scans_preserve_hits_misses_and_decoding() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for n in 0..80 {
            std::fs::write(root.join(format!("miss-{n}")), b"ordinary text\n").unwrap();
        }
        std::fs::write(root.join("hit"), b"hit").unwrap();
        std::fs::write(root.join("utf16"), b"\xff\xfeh\0i\0t\0").unwrap();
        std::fs::write(root.join("binary"), b"hit\0").unwrap();
        let search = |output, pattern: &str| {
            let config = Config {
                roots: vec![root.to_owned()],
                patterns: vec![pattern.to_owned()],
                output,
                fixed: true,
                no_ignore: true,
                no_ignore_vcs: true,
                no_ignore_dot: true,
                no_ignore_parent: true,
                threads: Some(1),
                ..Config::default()
            };
            let mut out = Vec::new();
            let status = run(config, "rg", false, &mut out).unwrap();
            let mut names: Vec<_> = String::from_utf8(out)
                .unwrap()
                .lines()
                .map(|line| std::path::Path::new(line).file_name().unwrap().to_owned())
                .collect();
            names.sort();
            (status, names)
        };
        let (status, hits) = search(Output::FilesWithMatches, "hit");
        assert_eq!(status, 0);
        assert_eq!(hits, [OsString::from("hit"), OsString::from("utf16")]);
        let (status, misses) = search(Output::FilesWithoutMatch, "hit");
        assert_eq!(status, 0);
        assert_eq!(misses.len(), 80);
        assert!(misses.iter().all(|n| n.as_encoded_bytes().starts_with(b"miss-")));
        assert_eq!(search(Output::FilesWithMatches, "absent"), (1, vec![]));
    }

    #[test]
    fn parallel_numbered_prefixes_reset_between_siblings_and_late_hits() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let mut expected = Vec::new();
        for i in 0..32 {
            let dir = root.join(format!("dir-{i}"));
            std::fs::create_dir(&dir).unwrap();
            let mut data = b"miss\n".repeat(14_000);
            std::fs::write(dir.join("miss"), &data).unwrap();
            for name in ["longer-filename", "x"] {
                let path = dir.join(name);
                data.truncate(70_000);
                data.extend_from_slice(b"hit\nhit");
                std::fs::write(&path, &data).unwrap();
                for (line, offset) in [(14_001, 70_000), (14_002, 70_004)] {
                    let mut row = os_bytes(path.as_os_str()).into_owned();
                    row.extend_from_slice(format!("\0{line}:>{offset}:>hit\n").as_bytes());
                    expected.push(row);
                }
            }
        }
        let config = Config {
            roots: vec![root.to_owned()],
            patterns: vec!["hit".into()],
            line_number: Some(true),
            byte_offset: true,
            null: true,
            field_match_separator: Some(b":>".to_vec()),
            threads: Some(4),
            no_ignore_parent: true,
            no_ignore_global: true,
            ..Config::default()
        };
        let mut out = Vec::new();
        assert_eq!(run(config, "rg", false, &mut out).unwrap(), 0);
        let mut rows = out.split_inclusive(|&b| b == b'\n').collect::<Vec<_>>();
        rows.sort_unstable();
        expected.sort_unstable();
        assert_eq!(rows, expected);
    }

    #[test]
    fn plain_numbered_output_skips_unselected_records_without_renumbering() {
        let mut input = b"miss\r\nhit\r\n".to_vec();
        input.extend_from_slice(&vec![b'x'; 2 * 64 * 1024]);
        input.extend_from_slice(b"\r\nhit");
        let (status, stdout) = temp_search(
            Config {
                patterns: vec!["hit".into()],
                fixed: true,
                line_number: Some(true),
                field_match_separator: Some(b":>".to_vec()),
                crlf: true,
                ..Config::default()
            },
            &input,
        );
        assert_eq!(status, 0);
        assert_eq!(stdout, b"2:>hit\r\n4:>hit\r\n");
    }

    #[test]
    fn zero_count_does_not_change_no_match_status() {
        let (status, stdout) = temp_search(
            Config {
                patterns: vec!["no match".into()],
                output: Output::CountMatches,
                include_zero: true,
                ..Config::default()
            },
            b"one two\n",
        );
        assert_eq!(status, 1);
        assert_eq!(stdout, b"0\n");
    }

    #[test]
    fn standard_printer_applies_distinct_field_separators() {
        let (status, stdout) = temp_search(
            Config {
                patterns: vec!["hit".into()],
                line_number: Some(true),
                field_match_separator: Some(b":>".to_vec()),
                field_context_separator: Some(b"-|".to_vec()),
                before: 1,
                ..Config::default()
            },
            b"context\nhit\n",
        );
        assert_eq!(status, 0);
        assert_eq!(stdout, b"1-|context\n2:>hit\n");
    }

    #[test]
    fn trim_changes_display_text_without_moving_match_columns() {
        let (status, stdout) = temp_search(
            Config {
                patterns: vec!["hit".into()],
                column: true,
                passthru: true,
                stop_on_nonmatch: true,
                trim: true,
                ..Config::default()
            },
            b"\t skip\n \x0Bhit\n\r x\n   hit\n",
        );
        assert_eq!(status, 0);
        assert_eq!(stdout, b"1-skip\n2:3:hit\n3-x\n");
    }

    #[test]
    fn colored_column_limit_measures_bytes_before_trimming() {
        let (status, stdout) = temp_search(
            Config {
                patterns: vec!["hit".into()],
                trim: true,
                max_columns: Some(4),
                color: Some("always".into()),
                ..Config::default()
            },
            b"   hit\n",
        );
        assert_eq!(status, 0);
        assert_eq!(stdout, b"[Omitted long line with 1 matches]\n");
    }

    #[test]
    fn json_passthru_closes_a_stream_with_only_context() {
        let (status, stdout) = temp_search(
            Config {
                patterns: vec!["missing".into()],
                output: Output::Json,
                passthru: true,
                ..Config::default()
            },
            b"one\ntwo\n",
        );
        assert_eq!(status, 1);
        let events: Vec<Value> = stdout
            .split(|&byte| byte == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| serde_json::from_slice(line).unwrap())
            .collect();
        let types: Vec<&str> = events.iter().map(|event| event["type"].as_str().unwrap()).collect();
        assert_eq!(types, ["begin", "context", "context", "end", "summary"]);
        assert_eq!(events[3]["data"]["stats"]["bytes_searched"], 8);
    }

    #[test]
    fn long_line_preview_counts_extended_graphemes() {
        let (status, stdout) = temp_search(
            Config {
                patterns: vec!["foo".into()],
                max_columns: Some(3),
                max_columns_preview: true,
                ..Config::default()
            },
            "👩‍💻foo long\nfoo\nfoo".as_bytes(),
        );
        assert_eq!(status, 0);
        assert_eq!(
            stdout,
            "👩‍💻fo [... omitted end of long line]\nfoo [... omitted end of long line]\nfoo\n"
                .as_bytes(),
        );
    }

    #[test]
    fn long_line_omissions_preserve_crlf_mode() {
        let (status, stdout) = temp_search(
            Config {
                patterns: vec!["foo".into()],
                max_columns: Some(2),
                crlf: true,
                ..Config::default()
            },
            b"foo\nfoo\r\nfoo",
        );
        assert_eq!(status, 0);
        assert_eq!(stdout, b"[Omitted long matching line]\r\n".repeat(3));
    }

    #[test]
    fn only_matching_uses_crlf_after_short_matches() {
        let (status, stdout) = temp_search(
            Config {
                patterns: vec!["foo".into()],
                max_columns: Some(3),
                only_matching: true,
                crlf: true,
                ..Config::default()
            },
            b"prefix foo barcode\r\n",
        );
        assert_eq!(status, 0);
        assert_eq!(stdout, b"foo\r\n");
    }

    #[test]
    fn timestamp_sort_keeps_tie_order_and_places_missing_times_last() {
        let directory = tempfile::tempdir().unwrap();
        let fixture = |name: &str, seconds: u64| {
            let path = directory.path().join(name);
            let file = File::create(&path).unwrap();
            let time = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
            file.set_times(FileTimes::new().set_modified(time)).unwrap();
            path
        };
        let newer = fixture("modified-later", 300);
        let older = fixture("modified-earlier", 200);
        let equal = fixture("modified-tie", 200);
        let missing = directory.path().join("missing");
        let ordered = |reverse| {
            let files = [&newer, &older, &equal, &missing].into_iter().map(|path| SearchFile {
                path: path.to_owned(),
                explicit: true,
                stdin: false,
            });
            order_paths(files, Some((SortKey::Modified, reverse)))
                .map(|file| file.path)
                .collect::<Vec<_>>()
        };
        assert_eq!(ordered(false), [&older, &equal, &newer, &missing].map(PathBuf::from));
        assert_eq!(ordered(true), [&missing, &newer, &older, &equal].map(PathBuf::from));
    }
}
