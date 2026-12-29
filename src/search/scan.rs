use std::collections::HashSet;
use std::io::{self, BufRead};
use std::ops::{ControlFlow, Range};

use aho_corasick::{AhoCorasick, MatchKind};
use memchr::{memchr, memchr_iter, memmem};
use regex_automata::{meta::Regex, Input};
use regex_syntax::ast::{self, Ast, ClassSetItem};
use regex_syntax::hir::{literal::Extractor, translate::TranslatorBuilder, HirKind};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MatchCase {
    #[default]
    Sensitive,
    Insensitive,
    Smart,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PatternOptions {
    pub fixed: bool,
    pub case: MatchCase,
    pub word: bool,
    pub whole_line: bool,
    pub multiline: bool,
    pub dotall: bool,
    pub unicode: bool,
    pub crlf: bool,
}

impl Default for PatternOptions {
    fn default() -> Self {
        Self {
            fixed: false,
            case: MatchCase::Sensitive,
            word: false,
            whole_line: false,
            multiline: false,
            dotall: false,
            unicode: true,
            crlf: false,
        }
    }
}

/// Regular expression strategy. The default engine has bounded compilation
/// and avoids backtracking; advanced PCRE2 expressions require a build feature.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RegexEngine {
    #[default]
    Default,
    Auto,
    Pcre2,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct RegexLimits {
    pub(super) compiled: Option<usize>,
    pub(super) dfa: Option<usize>,
}

#[derive(Clone, Debug)]
enum LiteralFinder {
    Single(memmem::Finder<'static>),
    Dictionary(AhoCorasick),
    EqualWidth(PrefixDictionary),
}

impl LiteralFinder {
    fn first(&self, input: &[u8]) -> Option<Range<usize>> {
        match self {
            Self::Single(finder) => {
                finder.find(input).map(|start| start..start + finder.needle().len())
            }
            Self::Dictionary(finder) => finder.find(input).map(|found| found.start()..found.end()),
            Self::EqualWidth(finder) => finder.find(input, 0),
        }
    }
}

/// Equal-width literals with a long shared byte prefix need only one
/// prefix scan. Each candidate has a single possible end, so both span
/// and leftmost-first precedence are the same as the general dictionary.
#[derive(Clone, Debug)]
struct PrefixDictionary {
    prefix: memmem::Finder<'static>,
    width: usize,
    suffixes: Suffixes,
}

// Every lookup within one dictionary has the same byte width. Padding
// therefore cannot alias a shorter key, even for embedded NUL bytes.
#[derive(Clone, Debug)]
enum Suffixes {
    Inline(HashSet<[u8; 16]>),
    Long(HashSet<Box<[u8]>>),
}

impl Suffixes {
    fn key(bytes: &[u8]) -> [u8; 16] {
        let mut key = [0; 16];
        key[..bytes.len()].copy_from_slice(bytes);
        key
    }

    fn contains(&self, bytes: &[u8]) -> bool {
        match self {
            Self::Inline(keys) => keys.contains(&Self::key(bytes)),
            Self::Long(keys) => keys.contains(bytes),
        }
    }
}

impl PrefixDictionary {
    fn new(patterns: &[String]) -> Option<Self> {
        if patterns.len() < 32 {
            return None;
        }
        let first = patterns.first()?.as_bytes();
        // Bound the bytes rechecked at each false candidate. Longer needles
        // use the automaton's linear scan even when they share a prefix.
        if first.len() > 64 {
            return None;
        }
        let mut prefix_len = first.len();
        for needle in &patterns[1..] {
            if needle.len() != first.len() {
                return None;
            }
            prefix_len = first[..prefix_len]
                .iter()
                .zip(needle.as_bytes())
                .take_while(|(a, b)| a == b)
                .count();
            if prefix_len < 8 {
                return None;
            }
        }
        // A unique first byte prevents false prefix candidates from
        // overlapping the next one and forcing a rescan.
        if first[1..prefix_len].contains(&first[0]) {
            return None;
        }
        Some(Self {
            prefix: memmem::Finder::new(&first[..prefix_len]).into_owned(),
            width: first.len(),
            suffixes: {
                let tails = patterns.iter().map(|needle| &needle.as_bytes()[prefix_len..]);
                if first.len() - prefix_len <= 16 {
                    Suffixes::Inline(tails.map(Suffixes::key).collect())
                } else {
                    Suffixes::Long(tails.map(Box::from).collect())
                }
            },
        })
    }

    fn find(&self, input: &[u8], mut position: usize) -> Option<Range<usize>> {
        let last = input.len().checked_sub(self.width)?;
        let prefix_len = self.prefix.needle().len();
        while position <= last {
            let end_of_prefixes = last + prefix_len;
            let start = position + self.prefix.find(&input[position..end_of_prefixes])?;
            let end = start + self.width;
            if self.suffixes.contains(&input[start + prefix_len..end]) {
                return Some(start..end);
            }
            position = start + prefix_len;
        }
        None
    }

    fn find_iter<'a>(&'a self, input: &'a [u8]) -> impl Iterator<Item = Range<usize>> + 'a {
        let mut position = 0;
        std::iter::from_fn(move || {
            let found = self.find(input, position)?;
            position = found.end;
            Some(found)
        })
    }
}

#[derive(Clone, Debug)]
enum Engine {
    Never,
    Literals {
        matcher: LiteralFinder,
        matches_terminator: bool,
    },
    Regex {
        matcher: Regex,
        candidates: Option<LiteralFinder>,
        record_local_count: bool,
        matches_terminator: bool,
    },
    #[cfg(feature = "search-pcre2")]
    Pcre2(pcre2::bytes::Regex),
}

#[derive(Clone, Debug)]
pub struct Matcher {
    engine: Engine,
    multiline: bool,
}

impl Matcher {
    pub fn compile(patterns: &[String], options: &PatternOptions) -> Result<Self, String> {
        Self::compile_with_engine(patterns, options, RegexEngine::Default, b'\n')
    }

    pub fn compile_with_engine(
        patterns: &[String],
        options: &PatternOptions,
        engine: RegexEngine,
        terminator: u8,
    ) -> Result<Self, String> {
        Self::compile_with_limits(patterns, options, engine, terminator, RegexLimits::default())
    }

    pub(super) fn compile_with_limits(
        patterns: &[String],
        options: &PatternOptions,
        engine: RegexEngine,
        terminator: u8,
        limits: RegexLimits,
    ) -> Result<Self, String> {
        let attempt = || Self::default_engine(patterns, options, terminator, limits);
        let compiled = match engine {
            RegexEngine::Default => attempt()?,
            RegexEngine::Pcre2 => Self::pcre_engine(patterns, options, terminator)?,
            RegexEngine::Auto => match attempt() {
                Ok(compiled) => compiled,
                Err(default_error) if cfg!(feature = "search-pcre2") => {
                    Self::pcre_engine(patterns, options, terminator).map_err(|pcre_error| {
                        format!("default regex engine: {default_error}\nPCRE2: {pcre_error}")
                    })?
                }
                Err(error) => return Err(error),
            },
        };
        Ok(Self { engine: compiled, multiline: options.multiline })
    }

    fn default_engine(
        patterns: &[String],
        options: &PatternOptions,
        terminator: u8,
        limits: RegexLimits,
    ) -> Result<Engine, String> {
        if patterns.is_empty() {
            return Ok(Engine::Never);
        }
        let literals = options.fixed
            || patterns.iter().all(|pattern| !pattern.contains(regex_syntax::is_meta_character));
        // A plain literal has no regex syntax to parse. Its Unicode case
        // facts come directly from the pattern instead of a generated AST.
        if literals
            && match options.case {
                MatchCase::Sensitive => true,
                MatchCase::Insensitive => false,
                MatchCase::Smart => {
                    patterns.iter().any(|pattern| pattern.chars().any(char::is_uppercase))
                }
            }
            && !options.whole_line
            && !options.word
            && patterns.iter().all(|pattern| !pattern.is_empty())
        {
            if !options.multiline {
                for pattern in patterns {
                    reject_line_terminator(pattern.as_bytes(), terminator, options.crlf)?;
                }
            }
            let matches_terminator = options.multiline
                && patterns.iter().any(|pattern| pattern.as_bytes().contains(&terminator));
            let matcher = match patterns {
                [needle] => {
                    LiteralFinder::Single(memmem::Finder::new(needle.as_bytes()).into_owned())
                }
                _ => match PrefixDictionary::new(patterns) {
                    Some(dictionary) => LiteralFinder::EqualWidth(dictionary),
                    None => LiteralFinder::Dictionary(
                        AhoCorasick::builder()
                            .match_kind(MatchKind::LeftmostFirst)
                            .build(patterns)
                            .map_err(|error| error.to_string())?,
                    ),
                },
            };
            return Ok(Engine::Literals { matcher, matches_terminator });
        }
        let mut expression = patterns
            .iter()
            .map(|pattern| {
                let pattern = if options.fixed { regex::escape(pattern) } else { pattern.clone() };
                format!("(?:{pattern})")
            })
            .collect::<Vec<_>>()
            .join("|");
        let mut syntax =
            ast::parse::Parser::new().parse(&expression).map_err(|error| error.to_string())?;
        let insensitive = match options.case {
            MatchCase::Sensitive => false,
            MatchCase::Insensitive => true,
            MatchCase::Smart => {
                ast::visit(&syntax, LiteralFacts::default())?.ignore_case(options.case)
            }
        };
        if options.whole_line || options.word {
            expression = if options.whole_line {
                format!("^(?:{expression})$")
            } else {
                format!(r"\b{{start-half}}(?:{expression})\b{{end-half}}")
            };
            syntax =
                ast::parse::Parser::new().parse(&expression).map_err(|error| error.to_string())?;
        }
        let hir = TranslatorBuilder::new()
            .utf8(false)
            .multi_line(true)
            .crlf(options.crlf)
            .unicode(options.unicode)
            .dot_matches_new_line(options.multiline && options.dotall)
            .case_insensitive(insensitive)
            .build()
            .translate(&expression, &syntax)
            .map_err(|error| error.to_string())?;
        if !options.multiline {
            let mut nodes = vec![&hir];
            while let Some(node) = nodes.pop() {
                if let HirKind::Literal(literal) = node.kind() {
                    reject_line_terminator(&literal.0, terminator, options.crlf)?;
                }
                nodes.extend(node.kind().subs());
            }
        }
        let matches_terminator = options.multiline && hir_may_match_byte(&hir, terminator);
        // A finite prefix set is required by every match, even in the presence
        // of anchors or Unicode. It can rule out complete records without
        // treating the buffer as a single regex haystack.
        let candidates = if options.multiline {
            None
        } else {
            let sequence = Extractor::new().extract(&hir);
            sequence
                .literals()
                .filter(|literals| {
                    !literals.is_empty()
                        && literals.iter().all(|literal| literal.as_bytes().len() >= 2)
                })
                .and_then(|literals| {
                    if let [literal] = literals {
                        return Some(LiteralFinder::Single(
                            memmem::Finder::new(literal.as_bytes()).into_owned(),
                        ));
                    }
                    AhoCorasick::builder()
                        .match_kind(MatchKind::LeftmostFirst)
                        .build(literals.iter().map(|literal| literal.as_bytes()))
                        .ok()
                        .map(LiteralFinder::Dictionary)
                })
        };
        let record_local_count = candidates.is_some()
            && hir.properties().look_set().is_empty()
            && hir.properties().minimum_len().is_some_and(|length| length != 0)
            && !hir_may_match_byte(&hir, terminator);
        // A mandatory suffix can also locate a candidate *record*. It
        // cannot locate the start of the match, so never enable the count
        // scanner's prefix-based cursor advance for a suffix.
        let candidates = candidates.or_else(|| {
            if options.multiline {
                return None;
            }
            let HirKind::Concat(parts) = hir.kind() else { return None };
            let HirKind::Literal(tail) = parts.last()?.kind() else { return None };
            (tail.0.len() >= 2)
                .then(|| LiteralFinder::Single(memmem::Finder::new(&tail.0).into_owned()))
        });
        let mut config = Regex::config()
            .line_terminator(if options.multiline { b'\n' } else { terminator })
            .utf8_empty(false)
            .nfa_size_limit(Some(limits.compiled.unwrap_or(10 * 1024 * 1024)));
        if let Some(limit) = limits.dfa {
            config = config.hybrid_cache_capacity(limit);
        }
        Regex::builder()
            .configure(config)
            .build_from_hir(&hir)
            .map(|matcher| Engine::Regex {
                matcher,
                candidates,
                matches_terminator,
                record_local_count,
            })
            .map_err(|error| match error.size_limit() {
                Some(limit) => format!("compiled regex exceeds size limit of {limit}"),
                None => error.to_string(),
            })
    }

    pub(super) fn may_match_across_records(&self) -> bool {
        self.multiline
            && match &self.engine {
                Engine::Never => false,
                Engine::Literals { matches_terminator, .. }
                | Engine::Regex { matches_terminator, .. } => *matches_terminator,
                #[cfg(feature = "search-pcre2")]
                Engine::Pcre2(_) => true,
            }
    }

    pub(super) fn has_prefilter(&self) -> bool {
        matches!(&self.engine, Engine::Literals { .. } | Engine::Regex { candidates: Some(_), .. })
    }

    #[cfg(unix)]
    pub(super) fn excludes_file(&self, bytes: &[u8]) -> bool {
        self.has_prefilter() && !self.multiline && self.candidate_start(bytes).is_none()
    }

    #[cfg(target_os = "linux")]
    pub(super) fn required_finder(&self) -> Option<&memmem::Finder<'static>> {
        if self.multiline {
            return None;
        }
        match &self.engine {
            Engine::Literals { matcher: LiteralFinder::Single(finder), .. }
            | Engine::Regex { candidates: Some(LiteralFinder::Single(finder)), .. }
                if (1..=256).contains(&finder.needle().len()) =>
            {
                Some(finder)
            }
            _ => None,
        }
    }

    fn candidate_start(&self, input: &[u8]) -> Option<usize> {
        match &self.engine {
            Engine::Literals { matcher, .. } => matcher.first(input).map(|span| span.start),
            Engine::Regex { candidates: Some(candidates), .. } => {
                candidates.first(input).map(|span| span.start)
            }
            _ => None,
        }
    }

    /// A line-delimited literal cannot match across a record boundary.
    pub(super) fn plain_literal_matcher(
        &self,
    ) -> Option<impl Fn(&[u8], bool) -> (bool, bool) + '_> {
        let Engine::Literals { matcher, .. } = &self.engine else {
            return None;
        };
        if self.multiline {
            return None;
        }
        Some(move |bytes: &[u8], skip_binary: bool| {
            let probe_end = bytes.len().min(3);
            let (probe, rest) = bytes.split_at(probe_end);
            if skip_binary && memchr(0, probe).is_some() {
                return (false, true);
            }
            if skip_binary && memchr(0, rest).is_some() {
                // The decoder exposes its initial probe separately. A NUL in
                // the second chunk only leaves complete records from the first.
                let end = memchr::memrchr(b'\n', probe).map_or(0, |end| end + 1);
                let found = matcher.first(&probe[..end]).is_some();
                return (found, !found);
            }
            (matcher.first(bytes).is_some(), false)
        })
    }

    /// The file-listing printer needs only the existence of a selected record.
    /// A bounded overlap suffices for one literal that cannot span newlines.
    pub(super) fn short_literal(&self) -> Option<&memmem::Finder<'static>> {
        let Engine::Literals { matcher: LiteralFinder::Single(finder), .. } = &self.engine else {
            return None;
        };
        (!self.multiline && finder.needle().len() <= 64).then_some(finder)
    }

    fn supports_line_selection(&self) -> bool {
        !self.multiline
            && matches!(
                &self.engine,
                Engine::Never | Engine::Literals { .. } | Engine::Regex { .. }
            )
    }

    fn line_matches(&self, input: &[u8]) -> bool {
        match &self.engine {
            Engine::Never => false,
            Engine::Literals { matcher, .. } => matcher.first(input).is_some(),
            Engine::Regex { matcher, .. } => matcher.is_match(input),
            #[cfg(feature = "search-pcre2")]
            Engine::Pcre2(_) => unreachable!("line selection requires an infallible matcher"),
        }
    }

    #[cfg(feature = "search-pcre2")]
    fn pcre_engine(
        patterns: &[String],
        options: &PatternOptions,
        _terminator: u8,
    ) -> Result<Engine, String> {
        if patterns.is_empty() {
            return Ok(Engine::Never);
        }
        let mut facts = LiteralFacts::default();
        for ch in patterns.iter().flat_map(|pattern| pattern.chars()) {
            facts.literal(ch);
        }
        let flag = if facts.ignore_case(options.case) { "i" } else { "" };
        let patterns: Vec<_> = patterns
            .iter()
            .map(|pattern| {
                let pattern = if options.fixed { regex::escape(pattern) } else { pattern.clone() };
                format!("(?{flag}:{pattern})")
            })
            .collect();
        let mut expression = patterns.join("|");
        if options.whole_line {
            expression = format!("^(?:{expression})$");
        } else if options.word {
            expression = format!(r"(?<!\w)(?:{expression})(?!\w)");
        }
        // Disable PCRE2 directives that can lift defaults by supplying explicit
        // ceilings to the engine. Per-pattern directives can only lower these.
        expression = format!("(*LIMIT_MATCH=10000000)(*LIMIT_DEPTH=1000){expression}");
        pcre2::bytes::RegexBuilder::new()
            .multi_line(true)
            .crlf(options.crlf)
            .ucp(options.unicode)
            .utf(options.unicode)
            .dotall(options.multiline && options.dotall)
            .build(&expression)
            .map(Engine::Pcre2)
            .map_err(|error| error.to_string())
    }

    #[cfg(not(feature = "search-pcre2"))]
    fn pcre_engine(_: &[String], _: &PatternOptions, _: u8) -> Result<Engine, String> {
        Err("PCRE2 is unavailable in this build (enable search-pcre2)".into())
    }

    fn matches(
        &self,
        input: &[u8],
        spans: &mut Vec<Range<usize>>,
        limit: Option<usize>,
    ) -> io::Result<()> {
        fn extend(
            spans: &mut Vec<Range<usize>>,
            limit: Option<usize>,
            matches: impl Iterator<Item = Range<usize>>,
        ) -> io::Result<()> {
            if let Some(limit) = limit {
                let mut matches = matches;
                spans.extend(matches.by_ref().take(limit));
                if matches.next().is_some() {
                    return Err(io::Error::other("search submatch limit exceeded"));
                }
            } else {
                spans.extend(matches);
            }
            Ok(())
        }

        spans.clear();
        match &self.engine {
            Engine::Never => Ok(()),
            Engine::Literals { matcher, .. } => match matcher {
                LiteralFinder::Single(finder) => extend(
                    spans,
                    limit,
                    finder.find_iter(input).map(|start| start..start + finder.needle().len()),
                ),
                LiteralFinder::Dictionary(finder) => extend(
                    spans,
                    limit,
                    finder.find_iter(input).map(|matched| matched.start()..matched.end()),
                ),
                LiteralFinder::EqualWidth(finder) => extend(spans, limit, finder.find_iter(input)),
            },
            Engine::Regex { matcher, .. } => extend(
                spans,
                limit,
                matcher.find_iter(input).map(|matched| matched.start()..matched.end()),
            ),
            #[cfg(feature = "search-pcre2")]
            Engine::Pcre2(matcher) => {
                for found in matcher.find_iter(input) {
                    let found = found.map_err(io::Error::other)?;
                    if limit.is_some_and(|limit| spans.len() >= limit) {
                        return Err(io::Error::other("search submatch limit exceeded"));
                    }
                    spans.push(found.start()..found.end());
                }
                Ok(())
            }
        }
    }

    /// Return numbered capture spans and their optional names, starting at group zero.
    pub fn capture_ranges(
        &self,
        input: &[u8],
        start: usize,
    ) -> Vec<(Option<String>, Option<Range<usize>>)> {
        if start > input.len() {
            return Vec::new();
        }
        match &self.engine {
            Engine::Regex { matcher, .. } => {
                let mut captures = matcher.create_captures();
                matcher.captures(Input::new(input).span(start..input.len()), &mut captures);
                let Some(pattern) = captures.pattern() else {
                    return Vec::new();
                };
                matcher
                    .group_info()
                    .pattern_names(pattern)
                    .enumerate()
                    .map(|(index, name)| {
                        (
                            name.map(str::to_owned),
                            captures.get_group(index).map(|span| span.start..span.end),
                        )
                    })
                    .collect()
            }
            #[cfg(feature = "search-pcre2")]
            Engine::Pcre2(matcher) => {
                let mut captures = matcher.capture_locations();
                if matcher.captures_read_at(&mut captures, input, start).ok().flatten().is_none() {
                    return Vec::new();
                }
                matcher
                    .capture_names()
                    .iter()
                    .enumerate()
                    .map(|(index, name)| {
                        (name.clone(), captures.get(index).map(|(start, end)| start..end))
                    })
                    .collect()
            }
            Engine::Literals { matcher, .. } => {
                matcher.first(&input[start..]).map_or_else(Vec::new, |matched| {
                    vec![(None, Some(start + matched.start..start + matched.end))]
                })
            }
            Engine::Never => Vec::new(),
        }
    }

    pub(super) fn replace(&self, matched_line: &[u8], start: usize, replacement: &[u8]) -> Vec<u8> {
        if let Engine::Regex { matcher: regex, .. } = &self.engine {
            let mut captures = regex.create_captures();
            regex.captures(Input::new(matched_line).span(start..matched_line.len()), &mut captures);
            return captures.interpolate_bytes(matched_line, replacement);
        }
        #[cfg(feature = "search-pcre2")]
        if let Engine::Pcre2(regex) = &self.engine {
            let mut captures = regex.capture_locations();
            if regex.captures_read_at(&mut captures, matched_line, start).ok().flatten().is_some() {
                let mut expanded = Vec::new();
                regex_automata::util::interpolate::bytes(
                    replacement,
                    |index, out| {
                        if let Some((start, end)) = captures.get(index) {
                            out.extend_from_slice(&matched_line[start..end]);
                        }
                    },
                    |name| {
                        regex
                            .capture_names()
                            .iter()
                            .position(|entry| entry.as_deref() == Some(name))
                    },
                    &mut expanded,
                );
                return expanded;
            }
        }
        // Regex's interpolation grammar also defines $0 and unknown groups for literals.
        let mut expanded = Vec::new();
        match &self.engine {
            Engine::Literals { matcher, .. } => {
                if let Some(matched) = matcher.first(&matched_line[start..]) {
                    expand_literal_replacement(
                        replacement,
                        matched,
                        &matched_line[start..],
                        &mut expanded,
                    );
                }
            }
            _ => {}
        }
        expanded
    }
}

