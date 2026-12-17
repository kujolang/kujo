use super::{
    generate::Generate,
    presentation::{Diagnostics, Hyperlink, Palette},
    walk::TypeChange,
    RegexEngine,
};
use lexopt::{Arg, Parser};
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Action {
    #[default]
    Search,
    Files,
    TypeList,
    Generate(Generate),
    Help,
    Version,
    PcreVersion,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Output {
    #[default]
    Normal,
    Json,
    Count,
    CountMatches,
    FilesWithMatches,
    FilesWithoutMatch,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Case {
    #[default]
    Sensitive,
    Insensitive,
    Smart,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum BufferMode {
    #[default]
    Auto,
    Line,
    Block,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SortKey {
    Path,
    Modified,
    Accessed,
    Created,
}

#[derive(Debug, Default)]
pub(super) struct Config {
    pub(super) action: Action,
    pub(super) output: Output,
    pub(super) patterns: Vec<String>,
    pub(super) roots: Vec<PathBuf>,
    pub(super) case: Case,
    pub(super) engine: RegexEngine,
    pub(super) regex_size_limit: Option<usize>,
    pub(super) dfa_size_limit: Option<usize>,
    pub(super) fixed: bool,
    pub(super) word: bool,
    pub(super) whole_line: bool,
    pub(super) invert: bool,
    pub(super) multiline: bool,
    pub(super) multiline_dotall: bool,
    pub(super) stop_on_nonmatch: bool,
    pub(super) no_unicode: bool,
    pub(super) only_matching: bool,
    pub(super) column: bool,
    pub(super) byte_offset: bool,
    pub(super) null: bool,
    pub(super) null_data: bool,
    pub(super) crlf: bool,
    pub(super) quiet: bool,
    pub(super) hidden: bool,
    pub(super) follow: bool,
    pub(super) no_ignore: bool,
    pub(super) no_ignore_dot: bool,
    pub(super) no_ignore_exclude: bool,
    pub(super) no_ignore_files: bool,
    pub(super) no_ignore_global: bool,
    pub(super) no_ignore_messages: bool,
    pub(super) no_ignore_parent: bool,
    pub(super) no_ignore_vcs: bool,
    pub(super) no_require_git: bool,
    pub(super) ignore_files_case_insensitive: bool,
    pub(super) one_file_system: bool,
    pub(super) text: bool,
    pub(super) binary: bool,
    pub(super) no_messages: bool,
    pub(super) with_heading: Option<bool>,
    pub(super) stats: bool,
    pub(super) buffer: BufferMode,
    pub(super) include_zero: bool,
    pub(super) vimgrep: bool,
    pub(super) line_number: Option<bool>,
    pub(super) with_filename: Option<bool>,
    pub(super) max_count: Option<usize>,
    pub(super) max_bytes: Option<u64>,
    pub(super) max_columns: Option<usize>,
    pub(super) max_columns_preview: bool,
    pub(super) max_depth: Option<usize>,
    pub(super) max_filesize: Option<u64>,
    pub(super) threads: Option<usize>,
    pub(super) before: usize,
    pub(super) after: usize,
    pub(super) passthru: bool,
    pub(super) trim: bool,
    pub(super) globs: Vec<(String, bool)>,
    pub(super) type_changes: Vec<TypeChange>,
    pub(super) ignore_files: Vec<PathBuf>,
    pub(super) sort: Option<(SortKey, bool)>,
    pub(super) color: Option<String>,
    pub(super) palette: Palette,
    pub(super) hyperlink: Hyperlink,
    pub(super) hostname_bin: Option<OsString>,
    pub(super) diagnostics: Diagnostics,
    pub(super) encoding: Option<String>,
    pub(super) context_separator: Option<Vec<u8>>,
    pub(super) no_context_separator: bool,
    pub(super) field_match_separator: Option<Vec<u8>>,
    pub(super) field_context_separator: Option<Vec<u8>>,
    pub(super) preprocessor: Option<OsString>,
    pub(super) pre_globs: Vec<String>,
    pub(super) search_zip: bool,
    pub(super) no_mmap: bool,
    pub(super) replace: Option<String>,
    pub(super) path_separator: Option<u8>,
    pub(super) stdin_consumed: bool,
    pub(super) warnings: Vec<String>,
}

#[derive(Debug)]
enum PatternSource {
    Argument(String),
    File(PathBuf),
}

#[derive(Debug)]
enum InputPath {
    Positional(OsString),
    List { path: PathBuf, terminator: u8 },
}

impl InputPath {
    fn is_stdin(&self) -> bool {
        match self {
            Self::Positional(path) => path == "-",
            Self::List { path, .. } => path == Path::new("-"),
        }
    }
}

#[derive(Debug, Default)]
struct Arguments {
    config: Config,
    sources: Vec<PatternSource>,
    inputs: Vec<InputPath>,
    special: Option<Action>,
    before: Option<usize>,
    after: Option<usize>,
    context: Option<usize>,
    column: Option<bool>,
    no_config: bool,
    unrestricted: u8,
    glob_case_insensitive: bool,
}

pub(super) fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Config, String> {
    let default_threads = || std::env::var_os("RIPGREP_THREADS");
    if let Some(path) = std::env::var_os("RIPGREP_CONFIG_PATH").filter(|path| !path.is_empty()) {
        parse_with_environment(args, || Some(path), default_threads)
    } else {
        // Only an active configuration can require replaying the argv stream.
        Arguments::parse(args)?.finish(default_threads)
    }
}

fn parse_with_environment(
    args: impl IntoIterator<Item = OsString>,
    config_path: impl FnOnce() -> Option<OsString>,
    default_threads: impl FnOnce() -> Option<OsString>,
) -> Result<Config, String> {
    let args: Vec<_> = args.into_iter().collect();
    let mut parsed = Arguments::parse(args.iter().cloned())?;
    if parsed.special.is_none() && !parsed.no_config {
        if let Some(path) = config_path().filter(|path| !path.is_empty()) {
            let (prefix, warnings) = config_arguments(Path::new(&path));
            // Config warnings are governed by the CLI before config arguments
            // take effect. Keep the warnings separate from parse failures.
            let messages = !parsed.config.no_messages;
            if !prefix.is_empty() {
                parsed = Arguments::parse(prefix.into_iter().chain(args))?;
            }
            if messages {
                parsed.config.warnings = warnings;
            }
        }
    }
    parsed.finish(default_threads)
}

impl Arguments {
    fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Self, String> {
        let mut parsed = Self::default();
        let mut parser = Parser::from_args(args);
        while let Some(arg) =
            parser.next().map_err(|error| format!("invalid CLI arguments: {error}"))?
        {
            match arg {
                Arg::Value(value) => parsed.inputs.push(InputPath::Positional(value)),
                Arg::Short(short) => {
                    let long =
                        short_flag(short).ok_or_else(|| format!("unrecognized flag -{short}"))?;
                    parsed.apply(long, &mut parser)?;
                }
                Arg::Long(long) => {
                    let long = long.to_owned();
                    parsed.apply(&long, &mut parser)?;
                }
            }
        }
        Ok(parsed)
    }

    fn apply(&mut self, name: &str, parser: &mut Parser) -> Result<(), String> {
        let mut next = || parser.value().map_err(|error| error.to_string());
        let mut string =
            || next()?.into_string().map_err(|_| format!("value for --{name} is not valid UTF-8"));

        let config = &mut self.config;
        match name {
            "help" => self.special = Some(Action::Help),
            "version" => self.special = Some(Action::Version),
            "pcre2-version" => self.special = Some(Action::PcreVersion),
            "files" => config.action = Action::Files,
            "type-list" => config.action = Action::TypeList,
            "generate" => {
                config.action = Action::Generate(
                    string()?
                        .parse()
                        .map_err(|error| format!("error parsing flag --generate: {error}"))?,
                );
            }
            "json" => config.output = Output::Json,
            "no-json" if config.output == Output::Json => config.output = Output::Normal,
            "no-json" => {}
            "count" => config.output = Output::Count,
            "count-matches" => config.output = Output::CountMatches,
            "files-with-matches" => config.output = Output::FilesWithMatches,
            "files-without-match" => config.output = Output::FilesWithoutMatch,
            "regexp" => self.sources.push(PatternSource::Argument(string()?)),
            "file" => self.sources.push(PatternSource::File(next()?.into())),
            "in" | "in0" => self.inputs.push(InputPath::List {
                path: next()?.into(),
                terminator: if name == "in" { b'\n' } else { 0 },
            }),
            "case-sensitive" => config.case = Case::Sensitive,
            "ignore-case" => config.case = Case::Insensitive,
            "smart-case" => config.case = Case::Smart,
            "word-regexp" => {
                config.word = true;
                config.whole_line = false;
            }
            "line-regexp" => {
                config.whole_line = true;
                config.word = false;
            }
            "fixed-strings" | "no-fixed-strings" => config.fixed = name == "fixed-strings",
            "invert-match" | "no-invert-match" => config.invert = name == "invert-match",
            "multiline" | "no-multiline" => {
                config.multiline = name == "multiline";
                if config.multiline {
                    config.stop_on_nonmatch = false;
                }
            }
            "stop-on-nonmatch" => {
                config.stop_on_nonmatch = true;
                config.multiline = false;
            }
            "multiline-dotall" | "no-multiline-dotall" => {
                config.multiline_dotall = name == "multiline-dotall"
            }
            "no-unicode" | "unicode" | "no-pcre2-unicode" | "pcre2-unicode" => {
                config.no_unicode = matches!(name, "no-unicode" | "no-pcre2-unicode");
            }
            "engine" => {
                let engine = string()?;
                config.engine = match engine.as_str() {
                    "default" => RegexEngine::Default,
                    "auto" => RegexEngine::Auto,
                    "pcre2" => RegexEngine::Pcre2,
                    _ => return Err(format!("unrecognized regex engine '{engine}'")),
                };
            }
            "pcre2" => config.engine = RegexEngine::Pcre2,
            "auto-hybrid-regex" => config.engine = RegexEngine::Auto,
            "no-pcre2" | "no-auto-hybrid-regex" => config.engine = RegexEngine::Default,
            "no-mmap" => config.no_mmap = true,
            "quiet" => config.quiet = true,
            "hidden" | "no-hidden" => config.hidden = name == "hidden",
            "follow" | "no-follow" => config.follow = name == "follow",
            "no-ignore" | "ignore" => set_all_ignore(config, name == "no-ignore"),
            "no-ignore-dot" | "ignore-dot" => config.no_ignore_dot = name == "no-ignore-dot",
            "no-ignore-exclude" | "ignore-exclude" => {
                config.no_ignore_exclude = name == "no-ignore-exclude"
            }
            "no-ignore-files" | "ignore-files" => {
                config.no_ignore_files = name == "no-ignore-files"
            }
            "no-ignore-global" | "ignore-global" => {
                config.no_ignore_global = name == "no-ignore-global"
            }
            "no-ignore-messages" | "ignore-messages" => {
                config.no_ignore_messages = name == "no-ignore-messages"
            }
            "no-ignore-parent" | "ignore-parent" => {
                config.no_ignore_parent = name == "no-ignore-parent"
            }
            "no-ignore-vcs" | "ignore-vcs" => config.no_ignore_vcs = name == "no-ignore-vcs",
            "no-require-git" | "require-git" => config.no_require_git = name == "no-require-git",
            "no-messages" | "messages" => config.no_messages = name == "no-messages",
            "ignore-file" => config.ignore_files.push(next()?.into()),
            "ignore-file-case-insensitive" | "no-ignore-file-case-insensitive" => {
                config.ignore_files_case_insensitive = name == "ignore-file-case-insensitive";
            }
            "one-file-system" | "no-one-file-system" => {
                config.one_file_system = name == "one-file-system"
            }
            "unrestricted" => {
                self.unrestricted += 1;
                match self.unrestricted {
                    1 => set_all_ignore(config, true),
                    2 => config.hidden = true,
                    3 => {
                        config.binary = true;
                        config.text = false;
                    }
                    _ => return Err("--unrestricted can only be repeated up to 3 times".into()),
                }
            }
            "type" => config.type_changes.push(TypeChange::Select(string()?)),
            "type-not" => config.type_changes.push(TypeChange::Negate(string()?)),
            "type-add" => config.type_changes.push(TypeChange::Add(string()?)),
            "type-clear" => config.type_changes.push(TypeChange::Clear(string()?)),
            "glob" | "iglob" => config.globs.push((string()?, name == "iglob")),
            "glob-not" => {
                let glob = string()?;
                let negate = match glob.strip_prefix('!') {
                    Some(glob) => glob.to_owned(),
                    None => format!("!{glob}"),
                };
                config.globs.push((negate, false));
            }
            "glob-case-insensitive" | "no-glob-case-insensitive" => {
                self.glob_case_insensitive = name == "glob-case-insensitive";
            }
            "binary" | "no-binary" => {
                config.binary = name == "binary";
                config.text = false;
            }
            "pre" => {
                let command = next()?;
                config.preprocessor = (!command.is_empty()).then_some(command);
                if config.preprocessor.is_some() {
                    config.search_zip = false;
                }
            }
            "no-pre" => config.preprocessor = None,
            "pre-glob" => config.pre_globs.push(string()?),
            "search-zip" | "no-search-zip" => {
                config.search_zip = name == "search-zip";
                if config.search_zip {
                    config.preprocessor = None;
                }
            }
            "text" | "no-text" => {
                config.text = name == "text";
                config.binary = false;
            }
            "crlf" | "no-crlf" => {
                config.crlf = name == "crlf";
                if config.crlf {
                    config.null_data = false;
                }
            }
            "null-data" => {
                config.null_data = true;
                config.crlf = false;
            }
            "null" => config.null = true,
            "byte-offset" | "no-byte-offset" => config.byte_offset = name == "byte-offset",
            "column" | "no-column" => self.column = Some(name == "column"),
            "line-number" | "no-line-number" => config.line_number = Some(name == "line-number"),
            "with-filename" | "no-filename" => config.with_filename = Some(name == "with-filename"),
            "heading" | "no-heading" => config.with_heading = Some(name == "heading"),
            "pretty" => {
                config.color = Some("always".into());
                config.with_heading = Some(true);
                config.line_number = Some(true);
            }
            "only-matching" => config.only_matching = true,
            "trim" | "no-trim" => config.trim = name == "trim",
            "vimgrep" => config.vimgrep = true,
            "stats" | "no-stats" => config.stats = name == "stats",
            "line-buffered" => config.buffer = BufferMode::Line,
            "block-buffered" => config.buffer = BufferMode::Block,
            "no-line-buffered" | "no-block-buffered" => config.buffer = BufferMode::Auto,
            "include-zero" | "no-include-zero" => config.include_zero = name == "include-zero",
            "no-config" => self.no_config = true,
            "after-context" | "before-context" | "context" => {
                let count = Some(number(name, &string()?)?);
                config.passthru = false;
                match name {
                    "after-context" => self.after = count,
                    "before-context" => self.before = count,
                    "context" => self.context = count,
                    _ => unreachable!(),
                }
            }
            "passthru" | "passthrough" => {
                config.passthru = true;
                self.after = None;
                self.before = None;
                self.context = None;
            }
            "context-separator" => {
                config.no_context_separator = false;
                config.context_separator = Some(unescape(&string()?));
            }
            "no-context-separator" => {
                config.context_separator = None;
                config.no_context_separator = true;
            }
            "field-match-separator" => config.field_match_separator = Some(unescape(&string()?)),
            "field-context-separator" => {
                config.field_context_separator = Some(unescape(&string()?));
            }
            "path-separator" => {
                let separator = unescape(&string()?);
                config.path_separator = match separator.as_slice() {
                    [] => None,
                    [byte] => Some(*byte),
                    _ => return Err("a path separator must be exactly one byte".into()),
                };
            }
            "replace" => config.replace = Some(string()?),
            "max-count" => config.max_count = Some(number(name, &string()?)?),
            "max-bytes" => {
                let value = string()?;
                config.max_bytes = Some(
                    value.parse().map_err(|_| format!("invalid value for --max-bytes: {value}"))?,
                );
            }
            "max-columns" => {
                let limit = number(name, &string()?)?;
                config.max_columns = (limit != 0).then_some(limit);
            }
            "max-columns-preview" | "no-max-columns-preview" => {
                config.max_columns_preview = name == "max-columns-preview";
            }
            "max-depth" | "maxdepth" => config.max_depth = Some(number(name, &string()?)?),
            "max-filesize" => config.max_filesize = Some(size(name, &string()?)?),
            "dfa-size-limit" => config.dfa_size_limit = Some(regex_limit(name, &string()?)?),
            "regex-size-limit" => config.regex_size_limit = Some(regex_limit(name, &string()?)?),
            "threads" => {
                let threads = number(name, &string()?)?;
                config.threads = (threads != 0).then_some(threads);
            }
            "color" => {
                let color = string()?;
                if !matches!(color.as_str(), "auto" | "never" | "always" | "ansi") {
                    return Err(format!("choice '{color}' is unrecognized"));
                }
                config.color = Some(color);
            }
            "colors" => config
                .palette
                .apply(&string()?)
                .map_err(|error| format!("error parsing flag --colors: {error}"))?,
            "hyperlink-format" => {
                config.hyperlink = string()?.parse().map_err(|error| {
                    format!(
                        "error parsing flag --hyperlink-format: invalid hyperlink format: {error}"
                    )
                })?
            }
            "hostname-bin" => config.hostname_bin = Some(next()?).filter(|path| !path.is_empty()),
            "debug" => config.diagnostics = Diagnostics::Debug,
            "trace" => config.diagnostics = Diagnostics::Trace,
            "encoding" => {
                let encoding = string()?;
                match encoding.as_str() {
                    "auto" => config.encoding = None,
                    "none" => config.encoding = Some(encoding),
                    _ if encoding_rs::Encoding::for_label_no_replacement(encoding.as_bytes())
                        .is_some() =>
                    {
                        config.encoding = Some(encoding);
                    }
                    _ => return Err(format!("unrecognized encoding: {encoding}")),
                }
            }
            "no-encoding" => config.encoding = None,
            "sort" | "sortr" => {
                let key = string()?;
                config.sort = match key.as_str() {
                    "none" => None,
                    "path" => Some((SortKey::Path, name == "sortr")),
                    "modified" => Some((SortKey::Modified, name == "sortr")),
                    "accessed" => Some((SortKey::Accessed, name == "sortr")),
                    "created" => Some((SortKey::Created, name == "sortr")),
                    _ => return Err(format!("choice '{key}' is unrecognized")),
                }
            }
            "sort-files" => config.sort = Some((SortKey::Path, false)),
            "no-sort-files" => config.sort = None,
            _ => return Err(format!("unsupported or unrecognized flag --{name}")),
        }
        Ok(())
    }

    fn finish(
        mut self,
        default_threads: impl FnOnce() -> Option<OsString>,
    ) -> Result<Config, String> {
        let mut config = self.config;
        if let Some(special) = self.special {
            config.action = special;
            return Ok(config);
        }

        if config.threads.is_none() {
            if let Some(value) = default_threads() {
                let value = value.to_string_lossy();
                let threads = value.parse::<usize>().map_err(|error| {
                    format!("invalid RIPGREP_THREADS value: {value:?}: {error}")
                })?;
                config.threads = (threads != 0).then_some(threads);
            }
        }

        config.no_ignore = config.no_ignore_dot
            && config.no_ignore_exclude
            && config.no_ignore_global
            && config.no_ignore_parent
            && config.no_ignore_vcs;
        config.before = self.before.or(self.context).unwrap_or(0);
        config.after = self.after.or(self.context).unwrap_or(0);
        config.column = self.column.unwrap_or(config.vimgrep);
        if config.vimgrep {
            config.with_heading = Some(false);
        }
        config.output = match config.output {
            Output::CountMatches if config.invert => Output::Count,
            Output::Count if config.only_matching => Output::CountMatches,
            output => output,
        };

        // The two glob flag families apply in this order even if the
        // insensitive patterns appeared first on the command line.
        config.globs.sort_by_key(|(_, insensitive)| *insensitive);
        if self.glob_case_insensitive {
            for (_, insensitive) in &mut config.globs {
                *insensitive = true;
            }
        }

        if config.action == Action::Search {
            if self.sources.is_empty() {
                let position = self
                    .inputs
                    .iter()
                    .position(|input| matches!(input, InputPath::Positional(_)))
                    .ok_or("ripgrep requires at least one pattern to execute a search")?;
                let InputPath::Positional(pattern) = self.inputs.remove(position) else {
                    unreachable!("position only matches positional arguments");
                };
                config
                    .patterns
                    .push(pattern.into_string().map_err(|_| "pattern given is not valid UTF-8")?);
            } else {
                let (patterns, stdin_consumed) = read_patterns(self.sources)?;
                config.patterns = patterns;
                config.stdin_consumed = stdin_consumed;
            }
        }
        if matches!(config.action, Action::Search | Action::Files) {
            // A single positional root cannot duplicate stdin unless a
            // pattern source has already used it. Leave that diagnostic
            // and all list expansion to the general path reader.
            if !config.stdin_consumed
                && matches!(self.inputs.as_slice(), [InputPath::Positional(_)])
            {
                let Some(InputPath::Positional(path)) = self.inputs.pop() else {
                    unreachable!()
                };
                config.roots = vec![path.into()];
            } else {
                read_paths(&mut config, self.inputs)?;
            }
        }
        Ok(config)
    }
}

fn short_flag(short: char) -> Option<&'static str> {
    Some(match short {
        '0' => "null",
        '.' => "hidden",
        'a' => "text",
        'A' => "after-context",
        'b' => "byte-offset",
        'B' => "before-context",
        'c' => "count",
        'C' => "context",
        'd' => "max-depth",
        'e' => "regexp",
        'E' => "encoding",
        'f' => "file",
        'F' => "fixed-strings",
        'g' => "glob",
        'G' => "glob-not",
        'h' => "help",
        'H' => "with-filename",
        'i' => "ignore-case",
        'I' => "no-filename",
        'j' => "threads",
        'l' => "files-with-matches",
        'L' => "follow",
        'm' => "max-count",
        'n' => "line-number",
        'N' => "no-line-number",
        'o' => "only-matching",
        'q' => "quiet",
        'r' => "replace",
        's' => "case-sensitive",
        'S' => "smart-case",
        't' => "type",
        'T' => "type-not",
        'u' => "unrestricted",
        'U' => "multiline",
        'v' => "invert-match",
        'V' => "version",
        'w' => "word-regexp",
        'x' => "line-regexp",
        'M' => "max-columns",
        'p' => "pretty",
        'P' => "pcre2",
        'z' => "search-zip",
        _ => return None,
    })
}

fn set_all_ignore(config: &mut Config, disable: bool) {
    config.no_ignore_dot = disable;
    config.no_ignore_exclude = disable;
    config.no_ignore_global = disable;
    config.no_ignore_parent = disable;
    config.no_ignore_vcs = disable;
}

fn number(flag: &str, value: &str) -> Result<usize, String> {
    value.parse().map_err(|error| format!("invalid value for --{flag}: {value:?}: {error}"))
}

fn size(flag: &str, value: &str) -> Result<u64, String> {
    let digits = value.as_bytes().iter().take_while(|byte| byte.is_ascii_digit()).count();
    let (number, suffix) = value.split_at(digits);
    let invalid = || {
        format!("error parsing flag --{flag}: invalid size: invalid format for size '{value}', which should be a non-empty sequence of digits followed by an optional 'K', 'M' or 'G' suffix")
    };
    if number.is_empty() {
        return Err(invalid());
    }
    let number = number.parse::<u64>().map_err(|error| {
        format!("error parsing flag --{flag}: invalid size: invalid integer found in size '{value}': {error}")
    })?;
    let factor = match suffix {
        "" => 1,
        "K" => 1 << 10,
        "M" => 1 << 20,
        "G" => 1 << 30,
        _ => return Err(invalid()),
    };
    number.checked_mul(factor).ok_or_else(|| {
        format!("error parsing flag --{flag}: invalid size: size too big in '{value}'")
    })
}

fn regex_limit(flag: &str, value: &str) -> Result<usize, String> {
    usize::try_from(size(flag, value)?)
        .map_err(|_| format!("error parsing flag --{flag}: size is too big"))
}

fn unescape(value: &str) -> Vec<u8> {
    let mut bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    while let Some((&byte, rest)) = bytes.split_first() {
        bytes = rest;
        if byte == b'\\' {
            match bytes {
                [b'0', rest @ ..] => {
                    output.push(0);
                    bytes = rest;
                    continue;
                }
                [b'n', rest @ ..] => {
                    output.push(b'\n');
                    bytes = rest;
                    continue;
                }
                [b'r', rest @ ..] => {
                    output.push(b'\r');
                    bytes = rest;
                    continue;
                }
                [b't', rest @ ..] => {
                    output.push(b'\t');
                    bytes = rest;
                    continue;
                }
                [b'\\', rest @ ..] => {
                    output.push(b'\\');
                    bytes = rest;
                    continue;
                }
                [b'x', a, b, rest @ ..] if a.is_ascii_hexdigit() && b.is_ascii_hexdigit() => {
                    let high = (*a as char).to_digit(16).unwrap();
                    let low = (*b as char).to_digit(16).unwrap();
                    output.push((high * 16 + low) as u8);
                    bytes = rest;
                    continue;
                }
                _ => {}
            }
        }
        output.push(byte);
    }
    output
}

fn read_patterns(sources: Vec<PatternSource>) -> Result<(Vec<String>, bool), String> {
    let mut patterns = Vec::<String>::new();
    let mut seen = None::<HashSet<String>>;
    let mut stdin_consumed = false;
    let mut add = |pattern: String| {
        // A sorted word list needs no second owning copy or hash table.
        // At the first inversion seed the ordinary membership index with
        // every previous unique entry, including earlier -e/-f sources.
        if seen.is_none() {
            match patterns.last().map(|last| last.cmp(&pattern)) {
                Some(std::cmp::Ordering::Equal) => return,
                Some(std::cmp::Ordering::Greater) => {
                    seen = Some(patterns.iter().cloned().collect());
                }
                _ => {}
            }
        }
        if let Some(index) = &mut seen {
            if index.contains(&pattern) {
                return;
            }
            index.insert(pattern.clone());
        }
        patterns.push(pattern);
    };

    for source in sources {
        match source {
            PatternSource::Argument(pattern) => add(pattern),
            PatternSource::File(path) if path == Path::new("-") => {
                if stdin_consumed {
                    return Err(
                        "error reading -f/--file from stdin: stdin has already been consumed"
                            .into(),
                    );
                }
                stdin_consumed = true;
                for line in io::stdin().lock().lines() {
                    add(line.map_err(|error| format!("stdin: {error}"))?);
                }
            }
            PatternSource::File(path) => {
                let file =
                    File::open(&path).map_err(|error| format!("{}: {error}", path.display()))?;
                for line in BufReader::new(file).lines() {
                    add(line.map_err(|error| format!("{}: {error}", path.display()))?);
                }
            }
        }
    }
    Ok((patterns, stdin_consumed))
}

fn read_paths(config: &mut Config, inputs: Vec<InputPath>) -> Result<(), String> {
    if config.stdin_consumed && inputs.iter().any(InputPath::is_stdin) {
        return Err("error: attempted to read patterns or input file paths from stdin while also searching stdin".into());
    }
    let mut stdin_consumed = config.stdin_consumed;
    let has_lists = inputs.iter().any(|input| matches!(input, InputPath::List { .. }));
    for input in inputs {
        match input {
            InputPath::Positional(path) => add_path(&mut config.roots, path, &mut stdin_consumed)?,
            InputPath::List { path, terminator } => {
                let flag = if terminator == 0 { "--in0" } else { "--in" };
                if path == Path::new("-") {
                    if stdin_consumed {
                        return Err(format!("error: attempted to read {flag} from stdin: stdin has already been consumed"));
                    }
                    stdin_consumed = true;
                    config.stdin_consumed = true;
                    read_path_list(
                        io::stdin().lock(),
                        "stdin",
                        terminator,
                        &mut config.roots,
                        &mut stdin_consumed,
                    )?;
                } else {
                    let source = path.display().to_string();
                    let file = File::open(&path).map_err(|error| format!("{source}: {error}"))?;
                    read_path_list(
                        BufReader::new(file),
                        &source,
                        terminator,
                        &mut config.roots,
                        &mut stdin_consumed,
                    )?;
                }
            }
        }
    }
    if has_lists && config.roots.is_empty() {
        return Err("when --in or --in0 are used, ripgrep requires at least one path".into());
    }
    Ok(())
}

fn read_path_list(
    mut input: impl BufRead,
    source: &str,
    terminator: u8,
    paths: &mut Vec<PathBuf>,
    stdin_consumed: &mut bool,
) -> Result<(), String> {
    let mut path = Vec::new();
    loop {
        path.clear();
        let count = input
            .read_until(terminator, &mut path)
            .map_err(|error| format!("{source}: {error}"))?;
        if count == 0 {
            return Ok(());
        }
        if path.last() == Some(&terminator) {
            path.pop();
            if terminator == b'\n' && path.last() == Some(&b'\r') {
                path.pop();
            }
        }
        if terminator == b'\n' && path.contains(&0) {
            return Err(format!(
                "{source}: file contains a NUL byte, did you intend to use --in0 instead of --in?"
            ));
        }
        let path = os_argument(&path).map_err(|error| format!("{source}: {error}"))?;
        add_path(paths, path, stdin_consumed)?;
    }
}

fn add_path(
    paths: &mut Vec<PathBuf>,
    path: OsString,
    stdin_consumed: &mut bool,
) -> Result<(), String> {
    if path == "-" {
        if *stdin_consumed {
            return Err(
                "error: attempted to read from stdin: stdin has already been consumed".into()
            );
        }
        *stdin_consumed = true;
    }
    paths.push(path.into());
    Ok(())
}

fn config_arguments(path: &Path) -> (Vec<OsString>, Vec<String>) {
    let mut args = Vec::new();
    let mut warnings = Vec::new();
    let read_error = |error| {
        format!(
            "failed to read the file specified in RIPGREP_CONFIG_PATH: {}: {error}",
            path.display()
        )
    };
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) => return (args, vec![read_error(error)]),
    };
    for (line_number, line) in BufReader::new(file).split(b'\n').enumerate() {
        let line = match line {
            Ok(line) => line,
            Err(error) => return (Vec::new(), vec![read_error(error)]),
        };
        let line = match std::str::from_utf8(&line) {
            Ok(line) => line.trim().as_bytes(),
            Err(_) => line.trim_ascii(),
        };
        if line.is_empty() || line.starts_with(b"#") {
            continue;
        }
        match os_argument(line) {
            Ok(arg) => args.push(arg),
            Err(error) => warnings.push(format!("{}:{}: {error}", path.display(), line_number + 1)),
        }
    }
    (args, warnings)
}

#[cfg(unix)]
fn os_argument(line: &[u8]) -> Result<OsString, std::str::Utf8Error> {
    use std::os::unix::ffi::OsStrExt;
    Ok(std::ffi::OsStr::from_bytes(line).to_owned())
}

#[cfg(not(unix))]
fn os_argument(line: &[u8]) -> Result<OsString, std::str::Utf8Error> {
    std::str::from_utf8(line).map(OsString::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn parse(args: &[&str]) -> Result<Config, String> {
        parse_with_environment(args.iter().map(OsString::from), || None, || None)
    }

    #[test]
    fn clustered_options_and_literal_positionals() {
        let config = parse(&["-niFe=foo", "-B2", "--", "--hidden", "-"]).unwrap();
        assert_eq!(config.patterns, ["foo"]);
        assert_eq!(config.roots, [PathBuf::from("--hidden"), PathBuf::from("-")]);
        assert_eq!(config.case, Case::Insensitive);
        assert_eq!(config.line_number, Some(true));
        assert!(config.fixed);
        assert!(!config.hidden);
        assert_eq!((config.before, config.after), (2, 0));
        assert_eq!(parse(&["--", "-d"]).unwrap().patterns, ["-d"]);
        assert_eq!(parse(&["-e", "--"]).unwrap().patterns, ["--"]);
    }

    #[test]
    fn output_and_context_precedence() {
        let config = parse(&["-B1", "-A0", "-C3", "-B2", "-c", "-o", "foo"]).unwrap();
        assert_eq!((config.before, config.after), (2, 0));
        assert_eq!(config.output, Output::CountMatches);
        assert_eq!(parse(&["--count-matches", "-v", "foo"]).unwrap().output, Output::Count);
        assert_eq!(
            parse(&["--files", "-l", "--type-list", "foo"]).unwrap().action,
            Action::TypeList
        );
        assert_eq!(parse(&["-c", "--no-json", "foo"]).unwrap().output, Output::Count);
        assert_eq!(parse(&["--json", "--no-json", "foo"]).unwrap().output, Output::Normal);
    }

    #[test]
    fn passthru_and_context_options_override_each_other() {
        let passthru = parse(&["-C2", "--passthrough", "foo"]).unwrap();
        assert!(passthru.passthru);
        assert_eq!((passthru.before, passthru.after), (0, 0));

        let limited = parse(&["-C2", "--passthru", "-A4", "foo"]).unwrap();
        assert!(!limited.passthru);
        assert_eq!((limited.before, limited.after), (0, 4));
    }

    #[test]
    fn stop_on_nonmatch_and_multiline_are_ordered_flags() {
        let multiline = parse(&["--stop-on-nonmatch", "-U", "foo"]).unwrap();
        assert!(multiline.multiline);
        assert!(!multiline.stop_on_nonmatch);

        let stop = parse(&["-U", "--stop-on-nonmatch", "--no-multiline", "foo"]).unwrap();
        assert!(!stop.multiline);
        assert!(stop.stop_on_nonmatch);
    }

    #[test]
    fn regex_limits_accept_binary_size_suffixes_and_zero() {
        let limits = parse(&["--regex-size-limit=1M", "--dfa-size-limit", "0K", "foo"]).unwrap();
        assert_eq!(limits.regex_size_limit, Some(1024 * 1024));
        assert_eq!(limits.dfa_size_limit, Some(0));
        assert!(parse(&["--regex-size-limit=18446744073709551615G", "foo"]).is_err());
    }

    #[test]
    fn flag_negations_and_conflicting_matching_modes() {
        let config = parse(&[
            "-iSxw",
            "-U",
            "--no-multiline",
            "-a",
            "--no-binary",
            "--crlf",
            "--null-data",
            "--vimgrep",
            "--heading",
            "--no-column",
            "foo",
        ])
        .unwrap();
        assert_eq!(config.case, Case::Smart);
        assert!(config.word);
        assert!(!config.whole_line);
        assert!(!config.multiline);
        assert!(!config.text);
        assert!(!config.binary);
        assert!(config.null_data);
        assert!(!config.crlf);
        assert_eq!(config.with_heading, Some(false));
        assert!(!config.column);
    }

    #[test]
    fn ignore_flags_and_globs_apply_their_own_precedence() {
        let config =
            parse(&["-uu", "--ignore-dot", "--iglob=*.RS", "-Gx", "-g", "y", "foo"]).unwrap();
        assert!(config.hidden);
        assert!(config.no_ignore_vcs);
        assert!(!config.no_ignore_dot);
        assert!(!config.no_ignore);
        assert_eq!(
            config.globs,
            [("!x".into(), false), ("y".into(), false), ("*.RS".into(), true)]
        );
        assert!(parse(&["-uuuu", "foo"]).is_err());
    }

    #[test]
    fn configuration_is_prepended_and_cli_can_opt_out() {
        let mut config = tempfile::NamedTempFile::new().unwrap();
        config.write_all(b" # comment\r\n--ignore-case\n-C3\n--glob=with space\n\n").unwrap();
        let config_path = || Some(config.path().as_os_str().to_owned());
        let default_threads = || Some("8".into());
        let result = parse_with_environment(
            ["--case-sensitive", "-A0", "-j2", "foo"].map(OsString::from),
            config_path,
            default_threads,
        )
        .unwrap();

        assert_eq!(result.case, Case::Sensitive);
        assert_eq!((result.before, result.after), (3, 0));
        assert_eq!(result.globs, [("with space".into(), false)]);
        assert_eq!(result.threads, Some(2));
        assert_eq!(
            parse_with_environment(
                ["--no-config", "foo"].map(OsString::from),
                || panic!("configuration should not be requested"),
                default_threads,
            )
            .unwrap()
            .threads,
            Some(8)
        );

        for flag in ["--help", "--version", "--pcre2-version"] {
            assert!(parse_with_environment(
                [flag].map(OsString::from),
                || panic!("help and version do not read configuration"),
                || panic!("help and version do not read environment"),
            )
            .is_ok());
        }
    }

    #[test]
    fn ordered_pattern_sources_preserve_first_occurrence_after_inversion() {
        let mut f = tempfile::NamedTempFile::new().unwrap();
        f.write_all(b"alpha\r\nalpha\nbeta\ndelta\n").unwrap();
        let (patterns, _) = read_patterns(vec![
            PatternSource::Argument(String::new()),
            PatternSource::File(f.path().to_owned()),
            PatternSource::Argument("alpha".into()),
            PatternSource::Argument("charlie".into()),
            PatternSource::File(f.path().to_owned()),
        ])
        .unwrap();
        assert_eq!(patterns, ["", "alpha", "beta", "delta", "charlie"]);
    }

    #[test]
    fn pattern_files_preserve_precedence_and_do_not_treat_path_as_pattern() {
        let mut patterns = tempfile::NamedTempFile::new().unwrap();
        patterns.write_all(b"foo\r\n\nbar\nfoo\n").unwrap();
        let args =
            vec!["-ebar".into(), "-f".into(), patterns.path().as_os_str().into(), "path".into()];
        let config = parse_with_environment(args, || None, || None).unwrap();
        assert_eq!(config.patterns, ["bar", "foo", ""]);
        assert_eq!(config.roots, [PathBuf::from("path")]);
        assert!(parse(&["-e", "foo", "-", "-"]).is_err());
        assert!(parse(&["--files", "-f", "nonexistent"]).is_ok());
    }

    #[test]
    fn limits_and_byte_separator_values() {
        let config =
            parse(&["--maxdepth=2", "--max-filesize", "50K", "--path-separator", r"\xFF", "foo"])
                .unwrap();
        assert_eq!(config.max_depth, Some(2));
        assert_eq!(config.max_filesize, Some(50 * 1024));
        assert_eq!(config.path_separator, Some(255));
        assert_eq!(parse(&["--path-separator=", "foo"]).unwrap().path_separator, None);
        assert!(parse(&["--encoding=replacement", "foo"]).is_err());
        assert!(parse(&["--path-separator", "é", "foo"]).is_err());
        assert!(parse(&["--json=false", "foo"]).is_err());
        assert!(parse(&["--max-filesize", "18446744073709551615G", "foo"]).is_err());
        assert!(parse(&["--sort=unexpected", "foo"]).is_err());
        assert!(parse(&["--engine=missing", "foo"]).is_err());
    }

    #[test]
    fn engine_selection_uses_last_flag() {
        let default = parse(&["-P", "--engine=auto", "--no-pcre2", "foo"]).unwrap();
        assert_eq!(default.engine, RegexEngine::Default);
        let pcre2 = parse(&["--engine=auto", "--pcre2", "foo"]).unwrap();
        assert_eq!(pcre2.engine, RegexEngine::Pcre2);
        let auto = parse(&["-P", "--engine=auto", "foo"]).unwrap();
        assert_eq!(auto.engine, RegexEngine::Auto);
    }

    #[test]
    fn output_limits_sorting_and_buffering_use_last_setting() {
        let config = parse(&[
            "-M7",
            "--max-columns-preview",
            "--no-max-columns-preview",
            "--include-zero",
            "--line-buffered",
            "--block-buffered",
            "--sortr=modified",
            "foo",
        ])
        .unwrap();
        assert_eq!(config.max_columns, Some(7));
        assert!(!config.max_columns_preview);
        assert!(config.include_zero);
        assert_eq!(config.buffer, BufferMode::Block);
        assert_eq!(config.sort, Some((SortKey::Modified, true)));

        let config = parse(&[
            "--no-block-buffered",
            "--no-include-zero",
            "--sort=created",
            "-M9",
            "-M0",
            "foo",
        ])
        .unwrap();
        assert_eq!(config.buffer, BufferMode::Auto);
        assert_eq!(config.sort, Some((SortKey::Created, false)));
        assert_eq!(config.max_columns, None);
        assert!(!config.include_zero);
    }

    #[test]
    fn separators_preserve_arbitrary_escaped_bytes() {
        let config = parse(&[
            r"--field-match-separator=\t",
            r"--field-context-separator=\x00",
            r"--context-separator=\xFF",
            "foo",
        ])
        .unwrap();
        assert_eq!(config.field_match_separator.as_deref(), Some(&b"\t"[..]));
        assert_eq!(config.field_context_separator.as_deref(), Some(&b"\0"[..]));
        assert_eq!(config.context_separator.as_deref(), Some(&b"\xff"[..]));
    }

    #[test]
    fn preprocessors_and_decompression_are_mutually_exclusive() {
        let config = parse(&["-z", "--pre=command", "--pre-glob=*.p", "foo"]).unwrap();
        assert_eq!(config.preprocessor, Some("command".into()));
        assert_eq!(config.pre_globs, ["*.p"]);
        assert!(!config.search_zip);

        let config = parse(&["--pre=command", "-z", "--no-search-zip", "foo"]).unwrap();
        assert_eq!(config.preprocessor, None);
        assert!(!config.search_zip);

        let config = parse(&["-z", "--pre=", "foo"]).unwrap();
        assert_eq!(config.preprocessor, None);
        assert!(config.search_zip);
    }

    #[test]
    fn pretty_output_defaults_are_overridable() {
        let pretty = parse(&["-p", "foo"]).unwrap();
        assert_eq!(pretty.color.as_deref(), Some("always"));
        assert_eq!(pretty.with_heading, Some(true));
        assert_eq!(pretty.line_number, Some(true));

        let overrides = parse(&["-pN", "--color=never", "--no-heading", "foo"]).unwrap();
        assert_eq!(overrides.color.as_deref(), Some("never"));
        assert_eq!(overrides.with_heading, Some(false));
        assert_eq!(overrides.line_number, Some(false));
    }

    #[test]
    fn path_list_order_and_terminators() {
        let mut lines = tempfile::NamedTempFile::new().unwrap();
        lines.write_all(b"first\r\nsecond file\nthird\r").unwrap();
        let mut records = tempfile::NamedTempFile::new().unwrap();
        records.write_all(b"fourth\0fifth\nfile\0").unwrap();
        let config = parse_with_environment(
            [
                "--in".into(),
                lines.path().as_os_str().to_owned(),
                "pattern".into(),
                "explicit".into(),
                "--in0".into(),
                records.path().as_os_str().to_owned(),
            ],
            || None,
            || None,
        )
        .unwrap();
        assert_eq!(config.patterns, ["pattern"]);
        assert_eq!(
            config.roots,
            ["first", "second file", "third\r", "explicit", "fourth", "fifth\nfile"]
                .map(PathBuf::from)
        );
        let invalid = parse(&["--files", "--in", records.path().to_str().unwrap()]).unwrap_err();
        assert!(invalid.contains("did you intend to use --in0"));
        let empty = tempfile::NamedTempFile::new().unwrap();
        assert!(parse(&["--files", "--in", empty.path().to_str().unwrap()]).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_argv_and_config_paths_are_preserved() {
        use std::os::unix::ffi::OsStringExt;

        let path = OsString::from_vec(b"file-\xff".to_vec());
        let check = |candidate: &OsString| assert_eq!(*candidate, path);
        let config =
            parse_with_environment(["foo".into(), path.clone()], || None, || None).unwrap();
        check(&config.roots[0].as_os_str().to_owned());

        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"file-\xff\n").unwrap();
        let config = parse_with_environment(
            ["-efoo".into()],
            || Some(file.path().as_os_str().to_owned()),
            || None,
        )
        .unwrap();
        check(&config.roots[0].as_os_str().to_owned());
    }
}