fn hir_may_match_byte(hir: &regex_syntax::hir::Hir, byte: u8) -> bool {
    use regex_syntax::hir::Class;

    let mut nodes = vec![hir];
    while let Some(node) = nodes.pop() {
        let matches = match node.kind() {
            HirKind::Literal(literal) => literal.0.contains(&byte),
            HirKind::Class(Class::Bytes(class)) => {
                class.iter().any(|range| (range.start()..=range.end()).contains(&byte))
            }
            HirKind::Class(Class::Unicode(class)) => {
                class.iter().any(|range| (range.start()..=range.end()).contains(&char::from(byte)))
            }
            _ => false,
        };
        if matches {
            return true;
        }
        nodes.extend(node.kind().subs());
    }
    false
}

fn reject_line_terminator(bytes: &[u8], terminator: u8, crlf: bool) -> Result<(), String> {
    if let Some(&byte) = bytes.iter().find(|byte| **byte == terminator || (crlf && **byte == b'\r'))
    {
        let escaped = if byte == 0 {
            String::from("\\0")
        } else {
            char::from(byte).escape_default().to_string()
        };
        return Err(format!(
            "the literal \"{escaped}\" is not allowed in a regex\n\nConsider enabling multiline mode with the --multiline flag (or -U for short).\nWhen multiline mode is enabled, new line characters can be matched.",
        ));
    }
    Ok(())
}

#[derive(Default)]
struct LiteralFacts {
    any: bool,
    uppercase: bool,
}

impl LiteralFacts {
    fn literal(&mut self, ch: char) {
        self.any = true;
        self.uppercase |= ch.is_uppercase();
    }

    fn ignore_case(&self, case: MatchCase) -> bool {
        case == MatchCase::Insensitive || case == MatchCase::Smart && self.any && !self.uppercase
    }
}

impl ast::Visitor for LiteralFacts {
    type Output = Self;
    type Err = String;

    fn finish(self) -> Result<Self, String> {
        Ok(self)
    }

    fn visit_pre(&mut self, ast: &Ast) -> Result<(), String> {
        if let Ast::Literal(literal) = ast {
            self.literal(literal.c);
        }
        Ok(())
    }

    fn visit_class_set_item_pre(&mut self, item: &ClassSetItem) -> Result<(), String> {
        match item {
            ClassSetItem::Literal(literal) => self.literal(literal.c),
            ClassSetItem::Range(range) => {
                self.literal(range.start.c);
                self.literal(range.end.c);
            }
            _ => {}
        }
        Ok(())
    }
}

fn expand_literal_replacement(
    replacement: &[u8],
    span: Range<usize>,
    line: &[u8],
    output: &mut Vec<u8>,
) {
    regex_automata::util::interpolate::bytes(
        replacement,
        |number, output| {
            if number == 0 {
                output.extend_from_slice(&line[span.clone()]);
            }
        },
        |_| None,
        output,
    );
}

#[derive(Clone, Debug)]
pub struct ScanOptions {
    pub invert: bool,
    pub terminator: u8,
    pub max_matches: Option<u64>,
    pub max_bytes: Option<u64>,
    /// Limit spans per line, or across the whole input for multiline matching.
    pub max_submatches_per_record: Option<usize>,
    pub skip_binary: bool,
    /// Omit proven unselected records from the visitor when a prefix filter is available.
    pub skip_unmatched_records: bool,
    pub crlf: bool,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            invert: false,
            terminator: b'\n',
            max_matches: None,
            max_bytes: None,
            max_submatches_per_record: None,
            skip_binary: false,
            skip_unmatched_records: false,
            crlf: false,
        }
    }
}

/// Bytes include the input terminator, when present. Ranges are relative to bytes.
#[derive(Clone, Copy, Debug)]
pub struct Record<'a> {
    pub line: u64,
    pub offset: u64,
    pub bytes: &'a [u8],
    pub matches: &'a [Range<usize>],
    pub selected: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ScanStats {
    pub bytes: u64,
    pub matched_lines: u64,
    pub matches: u64,
    pub binary_offset: Option<u64>,
}

/// Return a record without its configured terminator.
pub fn content<'a>(bytes: &'a [u8], options: &ScanOptions) -> &'a [u8] {
    let terminated = bytes.ends_with(&[options.terminator]);
    let bytes = bytes.strip_suffix(&[options.terminator]).unwrap_or(bytes);
    if terminated && options.crlf && options.terminator == b'\n' {
        bytes.strip_suffix(b"\r").unwrap_or(bytes)
    } else {
        bytes
    }
}

pub fn scan(
    reader: impl BufRead,
    matcher: &Matcher,
    options: &ScanOptions,
    mut visitor: impl FnMut(Record<'_>) -> io::Result<ControlFlow<()>>,
) -> io::Result<ScanStats> {
    if options.max_matches == Some(0) {
        return Ok(ScanStats::default());
    }
    if matcher.multiline {
        return scan_multiline(reader, matcher, options, visitor);
    }
    scan_lines::<true, true, false, false, _>(
        reader,
        scan_buf,
        matcher,
        options,
        |r, _| visitor(r),
        0,
    )
}

/// An internal CLI path for outputs that need record selection without spans
/// or total submatch counts. The public scanner always produces both.
pub(super) fn scan_selection(
    reader: impl BufRead,
    matcher: &Matcher,
    options: &ScanOptions,
    track_line_numbers: bool,
    mut visitor: impl FnMut(Record<'_>) -> io::Result<ControlFlow<()>>,
) -> io::Result<ScanStats> {
    if !matcher.supports_line_selection() || options.max_submatches_per_record.is_some() {
        return scan(reader, matcher, options, visitor);
    }
    if options.max_matches == Some(0) {
        return Ok(ScanStats::default());
    }
    if track_line_numbers {
        scan_lines::<false, true, false, false, _>(
            reader,
            scan_buf,
            matcher,
            options,
            |r, _| visitor(r),
            0,
        )
    } else {
        scan_lines::<false, false, false, false, _>(
            reader,
            scan_buf,
            matcher,
            options,
            |r, _| visitor(r),
            0,
        )
    }
}

/// Plain numbered output only consumes selected lines. It has no record or
/// submatch limit.
/// The second argument counts identical complete records starting at this line.
pub(super) fn scan_numbered_selection(
    reader: impl BufRead,
    matcher: &Matcher,
    options: &ScanOptions,
    mut visitor: impl FnMut(Record<'_>, usize) -> io::Result<ControlFlow<()>>,
) -> io::Result<ScanStats> {
    debug_assert!(options.max_matches.is_none() && options.max_submatches_per_record.is_none());
    if matcher.supports_line_selection() {
        scan_lines::<false, true, false, true, _>(reader, scan_buf, matcher, options, visitor, 0)
    } else {
        scan(reader, matcher, options, |r| visitor(r, 1))
    }
}

/// Visit stretches of adjacent selected lines without copying their bytes.
/// A multi-line stretch fits in the caller's output buffer. An individual
/// long line still reaches the visitor intact.
pub(super) fn scan_literal_runs(
    reader: super::input::BinaryReader<'_, impl BufRead>,
    matcher: &Matcher,
    options: &ScanOptions,
    max_run_len: usize,
    mut visitor: impl FnMut(Record<'_>) -> io::Result<ControlFlow<()>>,
) -> io::Result<ScanStats> {
    if !matches!(matcher.engine, Engine::Literals { .. })
        || matcher.multiline
        || options.invert
        || options.max_matches.is_some()
        || options.max_submatches_per_record.is_some()
    {
        return scan_selection(reader, matcher, options, false, visitor);
    }
    let needle = match &matcher.engine {
        Engine::Literals { matcher: LiteralFinder::Single(finder), .. }
            if options.skip_unmatched_records && reader.can_prefilter() =>
        {
            Some(finder.needle())
        }
        _ => None,
    };
    let mut anchor = None;
    let mut sample = needle;
    let mut seen_chunk = false;
    scan_lines::<false, false, true, false, _>(
        reader,
        |reader, sparse| {
            let (chunk, may_match) = reader.fill_prefiltered_buf(anchor.filter(|_| sparse))?;
            // After a chunk without matches, choose a required literal byte
            // absent from a bounded sample. Every rejected chunk still gets
            // checked for NUL, and a false positive uses the full matcher.
            if seen_chunk && sparse && chunk.len() >= 16 * 1024 {
                if let Some(needle) = sample.take() {
                    let mut present = [false; 256];
                    for &byte in &chunk[..256] {
                        present[usize::from(byte)] = true;
                    }
                    anchor = needle.iter().copied().find(|&byte| !present[usize::from(byte)]);
                }
            }
            seen_chunk = true;
            Ok((chunk, may_match.is_some()))
        },
        matcher,
        options,
        |r, _| visitor(r),
        max_run_len,
    )
}

fn scan_buf<R: BufRead>(reader: &mut R, _sparse: bool) -> io::Result<(&[u8], bool)> {
    Ok((reader.fill_buf()?, true))
}

/// Count complete matched records without constructing a Record per line.
pub(super) fn scan_count(
    mut reader: super::input::BinaryReader<'_, impl BufRead>,
    matcher: &Matcher,
    options: &ScanOptions,
) -> io::Result<ScanStats> {
    // A consuming match without assertions cannot observe adjacent records.
    let first_end = |bytes: &[u8]| match &matcher.engine {
        Engine::Literals { matcher, .. } => matcher.first(bytes).map(|range| range.end),
        Engine::Regex { matcher, .. } => {
            matcher.search_half(&Input::new(bytes)).map(|hit| hit.offset())
        }
        _ => unreachable!("chunk count matcher"),
    };
    if matcher.multiline
        || options.invert
        || options.crlf
        || options.max_bytes.is_some()
        || options.max_matches.is_some()
        || options.max_submatches_per_record.is_some()
        || options.terminator != b'\n'
        || !matches!(
            matcher.engine,
            Engine::Literals { .. } | Engine::Regex { record_local_count: true, .. }
        )
    {
        return scan_selection(reader, matcher, options, false, |_| Ok(ControlFlow::Continue(())));
    }
    let anchor = match &matcher.engine {
        Engine::Literals { matcher: LiteralFinder::Single(finder), .. }
        | Engine::Regex {
            candidates: Some(LiteralFinder::Single(finder)),
            record_local_count: true,
            ..
        } => finder.needle().first().copied().filter(u8::is_ascii_uppercase),
        _ => None,
    };
    let mut stats = ScanStats::default();
    // A binary rejection can invalidate the unfinished record, so
    // keep that case on the ordinary scanner until the record closes.
    if !options.skip_binary {
        if let Some(finder) = matcher.short_literal().filter(|f| !f.needle().contains(&b'\n')) {
            let mut carry = LiteralCount::default();
            loop {
                let (bytes, candidate) = reader.fill_prefiltered_buf(anchor)?;
                let length = bytes.len();
                if length == 0 {
                    return Ok(stats);
                }
                // A pending suffix or an already counted line still needs
                // the beginning of this block to resolve its boundary.
                if carry.suffix.is_empty() && !carry.counted {
                    if let Some(start) = candidate {
                        stats.matched_lines += carry.push(finder, &bytes[start..], true);
                    }
                } else {
                    stats.matched_lines += carry.push(finder, bytes, candidate.is_some());
                }
                stats.bytes += length as u64;
                reader.consume(length);
            }
        }
    }
    let mut pending = Vec::new();
    loop {
        let (mut bytes, mut candidate) = reader.fill_prefiltered_buf(anchor)?;
        let length = bytes.len();
        if length == 0 {
            stats.matched_lines += u64::from(first_end(&pending).is_some());
            stats.bytes += pending.len() as u64;
            return Ok(stats);
        }
        if options.skip_binary {
            let nul = match anchor {
                Some(anchor) => match super::probe::nul_or_anchor(anchor, bytes) {
                    Some(first) if bytes[first] == 0 => Some(first),
                    Some(first) => {
                        candidate = Some(first);
                        let rest = first + 1;
                        memchr(0, &bytes[rest..]).map(|offset| rest + offset)
                    }
                    None => {
                        candidate = None;
                        None
                    }
                },
                None => memchr(0, bytes),
            };
            if let Some(offset) = nul {
                stats.binary_offset = Some(stats.bytes + pending.len() as u64 + offset as u64);
                return Ok(stats);
            }
        }
        if !pending.is_empty() {
            let Some(end) = memchr(b'\n', bytes).map(|end| end + 1) else {
                pending.extend_from_slice(bytes);
                reader.consume(length);
                continue;
            };
            pending.extend_from_slice(&bytes[..end]);
            stats.matched_lines += u64::from(first_end(&pending).is_some());
            stats.bytes += pending.len() as u64;
            pending.clear();
            bytes = &bytes[end..];
        }
        // Resolve the pending line before pruning. Never drop an
        // unfinished tail, which can contain a split prefix.
        let start = candidate.unwrap_or(length).saturating_sub(length - bytes.len());
        if candidate.is_none() && bytes.ends_with(b"\n") {
            // The pending record was settled above. Commit only complete
            // records so an unterminated tail remains provisional at a NUL.
            stats.bytes += bytes.len() as u64;
            reader.consume(length);
            continue;
        }
        if let Some(end) = memchr::memrchr(b'\n', bytes).map(|end| end + 1) {
            let complete = &bytes[..end];
            stats.matched_lines += match &matcher.engine {
                _ if start >= complete.len() => 0,
                Engine::Literals { matcher: LiteralFinder::Single(literal), .. } => {
                    count_fixed_lines(literal, &complete[start..])
                }
                _ => {
                    let mut count = 0;
                    let mut cursor = match &matcher.engine {
                        Engine::Regex {
                            candidates: Some(LiteralFinder::Single(prefix)), ..
                        } if complete.len() >= 4096 && stats.matched_lines != 0 => {
                            // A file with no verified matches stays on the
                            // regex engine's own prefilter. Once it hits,
                            // skip later blocks missing the required prefix.
                            prefix.find(&complete[start..]).map_or(complete.len(), |i| start + i)
                        }
                        _ => start,
                    };
                    while cursor < complete.len() {
                        let Some(found_end) = first_end(&complete[cursor..]) else { break };
                        let hit = cursor + found_end;
                        let end = memchr(b'\n', &complete[hit..])
                            .expect("complete record ends in newline");
                        count += 1;
                        cursor = hit + end + 1;
                    }
                    count
                }
            };
            stats.bytes += end as u64;
            bytes = &bytes[end..];
        }
        pending.extend_from_slice(bytes);
        reader.consume(length);
    }
}

// At most 63 bytes on either side of a boundary can contribute to a
// split short literal. A hit is counted immediately, once per record.
#[derive(Default)]
struct LiteralCount {
    suffix: Vec<u8>,
    counted: bool,
}

impl LiteralCount {
    fn push(&mut self, finder: &memmem::Finder<'_>, mut bytes: &[u8], candidate: bool) -> u64 {
        if !candidate && self.suffix.is_empty() && !self.counted {
            // The probe excluded the literal's first byte throughout this
            // block. Even an unterminated tail cannot start a future hit.
            return 0;
        }
        let keep = finder.needle().len() - 1;
        let mut count = 0;
        if !self.suffix.is_empty() {
            let head = keep.min(bytes.len());
            self.suffix.extend_from_slice(&bytes[..head]);
            if finder.find(&self.suffix).is_some() {
                self.counted = true;
                count = 1;
            } else if bytes.len() < keep && !bytes.contains(&b'\n') {
                let discard = self.suffix.len().saturating_sub(keep);
                self.suffix.drain(..discard);
                return 0;
            }
            self.suffix.clear();
        }
        if self.counted {
            let Some(end) = memchr(b'\n', bytes) else { return count };
            self.counted = false;
            bytes = &bytes[end + 1..];
        }
        if !candidate {
            return count;
        }
        if let Some(end) = memchr::memrchr(b'\n', bytes) {
            count += count_fixed_lines(finder, &bytes[..=end]);
            bytes = &bytes[end + 1..];
        }
        if finder.find(bytes).is_some() {
            self.counted = true;
            count += 1;
        } else {
            let tail = &bytes[bytes.len().saturating_sub(keep)..];
            if let Some(start) = memchr(finder.needle()[0], tail) {
                self.suffix.extend_from_slice(&tail[start..]);
            }
        }
        count
    }
}

// When several adjacent records have a hit near the same column, a
// direct byte comparison avoids repeating the substring search. A miss
// immediately returns to the ordinary chunk search.
fn count_fixed_lines(finder: &memmem::Finder<'_>, mut bytes: &[u8]) -> u64 {
    let needle = finder.needle();
    let mut count = 0;
    while let Some(start) = finder.find(bytes) {
        let end = memchr(b'\n', &bytes[start..]).expect("complete record ends in newline");
        let rest = &bytes[start + end + 1..];
        count += 1;
        if start <= 64 && memchr(b'\n', &bytes[..start]).is_none() {
            let needle_end = start + needle.len();
            if bytes.len() >= 1024 {
                let width = start + end + 1;
                let copies = repeated_records(bytes, width);
                if copies >= 4 {
                    count += (copies - 1) as u64;
                    bytes = &bytes[copies * width..];
                    continue;
                }
            }
            bytes = rest;
            while same_literal_at(bytes, start, needle) {
                let end = memchr(b'\n', bytes).expect("complete record ends in newline");
                if end < needle_end {
                    break;
                }
                count += 1;
                bytes = &bytes[end + 1..];
            }
        } else {
            bytes = rest;
        }
    }
    count
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum LiteralSelection {
    Matched,
    NoMatch,
    Binary,
}

/// Stop after one complete matching line. Until a newline or EOF, a
/// matching tail remains provisional because a later chunk could be binary.
pub(super) fn scan_literal_existence(
    mut reader: impl BufRead,
    finder: &memmem::Finder<'_>,
    skip_binary: bool,
) -> io::Result<LiteralSelection> {
    use LiteralSelection::{Binary, Matched, NoMatch};
    let mut overlap = [0; 128];
    let mut trailing = 0;
    let mut partial_match = false;
    let keep = finder.needle().len() - 1;
    loop {
        let bytes = reader.fill_buf()?;
        if bytes.is_empty() {
            return Ok(if partial_match { Matched } else { NoMatch });
        }
        let start = if skip_binary && trailing == 0 && !partial_match {
            // No overlap to finish. One scan can reject chunks containing
            // neither a binary marker nor the start of the literal.
            let Some(start) = super::probe::nul_or_anchor(finder.needle()[0], bytes) else {
                let length = bytes.len();
                reader.consume(length);
                continue;
            };
            start
        } else {
            0
        };
        if skip_binary && memchr(0, &bytes[start..]).is_some() {
            return Ok(Binary);
        }
        if trailing != 0 {
            let head = keep.min(bytes.len());
            overlap[trailing..trailing + head].copy_from_slice(&bytes[..head]);
            partial_match |= finder.find(&overlap[..trailing + head]).is_some();
        }
        let search_from = if partial_match {
            Some(0)
        } else {
            finder.find(&bytes[start..]).map(|hit| start + hit)
        };
        if let Some(start) = search_from {
            if bytes.last() == Some(&b'\n') || memchr(b'\n', &bytes[start..]).is_some() {
                return Ok(Matched);
            }
            partial_match = true;
            trailing = 0;
        } else if bytes.last() == Some(&b'\n') {
            // A record separator rules out a literal crossing this boundary.
            trailing = 0;
        } else if bytes.len() >= keep {
            trailing = keep;
            overlap[..trailing].copy_from_slice(&bytes[bytes.len() - trailing..]);
        } else {
            let drop = (trailing + bytes.len()).saturating_sub(keep);
            overlap.copy_within(drop..trailing, 0);
            trailing -= drop;
            overlap[trailing..trailing + bytes.len()].copy_from_slice(bytes);
            trailing += bytes.len();
        }
        let length = bytes.len();
        reader.consume(length);
    }
}

// For common short literals an exact fixed-size comparison avoids calling
// a variable-length comparison on every adjacent matching record.
#[inline]
fn same_literal_at(bytes: &[u8], start: usize, literal: &[u8]) -> bool {
    let Some(candidate) = bytes.get(start..start + literal.len()) else { return false };
    match literal.len() {
        1 => candidate[0] == literal[0],
        2 => candidate[..2] == literal[..2],
        3 => candidate[..3] == literal[..3],
        4 => candidate[..4] == literal[..4],
        8 => candidate[..8] == literal[..8],
        _ => candidate == literal,
    }
}

// Measure a run of identical complete records, for example a repeated
// log message. Compare each new span against an already verified prefix.
// A failed extension leaves all subsequent records to the normal scanner.
fn repeated_records(bytes: &[u8], width: usize) -> usize {
    let mut verified = width;
    while bytes.len() - verified >= width {
        let next = verified.min(bytes.len() - verified);
        if bytes[..next] != bytes[verified..verified + next] {
            break;
        }
        verified += next;
    }
    verified / width
}

fn scan_lines<
    const COLLECT_SPANS: bool,
    const TRACK_LINE_NUMBERS: bool,
    const COALESCE: bool,
    const NUMBERED_ONLY: bool,
    R: BufRead,
>(
    mut reader: R,
    mut fill: impl for<'a> FnMut(&'a mut R, bool) -> io::Result<(&'a [u8], bool)>,
    matcher: &Matcher,
    options: &ScanOptions,
    mut visitor: impl FnMut(Record<'_>, usize) -> io::Result<ControlFlow<()>>,
    max_run_len: usize,
) -> io::Result<ScanStats> {
    let literal = match &matcher.engine {
        Engine::Literals { matcher: LiteralFinder::Single(finder), .. } if !COLLECT_SPANS => {
            Some(finder)
        }
        _ => None,
    };
    // A case-sensitive literal that excludes the separator cannot match
    // it. Keep the complete record in the dense loop unless CRLF can trim
    // a second byte or the matcher needs the actual record boundary.
    let keep_terminator = !options.crlf
        && literal.is_some_and(|finder| !finder.needle().contains(&options.terminator));
    let literal_bytes = literal.map(|finder| finder.needle());
    let mut previous_column = None;
    let mut classify = |bytes: &[u8], spans: &mut Vec<_>| -> io::Result<bool> {
        let bytes = if keep_terminator { bytes } else { content(bytes, options) };
        if COLLECT_SPANS {
            matcher.matches(bytes, spans, options.max_submatches_per_record)?;
            Ok(!spans.is_empty())
        } else if let (Some(finder), Some(needle)) = (literal, literal_bytes) {
            // Adjacent matching records often repeat the literal at the
            // same column. A miss still uses the complete substring search.
            if previous_column.is_some_and(|start| same_literal_at(bytes, start, needle)) {
                return Ok(true);
            }
            previous_column = finder.find(bytes);
            Ok(previous_column.is_some())
        } else {
            Ok(matcher.line_matches(bytes))
        }
    };
    let can_skip = options.skip_unmatched_records && !options.invert && matcher.has_prefilter();
    let exact_prefilter =
        !COLLECT_SPANS && can_skip && matches!(matcher.engine, Engine::Literals { .. });
    let misses_before_prefilter = if exact_prefilter { 4 } else { 8 };
    let mut stats = ScanStats::default();
    let mut pending = Vec::new();
    let mut spans = Vec::new();
    let mut line = 1;
    let limit = options.max_bytes.unwrap_or(u64::MAX);
    let mut sparse = true;
    loop {
        let (buffer, may_match) = fill(&mut reader, sparse)?;
        let matched_before = stats.matched_lines;
        let remaining = limit.saturating_sub(stats.bytes + pending.len() as u64);
        let length = buffer.len().min(usize::try_from(remaining).unwrap_or(usize::MAX));
        let buffer = &buffer[..length];
        if options.skip_binary && options.terminator != 0 {
            if let Some(index) = memchr(0, buffer) {
                stats.binary_offset = Some(stats.bytes + pending.len() as u64 + index as u64);
                break;
            }
        }
        let mut cursor = 0;
        if !pending.is_empty() && !buffer.is_empty() {
            let Some(end) = memchr(options.terminator, buffer).map(|index| index + 1) else {
                pending.extend_from_slice(buffer);
                reader.consume(length);
                continue;
            };
            pending.extend_from_slice(&buffer[..end]);
            let matched = classify(&pending, &mut spans)?;
            if emit::<true>(&pending, &spans, matched, line, &mut stats, options, &mut |r| {
                visitor(r, 1)
            })?
            .is_break()
            {
                return Ok(stats);
            }
            pending.clear();
            if TRACK_LINE_NUMBERS {
                line += 1;
            }
            cursor = end;
        }
        // Reuse the chunk prefilter after a run of misses. A match near the
        // beginning of a chunk should not make every later nonmatching line
        // pay for the matcher. Dense matches stay in the ordinary line loop.
        'records: loop {
            let mut exact_hit = false;
            if can_skip {
                let before_skip = cursor;
                let remainder = &buffer[cursor..];
                let candidate = if may_match { matcher.candidate_start(remainder) } else { None };
                let start = candidate.unwrap_or(remainder.len());
                if let Some(end) = memchr::memrchr(options.terminator, &remainder[..start]) {
                    let skipped = &remainder[..=end];
                    stats.bytes += skipped.len() as u64;
                    if TRACK_LINE_NUMBERS {
                        line += memchr_iter(options.terminator, skipped).count() as u64;
                    }
                    cursor += skipped.len();
                }
                if candidate.is_none() {
                    break;
                }
                if !COALESCE
                    && exact_prefilter
                    && (cursor - before_skip >= 256
                        || (!TRACK_LINE_NUMBERS && cursor > before_skip))
                {
                    // After an unmatched gap the literal already proves a
                    // selected line. Without line numbers even a short gap
                    // can be skipped without counting intervening lines.
                    let hit = before_skip + start;
                    let Some(end) =
                        memchr(options.terminator, &buffer[hit..]).map(|index| hit + index + 1)
                    else {
                        break;
                    };
                    if emit::<true>(
                        &buffer[cursor..end],
                        &[],
                        true,
                        line,
                        &mut stats,
                        options,
                        &mut |r| visitor(r, 1),
                    )?
                    .is_break()
                    {
                        return Ok(stats);
                    }
                    cursor = end;
                    if TRACK_LINE_NUMBERS {
                        line += 1;
                    }
                    continue 'records;
                }
                // Only a literal prefilter proves the selected record. A
                // regex literal remains a candidate until classified.
                exact_hit = exact_prefilter;
            }
            if (COALESCE || NUMBERED_ONLY) && exact_hit && buffer.len() - cursor >= 1024 {
                let rest = &buffer[cursor..];
                if let Some(end) = memchr(options.terminator, rest) {
                    let width = end + 1;
                    let copies = repeated_records(rest, width);
                    if copies >= 4 {
                        let run = &rest[..copies * width];
                        if COALESCE {
                            let group = (max_run_len / width).max(1) * width;
                            for block in run.chunks(group) {
                                let offset = stats.bytes;
                                stats.bytes += block.len() as u64;
                                stats.matched_lines += (block.len() / width) as u64;
                                if emit_run(block, offset, &mut |r| visitor(r, 1))?.is_break() {
                                    return Ok(stats);
                                }
                            }
                        } else {
                            let offset = stats.bytes;
                            stats.bytes += run.len() as u64;
                            stats.matched_lines += copies as u64;
                            let record = Record {
                                line,
                                offset,
                                bytes: &rest[..width],
                                matches: &[],
                                selected: true,
                            };
                            if visitor(record, copies)?.is_break() {
                                return Ok(stats);
                            }
                            line += copies as u64;
                        }
                        cursor += run.len();
                        continue 'records;
                    }
                }
            }
            let start = cursor;
            let mut misses = 0;
            let mut run_start = None;
            for end in
                memchr_iter(options.terminator, &buffer[start..]).map(|index| index + start + 1)
            {
                let bytes = &buffer[cursor..end];
                let matched = exact_hit || classify(bytes, &mut spans)?;
                exact_hit = false;
                if COALESCE {
                    if let Some(first) = run_start {
                        if !matched || end - first > max_run_len {
                            let offset = stats.bytes - (cursor - first) as u64;
                            if emit_run(&buffer[first..cursor], offset, &mut |r| visitor(r, 1))?
                                .is_break()
                            {
                                return Ok(stats);
                            }
                            run_start = None;
                        }
                    }
                    if matched {
                        run_start.get_or_insert(cursor);
                        stats.matched_lines += 1;
                    }
                    stats.bytes += bytes.len() as u64;
                } else if NUMBERED_ONLY {
                    let offset = stats.bytes;
                    stats.bytes += bytes.len() as u64;
                    if matched != options.invert {
                        stats.matched_lines += 1;
                        let record = Record { line, offset, bytes, matches: &[], selected: true };
                        if visitor(record, 1)?.is_break() {
                            return Ok(stats);
                        }
                    }
                } else if emit::<true>(
                    bytes,
                    &spans,
                    matched,
                    line,
                    &mut stats,
                    options,
                    &mut |r| visitor(r, 1),
                )?
                .is_break()
                {
                    return Ok(stats);
                }
                if TRACK_LINE_NUMBERS {
                    line += 1;
                }
                cursor = end;
                if matched {
                    misses = 0;
                } else if can_skip {
                    misses += 1;
                    if misses == misses_before_prefilter {
                        continue 'records;
                    }
                }
            }
            if COALESCE {
                if let Some(first) = run_start {
                    let offset = stats.bytes - (cursor - first) as u64;
                    if emit_run(&buffer[first..cursor], offset, &mut |r| visitor(r, 1))?.is_break()
                    {
                        return Ok(stats);
                    }
                }
            }
            break;
        }
        if buffer.is_empty() {
            if !pending.is_empty() {
                let matched = classify(&pending, &mut spans)?;
                let _ =
                    emit::<true>(&pending, &spans, matched, line, &mut stats, options, &mut |r| {
                        visitor(r, 1)
                    })?;
            }
            break;
        }
        sparse = stats.matched_lines == matched_before;
        pending.extend_from_slice(&buffer[cursor..]);
        reader.consume(length);
    }
    Ok(stats)
}

fn emit_run(
    bytes: &[u8],
    offset: u64,
    visitor: &mut impl FnMut(Record<'_>) -> io::Result<ControlFlow<()>>,
) -> io::Result<ControlFlow<()>> {
    visitor(Record { line: 1, offset, bytes, matches: &[], selected: true })
}

fn emit<const SINGLE_LINE: bool>(
    bytes: &[u8],
    spans: &[Range<usize>],
    matched: bool,
    line: u64,
    stats: &mut ScanStats,
    options: &ScanOptions,
    visitor: &mut impl FnMut(Record<'_>) -> io::Result<ControlFlow<()>>,
) -> io::Result<ControlFlow<()>> {
    let selected = matched != options.invert;
    let offset = stats.bytes;
    stats.bytes += bytes.len() as u64;
    if selected {
        let lines = if SINGLE_LINE {
            1
        } else {
            memchr_iter(options.terminator, bytes).count()
                + usize::from(!bytes.ends_with(&[options.terminator]))
        };
        stats.matched_lines += lines as u64;
        stats.matches += spans.len() as u64;
    }
    if visitor(Record { line, offset, bytes, matches: spans, selected })?.is_break()
        || options.max_matches.is_some_and(|max| stats.matched_lines >= max)
    {
        return Ok(ControlFlow::Break(()));
    }
    Ok(ControlFlow::Continue(()))
}

fn scan_multiline(
    reader: impl BufRead,
    matcher: &Matcher,
    options: &ScanOptions,
    mut visitor: impl FnMut(Record<'_>) -> io::Result<ControlFlow<()>>,
) -> io::Result<ScanStats> {
    use std::io::Read;

    let mut bytes = Vec::new();
    reader.take(options.max_bytes.unwrap_or(u64::MAX)).read_to_end(&mut bytes)?;
    let mut stats = ScanStats::default();
    if options.skip_binary && options.terminator != 0 {
        if let Some(index) = memchr(0, &bytes) {
            stats.binary_offset = Some(index as u64);
            return Ok(stats);
        }
    }

    let mut spans = Vec::new();
    matcher.matches(&bytes, &mut spans, options.max_submatches_per_record)?;
    if bytes.ends_with(&[options.terminator])
        && spans.last().is_some_and(|span| span.start == bytes.len())
    {
        spans.pop();
    }
    let mut line = 1;
    let mut from = 0;
    let mut next_match = 0;
    let mut relative = Vec::new();
    let mut ends = memchr_iter(options.terminator, &bytes).map(|index| index + 1);
    while from < bytes.len() {
        let mut end = ends.next().unwrap_or(bytes.len());
        relative.clear();
        let mut lines = 1;
        while let Some(span) =
            spans.get(next_match).filter(|span| span.start < end || end == bytes.len())
        {
            while span.end > end {
                end = ends.next().unwrap_or(bytes.len());
                lines += 1;
            }
            relative.push(span.start - from..span.end - from);
            next_match += 1;
        }
        if emit::<false>(
            &bytes[from..end],
            &relative,
            !relative.is_empty(),
            line,
            &mut stats,
            options,
            &mut visitor,
        )?
        .is_break()
        {
            break;
        }
        from = end;
        line += lines;
    }
    Ok(stats)
}

#[cfg(test)]
mod prefix_tests {

    #[test]
    fn shared_prefix_dictionary_preserves_false_candidates_and_match_spans() {
        let patterns: Vec<String> = (0..64).map(|suffix| format!("prefix__{suffix:02}")).collect();
        let matcher = Matcher::compile(&patterns, &PatternOptions::default()).unwrap();
        assert!(matches!(
            matcher.engine,
            Engine::Literals { matcher: LiteralFinder::EqualWidth(_), .. }
        ));
        let oracle =
            AhoCorasick::builder().match_kind(MatchKind::LeftmostFirst).build(&patterns).unwrap();
        let mut spans = Vec::new();
        for input in [
            &b"prefix__99prefix__12prefix__01\xffprefix__63"[..],
            b"prefix__99prefix__00",
            b"prefix__",
        ] {
            matcher.matches(input, &mut spans, None).unwrap();
            assert_eq!(
                spans,
                oracle.find_iter(input).map(|hit| hit.start()..hit.end()).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn shared_prefix_suffix_widths_keep_binary_keys_distinct() {
        for width in [2, 15, 16, 17, 48] {
            let patterns: Vec<_> = (0..64)
                .map(|i| format!("prefix__{}{}", char::from(i + 32), "\0".repeat(width - 1)))
                .collect();
            let dictionary = PrefixDictionary::new(&patterns).unwrap();
            assert_eq!(matches!(dictionary.suffixes, Suffixes::Inline(_)), width <= 16);
            let mut input = patterns[0].as_bytes().to_vec();
            *input.last_mut().unwrap() = 1;
            assert!(dictionary.find(&input, 0).is_none());
            input.extend_from_slice(patterns[63].as_bytes());
            assert_eq!(dictionary.find(&input, 0), Some(input.len() / 2..input.len()));
        }
    }

    #[test]
    fn long_or_periodic_patterns_keep_automaton_search() {
        for prefix in ["abcdefgh".repeat(10), "a".repeat(24)] {
            let patterns: Vec<String> =
                (0..64).map(|suffix| format!("{prefix}{suffix:02}")).collect();
            let matcher = Matcher::compile(&patterns, &PatternOptions::default()).unwrap();
            assert!(matches!(
                matcher.engine,
                Engine::Literals { matcher: LiteralFinder::Dictionary(_), .. }
            ));
            assert!(!matcher.line_matches(&vec![b'a'; 4096]));
        }
    }

    #[test]
    fn block_count_matches_streaming_count_across_record_boundaries() {
        for patterns in [
            vec!["need".into()],
            vec!["Needle".into()],
            vec!["Needl[eE]".into()],
            vec!["need".into(), "last".into()],
            vec!["nee[dD]+".into()],
            vec!["near n[eE]+d|last nee[dD]+".into()],
            vec!["(?:need)?".into()],
            vec!["(?m)^need".into()],
            vec!["need(?s:.)".into()],
        ] {
            let matcher = Matcher::compile(&patterns, &PatternOptions::default()).unwrap();
            for source in [
                &b"near need\nnear need\nx\nthen need\nnear need\n"[..],
                &b"need need need\nmiss\nneed\nlast need"[..],
                &b"need\nother\0need\nneed"[..],
                &b"miss without final newline"[..],
                &b"clean prefix Needle\nmiss\nlong NeedlE other\0Needle\nNeedle"[..],
            ] {
                for capacity in 1..=source.len() {
                    for skip_binary in [false, true] {
                        let options = ScanOptions {
                            skip_binary,
                            skip_unmatched_records: true,
                            ..ScanOptions::default()
                        };
                        let reader = || std::io::BufReader::with_capacity(capacity, source);
                        let expected = scan_selection(reader(), &matcher, &options, false, |_| {
                            Ok(ControlFlow::Continue(()))
                        })
                        .unwrap();
                        let offset = std::cell::Cell::new(None);
                        let actual =
                            scan_count(binary_text(reader(), &offset), &matcher, &options).unwrap();
                        assert_eq!(
                            actual, expected,
                            "{patterns:?}, capacity {capacity}, binary {skip_binary}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn single_regex_prefix_skips_large_count_blocks_without_skipping_matches() {
        let matcher =
            Matcher::compile(&["needle[A-Z]+".to_owned()], &PatternOptions::default()).unwrap();
        assert!(matches!(
            &matcher.engine,
            Engine::Regex {
                candidates: Some(LiteralFinder::Single(_)),
                record_local_count: true,
                ..
            }
        ));
        let mut source = b"haystack\n".repeat(12_000);
        source.extend_from_slice(b"needle?\nneedleA needleB\n");
        source.extend(b"haystack\n".repeat(12_000));
        source.extend_from_slice(b"needleC");
        let options = ScanOptions::default();
        for capacity in [4096, 8192, 65536] {
            let reader = || BufReader::with_capacity(capacity, source.as_slice());
            let expected = scan_selection(reader(), &matcher, &options, false, |_| {
                Ok(ControlFlow::Continue(()))
            })
            .unwrap();
            assert_eq!(expected.matched_lines, 2);
            let offset = std::cell::Cell::new(None);
            assert_eq!(
                scan_count(binary_text(reader(), &offset), &matcher, &options).unwrap(),
                expected
            );
        }
    }

    use super::*;
    use std::io::BufReader;

    fn binary_text<'a, R: BufRead>(
        reader: R,
        offset: &'a std::cell::Cell<Option<u64>>,
    ) -> crate::search::input::BinaryReader<'a, R> {
        use crate::search::input::{BinaryReader, BinaryRecords};

        BinaryReader::new(reader, BinaryRecords::AsText, offset)
    }

    #[test]
    fn fused_count_dictionary_keeps_split_unicode_and_later_alternatives() {
        use crate::search::input::{BinaryReader, BinaryRecords};
        use std::cell::Cell;
        let block = 16384;
        for last in ["More", "caféine", "lowercase", "Zeta"] {
            let patterns = ["Marker", "café", last].map(str::to_owned);
            let matcher = Matcher::compile(&patterns, &PatternOptions::default()).unwrap();
            for nul in [b'\n', 0] {
                let mut bytes = b"x\n".repeat(block);
                bytes.extend_from_slice(&vec![b'x'; block - 4]);
                bytes.extend_from_slice("café".as_bytes());
                bytes.push(nul);
                bytes.extend_from_slice(last.as_bytes());
                bytes.extend_from_slice(b"\nMarker");
                let input = |cell| {
                    BinaryReader::new(
                        BufReader::with_capacity(block, bytes.as_slice()),
                        BinaryRecords::SplitAtNul,
                        cell,
                    )
                };
                let a = Cell::new(None);
                let b = Cell::new(None);
                let opts = ScanOptions::default();
                let expected = scan_selection(input(&a), &matcher, &opts, false, |_| {
                    Ok(ControlFlow::Continue(()))
                })
                .unwrap();
                assert_eq!(scan_count(input(&b), &matcher, &opts).unwrap(), expected);
                assert_eq!(a.get(), b.get());
            }
        }
    }

    #[test]
    fn fused_count_bounds_unterminated_records_and_counts_once() {
        for needle in [b"N".as_slice(), b"Needle", b"aaaa", &[b'x'; 64]] {
            let finder = memmem::Finder::new(needle);
            let mut bytes = vec![b'.'; 2300];
            for middle in [511, 1024, 2047] {
                bytes[middle..middle + needle.len()].copy_from_slice(needle);
            }
            bytes[1120] = b'\n';
            bytes.extend_from_slice(b"\n\n");
            bytes.extend_from_slice(needle);
            for width in [1, 2, 3, 5, 31, 63, 64, 65, 127, 256, 512, 1024, 4096] {
                for probe in [false, true] {
                    let mut carry = LiteralCount::default();
                    let mut hits = 0;
                    for chunk in bytes.chunks(width) {
                        let candidate = !probe || chunk.contains(&needle[0]);
                        hits += carry.push(&finder, chunk, candidate);
                        assert!(carry.suffix.len() < needle.len());
                    }
                    assert_eq!(hits, 3, "width={width}, probe={probe}, needle={needle:?}");
                }
            }
        }
    }

    #[test]
    fn fused_count_random_chunks_match_independent_line_selection() {
        let mut seed = 6123u32;
        let mut roll = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 12) as usize
        };
        for _ in 0..1024 {
            let needle: Vec<_> = (0..1 + roll() % 64).map(|_| b"ab"[roll() % 2]).collect();
            let mut src: Vec<_> = (0..roll() % 1000).map(|_| b"aaabbb\n"[roll() % 7]).collect();
            let pos = roll() % (src.len() + 1);
            src.splice(pos..pos, needle.iter().copied());
            let f = memmem::Finder::new(&needle);
            let expected =
                src.split(|&x| x == 10).filter(|line| f.find(line).is_some()).count() as u64;
            let mut state = LiteralCount::default();
            let mut got = 0;
            let mut rest = &src[..];
            while !rest.is_empty() {
                let n = (1 + roll() % 70).min(rest.len());
                let b = &rest[..n];
                got += state.push(&f, b, roll() % 2 == 0 || b.contains(&needle[0]));
                rest = &rest[n..];
            }
            assert_eq!(expected, got);
        }
    }

    #[test]
    fn fused_count_late_anchor_preserves_pending_line_and_offsets() {
        use crate::search::input::{BinaryReader, BinaryRecords};
        use std::cell::Cell;
        const BLOCK: usize = 32768;
        for pattern in ["Needle", "Needl[A-Za-z]+"] {
            let matcher = Matcher::compile(&[pattern.into()], &PatternOptions::default()).unwrap();
            for split in 0..=6 {
                let mut data = vec![b'x'; BLOCK * 3];
                data[BLOCK - split..BLOCK - split + 7].copy_from_slice(b"Needle\n");
                data[BLOCK + 8191..BLOCK + 8198].copy_from_slice(b"Needle\n");
                data[2 * BLOCK - 1] = b'N';
                data[2 * BLOCK..2 * BLOCK + 6].copy_from_slice(b"eedle\n");
                data[3 * BLOCK - 6..].copy_from_slice(b"Needle");
                for skip_binary in [true, false] {
                    let opts = ScanOptions { skip_binary, ..Default::default() };
                    let offset = Cell::new(None);
                    let input = || {
                        BinaryReader::new(
                            BufReader::with_capacity(BLOCK, data.as_slice()),
                            if skip_binary {
                                BinaryRecords::AsText
                            } else {
                                BinaryRecords::SplitAtNul
                            },
                            &offset,
                        )
                    };
                    let expected = scan_selection(input(), &matcher, &opts, false, |_| {
                        Ok(ControlFlow::Continue(()))
                    })
                    .unwrap();
                    assert_eq!(expected.matched_lines, 4);
                    assert_eq!(scan_count(input(), &matcher, &opts).unwrap(), expected);
                }
            }
        }
    }

    #[test]
    fn fused_count_preserves_a_split_match_and_binary_offsets() {
        use crate::search::input::{BinaryReader, BinaryRecords};
        use std::cell::Cell;

        const BLOCK: usize = 16 * 1024;
        for pattern in ["Needle", "Needl[A-Za-z]+"] {
            let matcher =
                Matcher::compile(&[pattern.to_owned()], &PatternOptions::default()).unwrap();
            if pattern.contains('[') {
                assert!(matches!(
                    &matcher.engine,
                    Engine::Regex {
                        candidates: Some(LiteralFinder::Single(_)),
                        record_local_count: true,
                        ..
                    }
                ));
            }
            for nul in [None, Some(2), Some(2 * BLOCK - 2)] {
                let mut input = vec![b'x'; 2 * BLOCK + 5];
                input[0] = b'N';
                input[BLOCK - 2..BLOCK + 5].copy_from_slice(b"Needle\n");
                input[2 * BLOCK..].copy_from_slice(b"last\n");
                if let Some(offset) = nul {
                    input[offset] = 0;
                }
                let options = ScanOptions::default();
                let binary = |offset| {
                    BinaryReader::new(
                        BufReader::with_capacity(BLOCK, input.as_slice()),
                        BinaryRecords::SplitAtNul,
                        offset,
                    )
                };
                let expected_offset = Cell::new(None);
                let expected =
                    scan_selection(binary(&expected_offset), &matcher, &options, false, |_| {
                        Ok(ControlFlow::Continue(()))
                    })
                    .unwrap();
                let actual_offset = Cell::new(None);
                let actual = scan_count(binary(&actual_offset), &matcher, &options).unwrap();
                assert_eq!(actual, expected);
                assert_eq!(actual.matched_lines, 1);
                assert_eq!(actual_offset.get(), expected_offset.get());
                assert_eq!(actual_offset.get(), nul.map(|offset| offset as u64));
            }
        }
    }

    #[test]
    fn small_literal_matches_streaming_records_at_binary_boundaries() {
        use std::io::{Cursor, Read};

        let alphabet = b"ab\n\0";
        for pattern in ["a", "ab", "ba"] {
            let matcher =
                Matcher::compile(&[pattern.to_owned()], &PatternOptions::default()).unwrap();
            let find = matcher.plain_literal_matcher().unwrap();
            for length in 0..=6 {
                for mut index in 0..alphabet.len().pow(length as u32) {
                    let mut bytes = [0; 6];
                    for byte in &mut bytes[..length] {
                        *byte = alphabet[index % alphabet.len()];
                        index /= alphabet.len();
                    }
                    let (probe, rest) = bytes[..length].split_at(length.min(3));
                    for skip_binary in [true, false] {
                        let mut matched = false;
                        let options = ScanOptions { skip_binary, ..ScanOptions::default() };
                        let stats = scan_selection(
                            Cursor::new(probe).chain(Cursor::new(rest)),
                            &matcher,
                            &options,
                            false,
                            |record| {
                                matched = record.selected;
                                Ok(if matched {
                                    ControlFlow::Break(())
                                } else {
                                    ControlFlow::Continue(())
                                })
                            },
                        )
                        .unwrap();
                        assert_eq!(
                            find(&bytes[..length], skip_binary),
                            (matched, stats.binary_offset.is_some()),
                            "{pattern:?} {:?} {skip_binary}",
                            &bytes[..length]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn repeated_records_preserve_short_gaps_and_unterminated_hits() {
        for term in [0, b'\n'] {
            let mut data = vec![];
            for len in [1, 2, 255, 256, 257, 4096] {
                data.push(term);
                data.extend(std::iter::repeat_n(b'x', len));
                data.extend_from_slice(b"hit hit");
                data.push(term);
            }
            data.extend_from_slice(b"miss");
            data.push(term);
            data.extend_from_slice(b"last hit");
            let matcher = Matcher::compile(&["hit".into()], &PatternOptions::default()).unwrap();
            for limit in [None, Some(3)] {
                let options = ScanOptions {
                    skip_unmatched_records: true,
                    terminator: term,
                    max_matches: limit,
                    ..Default::default()
                };
                for cap in [7, 256, 65536] {
                    let run = |track| {
                        let mut hits = vec![];
                        let stats = scan_selection(
                            BufReader::with_capacity(cap, data.as_slice()),
                            &matcher,
                            &options,
                            track,
                            |r| {
                                if r.selected {
                                    hits.push((r.offset, r.bytes.to_vec()));
                                }
                                Ok(ControlFlow::Continue(()))
                            },
                        )
                        .unwrap();
                        (stats, hits)
                    };
                    assert_eq!(run(false), run(true));
                    assert_eq!(run(false).1.len(), if limit.is_some() { 3 } else { 7 });
                }
            }
        }
    }

    #[test]
    fn repeated_records_never_cross_a_nonuniform_mismatch() {
        let row = b"xy\x00z\n";
        for count in 4..130 {
            let mut data = row.repeat(count);
            data.extend_from_slice(&row[..3]);
            assert_eq!(repeated_records(&data, row.len()), count);
            for offset in 0..row.len() {
                let index = (count - 1) * row.len() + offset;
                data[index] ^= 1;
                let verified = repeated_records(&data, row.len());
                assert!(verified > 0 && verified < count);
                data[index] ^= 1;
            }
        }
    }

    #[test]
    fn repeated_records_preserve_first_changed_record_and_trailing_bytes() {
        for width in [1, 3, 17, 54, 127, 1024] {
            let mut bytes = vec![b'x'; 2048 * width + width - 1];
            assert_eq!(repeated_records(&bytes, width), 2048);
            for changed in [4, 5, 15, 16, 511, 1024, 2047] {
                let index = (changed + 1) * width - 1;
                bytes[index] = b'y';
                let verified = repeated_records(&bytes, width);
                assert!(verified >= 4 && verified <= changed);
                bytes[index] = b'x';
            }
        }
    }

    #[test]
    fn repeated_records_preserve_gaps_offsets_and_partial_tails() {
        use crate::search::input::{BinaryReader, BinaryRecords};
        use std::cell::Cell;
        let matcher = Matcher::compile(&["match".into()], &PatternOptions::default()).unwrap();
        let options = ScanOptions { skip_unmatched_records: true, ..Default::default() };
        let mut data = b"match me\n".repeat(1001);
        data.extend_from_slice(b"gap\nmatch changed\n");
        data.extend_from_slice(&b"match again\n".repeat(900));
        data.extend_from_slice(b"match EOF");
        for capacity in [1024, 4097, 65536] {
            let input = || BufReader::with_capacity(capacity, data.as_slice());
            let numbered = |fast| {
                let mut records = Vec::new();
                let mut visit = |r: Record<'_>, copies: usize| {
                    if r.selected {
                        for i in 0..copies as u64 {
                            records.push((
                                r.line + i,
                                r.offset + i * r.bytes.len() as u64,
                                r.bytes.to_vec(),
                            ));
                        }
                    }
                    Ok(ControlFlow::Continue(()))
                };
                let stats = if fast {
                    scan_numbered_selection(input(), &matcher, &options, visit)
                } else {
                    scan_selection(input(), &matcher, &options, true, |r| visit(r, 1))
                }
                .unwrap();
                (records, stats)
            };
            let (records, stats) = numbered(false);
            let expected: Vec<_> = records.iter().flat_map(|r| r.2.iter().copied()).collect();
            assert_eq!(numbered(true), (records, stats));
            let finder = memmem::Finder::new(b"match");
            let complete = &data[..data.len() - b"match EOF".len()];
            assert_eq!(count_fixed_lines(&finder, complete), stats.matched_lines - 1);
            let nul = Cell::new(None);
            let reader = BinaryReader::new(input(), BinaryRecords::AsText, &nul);
            let mut output = Vec::new();
            let actual = scan_literal_runs(reader, &matcher, &options, 97, |r| {
                assert!(r.bytes.len() <= 97);
                output.extend_from_slice(r.bytes);
                Ok(ControlFlow::Continue(()))
            })
            .unwrap();
            assert_eq!(output, expected);
            assert_eq!(actual, stats);
        }
    }

    #[test]
    fn literal_run_hints_preserve_matches_across_buffer_boundaries() {
        use crate::search::input::{BinaryReader, BinaryRecords};
        use std::cell::Cell;

        let matcher = Matcher::compile(&["Needle".to_owned()], &PatternOptions::default()).unwrap();
        let options = ScanOptions { skip_unmatched_records: true, ..ScanOptions::default() };
        for capacity in [16 * 1024, 64 * 1024] {
            for suffix in [&b"dle\ntail\n"[..], &b"dle\0Needle\n"[..]] {
                let mut source = b"other\n".repeat(capacity / 6 + 1);
                source.resize(capacity * 3 - 3, b'x');
                source[capacity - 1] = b'\n';
                source[capacity * 2 - 1] = b'\n';
                source.extend_from_slice(b"Nee");
                source.extend_from_slice(suffix);
                let run = |coalesced| {
                    let offset = Cell::new(None);
                    let input = BinaryReader::new(
                        BufReader::with_capacity(capacity, source.as_slice()),
                        BinaryRecords::SplitAtNul,
                        &offset,
                    );
                    let mut output = Vec::new();
                    let mut visit = |record: Record<'_>| {
                        if record.selected {
                            output.extend_from_slice(record.bytes);
                        }
                        Ok(ControlFlow::Continue(()))
                    };
                    let stats = if coalesced {
                        scan_literal_runs(input, &matcher, &options, capacity, &mut visit)
                    } else {
                        scan_selection(input, &matcher, &options, false, &mut visit)
                    }
                    .unwrap();
                    (output, stats, offset.get())
                };
                assert_eq!(run(true), run(false));
            }
        }
    }

    #[test]
    fn literal_existence_skips_negative_windows_before_split_candidates() {
        use LiteralSelection::{Binary, Matched, NoMatch};

        let finder = memmem::Finder::new(b"needle");
        for len in [4095, 4096, 4097, 65536] {
            for (tail, expected) in [
                (&b"needle\n"[..], Matched),
                (b"needle", Matched),
                (b"needle\n\0", Binary),
                (b"need\0le", Binary),
                (b"need", NoMatch),
                (b"\0needle", Binary),
            ] {
                let mut bytes = vec![b'x'; 3 * len - 3];
                bytes.extend_from_slice(tail);
                let reader = BufReader::with_capacity(len, bytes.as_slice());
                assert_eq!(scan_literal_existence(reader, &finder, true).unwrap(), expected);
            }
        }
    }

    #[test]
    fn literal_existence_preserves_binary_and_partial_record_boundaries() {
        for pattern in ["a", "abc", "abcdabcd"] {
            let matcher = Matcher::compile(&[pattern.into()], &PatternOptions::default()).unwrap();
            let finder = matcher.short_literal().unwrap();
            for suffix in ["", "\n", "\0", "\nother\0"] {
                for body in ["", "a", "abc", "abcdabcd", "ab\ncdabcd"] {
                    let source = format!("unused\nlong prefix {body}{suffix}");
                    for capacity in 1..=source.len() {
                        for skip_binary in [false, true] {
                            let options = ScanOptions { skip_binary, ..ScanOptions::default() };
                            let reader = || BufReader::with_capacity(capacity, source.as_bytes());
                            let expected =
                                scan_selection(reader(), &matcher, &options, false, |record| {
                                    Ok(if record.selected {
                                        ControlFlow::Break(())
                                    } else {
                                        ControlFlow::Continue(())
                                    })
                                })
                                .unwrap();
                            let actual =
                                scan_literal_existence(reader(), finder, skip_binary).unwrap();
                            assert_eq!(
                                actual,
                                if expected.matched_lines != 0 {
                                    LiteralSelection::Matched
                                } else if expected.binary_offset.is_some() {
                                    LiteralSelection::Binary
                                } else {
                                    LiteralSelection::NoMatch
                                },
                                "{pattern:?} {source:?} {capacity} {skip_binary}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn selection_and_repeated_prefix_skips_preserve_coordinates() {
        let mut bytes = b"foo 1\r\n".to_vec();
        bytes.extend_from_slice(&b"unused\r\n".repeat(70));
        bytes.extend_from_slice(b"foo 2 foo 3\r\nunused\r\nfoo 4");
        for source in ["foo ", r"foo [0-9]"] {
            let matcher = Matcher::compile(&[source.into()], &PatternOptions::default()).unwrap();
            for capacity in [1, 7, 53, 150, bytes.len()] {
                let collect = |use_selection, skip_unmatched_records| {
                    let mut records = Vec::new();
                    let visitor = |record: Record<'_>| {
                        if record.selected {
                            records.push((record.line, record.offset, record.bytes.to_vec()));
                        }
                        Ok(ControlFlow::Continue(()))
                    };
                    let reader = BufReader::with_capacity(capacity, &bytes[..]);
                    let options = ScanOptions {
                        crlf: true,
                        skip_unmatched_records,
                        ..ScanOptions::default()
                    };
                    let stats = if use_selection {
                        scan_selection(reader, &matcher, &options, true, visitor)
                    } else {
                        scan(reader, &matcher, &options, visitor)
                    }
                    .unwrap();
                    (records, stats.bytes, stats.matched_lines)
                };
                let reference = collect(false, false);
                assert_eq!(reference, collect(false, true));
                assert_eq!(reference, collect(true, true));
                assert_eq!(
                    reference.0.iter().map(|record| record.0).collect::<Vec<_>>(),
                    [1, 72, 74]
                );
            }
        }
    }

    #[test]
    fn required_literal_filter_preserves_selected_records_across_chunks() {
        let input = b"other\n\xffbad\nfoo 7\nxyz\nfoo 8\r\nFOO_tail\n0_tail\nA_tail";
        for pattern in [
            r"foo [0-9]",
            r"\A(foo [0-9])\z",
            r"xyz|foo [0-9]",
            r"foo|[0-9]*",
            r"[A-Z]+_tail",
            r"(?m)^[A-Z]+_tail",
            r"X|[A-Z]+_tail",
        ] {
            let matcher = Matcher::compile(
                &[pattern.into()],
                &PatternOptions { crlf: true, ..PatternOptions::default() },
            )
            .unwrap();
            for capacity in 1..=input.len() {
                let collect = |skip_unmatched_records| {
                    let mut selected = Vec::new();
                    let stats = scan(
                        BufReader::with_capacity(capacity, &input[..]),
                        &matcher,
                        &ScanOptions {
                            crlf: true,
                            skip_unmatched_records,
                            ..ScanOptions::default()
                        },
                        |record| {
                            if record.selected {
                                selected.push((
                                    record.line,
                                    record.offset,
                                    record.matches.to_vec(),
                                ));
                            }
                            Ok(ControlFlow::Continue(()))
                        },
                    )
                    .unwrap();
                    (selected, stats)
                };
                assert_eq!(collect(true), collect(false), "{pattern}, capacity {capacity}");
            }
        }
    }
}
