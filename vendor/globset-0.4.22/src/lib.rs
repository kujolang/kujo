/*!
The globset crate provides cross platform single glob and glob set matching.

Glob set matching is the process of matching one or more glob patterns against
a single candidate path simultaneously, and returning all of the globs that
matched. For example, given this set of globs:

* `*.rs`
* `src/lib.rs`
* `src/**/foo.rs`

and a path `src/bar/baz/foo.rs`, then the set would report the first and third
globs as matching.

# Example: one glob

This example shows how to match a single glob against a single file path.

```
use globset::Glob;

let glob = Glob::new("*.rs")?.compile_matcher();

assert!(glob.is_match("foo.rs"));
assert!(glob.is_match("foo/bar.rs"));
assert!(!glob.is_match("Cargo.toml"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

# Example: configuring a glob matcher

This example shows how to use a `GlobBuilder` to configure aspects of match
semantics. In this example, we prevent wildcards from matching path separators.

```
use globset::GlobBuilder;

let glob = GlobBuilder::new("*.rs")
    .literal_separator(true).build()?.compile_matcher();

assert!(glob.is_match("foo.rs"));
assert!(!glob.is_match("foo/bar.rs")); // no longer matches
assert!(!glob.is_match("Cargo.toml"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

# Example: match multiple globs at once

This example shows how to match multiple glob patterns at once.

```
use globset::{Glob, GlobSetBuilder};

let mut builder = GlobSetBuilder::new();
// A GlobBuilder can be used to configure each glob's match semantics
// independently.
builder.add(Glob::new("*.rs")?);
builder.add(Glob::new("src/lib.rs")?);
builder.add(Glob::new("src/**/foo.rs")?);
let set = builder.build()?;

assert_eq!(set.matches("src/bar/baz/foo.rs"), vec![0, 2]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

# Syntax

Standard Unix-style glob syntax is supported:

* `?` matches any single character. (If the `literal_separator` option is
  enabled, then `?` can never match a path separator.)
* `*` matches zero or more characters. (If the `literal_separator` option is
  enabled, then `*` can never match a path separator.)
* `**` recursively matches directories but are only legal in three situations.
  First, if the glob starts with <code>\*\*&#x2F;</code>, then it matches
  all directories. For example, <code>\*\*&#x2F;foo</code> matches `foo`
  and `bar/foo` but not `foo/bar`. Secondly, if the glob ends with
  <code>&#x2F;\*\*</code>, then it matches all sub-entries. For example,
  <code>foo&#x2F;\*\*</code> matches `foo/a` and `foo/a/b`, but not `foo`.
  Thirdly, if the glob contains <code>&#x2F;\*\*&#x2F;</code> anywhere within
  the pattern, then it matches zero or more directories. Using `**` anywhere
  else is illegal (N.B. the glob `**` is allowed and means "match everything").
* `{a,b}` matches `a` or `b` where `a` and `b` are arbitrary glob patterns.
  (N.B. Nesting `{...}` is allowed.)
* `[ab]` matches `a` or `b` where `a` and `b` are characters. Use
  `[!ab]` to match any character except for `a` and `b`.
* `[[:alpha:]]`, `[[:digit:]]`, `[[:space:]]` etc. match POSIX character
  classes using ASCII-only definitions. Supported classes: `alnum`, `alpha`,
  `blank`, `cntrl`, `digit`, `graph`, `lower`, `print`, `punct`, `space`,
  `upper`, `xdigit`. These can be combined with regular ranges, e.g.,
  `[[:digit:]a-f]` matches hexadecimal digits.
* Metacharacters such as `*` and `?` can be escaped with character class
  notation. e.g., `[*]` matches `*`.
* When backslash escapes are enabled, a backslash (`\`) will escape all meta
  characters in a glob. If it precedes a non-meta character, then the slash is
  ignored. A `\\` will match a literal `\\`. Note that this mode is only
  enabled on Unix platforms by default, but can be enabled on any platform
  via the `backslash_escape` setting on `Glob`.

A `GlobBuilder` can be used to prevent wildcards from matching path separators,
or to enable case insensitive matching.

# Crate Features

This crate includes optional features that can be enabled if necessary.
These features are not required but may be useful depending on the use case.

The following features are available:

* **arbitrary** -
  Enabling this feature introduces a public dependency on the
  [`arbitrary`](https://crates.io/crates/arbitrary)
  crate. Namely, it implements the `Arbitrary` trait from that crate for the
  [`Glob`] type. This feature is disabled by default.
*/

#![deny(missing_docs)]

use std::{
    borrow::Cow,
    panic::{RefUnwindSafe, UnwindSafe},
    path::Path,
    sync::Arc,
};

use {
    aho_corasick::AhoCorasick,
    bstr::{B, ByteSlice, ByteVec},
    regex_automata::{
        PatternSet,
        meta::Regex,
        util::pool::{Pool, PoolGuard},
    },
};

use crate::{
    glob::{MatchStrategy, ShortWildcard},
    pathutil::{file_name, file_name_ext, normalize_path},
};

pub use crate::glob::{Glob, GlobBuilder, GlobMatcher};

mod fnv;
mod glob;
mod pathutil;

#[cfg(feature = "serde1")]
mod serde_impl;

#[cfg(feature = "log")]
macro_rules! debug {
    ($($token:tt)*) => (::log::debug!($($token)*);)
}

#[cfg(not(feature = "log"))]
macro_rules! debug {
    ($($token:tt)*) => {};
}

/// Represents an error that can occur when parsing a glob pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error {
    /// The original glob provided by the caller.
    glob: Option<String>,
    /// The kind of error.
    kind: ErrorKind,
}

/// The kind of error that can occur when parsing a glob pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// **DEPRECATED**.
    ///
    /// This error used to occur for consistency with git's glob specification,
    /// but the specification now accepts all uses of `**`. When `**` does not
    /// appear adjacent to a path separator or at the beginning/end of a glob,
    /// it is now treated as two consecutive `*` patterns. As such, this error
    /// is no longer used.
    InvalidRecursive,
    /// Occurs when a character class (e.g., `[abc]`) is not closed.
    UnclosedClass,
    /// Occurs when a range in a character (e.g., `[a-z]`) is invalid. For
    /// example, if the range starts with a lexicographically larger character
    /// than it ends with.
    InvalidRange(char, char),
    /// Occurs when a `}` is found without a matching `{`.
    UnopenedAlternates,
    /// Occurs when a `{` is found without a matching `}`.
    UnclosedAlternates,
    /// **DEPRECATED**.
    ///
    /// This error used to occur when an alternating group was nested inside
    /// another alternating group, e.g., `{{a,b},{c,d}}`. However, this is now
    /// supported and as such this error cannot occur.
    NestedAlternates,
    /// Occurs when alternating groups are nested too deeply.
    TooManyNestedAlternates,
    /// Occurs when an unescaped '\' is found at the end of a glob.
    DanglingEscape,
    /// An error associated with parsing or compiling a regex.
    Regex(String),
}

impl std::error::Error for Error {
    fn description(&self) -> &str {
        self.kind.description()
    }
}

impl Error {
    /// Return the glob that caused this error, if one exists.
    pub fn glob(&self) -> Option<&str> {
        self.glob.as_ref().map(|s| &**s)
    }

    /// Return the kind of this error.
    pub fn kind(&self) -> &ErrorKind {
        &self.kind
    }
}

impl ErrorKind {
    fn description(&self) -> &str {
        match *self {
            ErrorKind::InvalidRecursive => {
                "invalid use of **; must be one path component"
            }
            ErrorKind::UnclosedClass => {
                "unclosed character class; missing ']'"
            }
            ErrorKind::InvalidRange(_, _) => "invalid character range",
            ErrorKind::UnopenedAlternates => {
                "unopened alternate group; missing '{' \
                (maybe escape '}' with '[}]'?)"
            }
            ErrorKind::UnclosedAlternates => {
                "unclosed alternate group; missing '}' \
                (maybe escape '{' with '[{]'?)"
            }
            ErrorKind::NestedAlternates => {
                "nested alternate groups are not allowed"
            }
            ErrorKind::TooManyNestedAlternates => {
                "alternate groups nested too deeply"
            }
            ErrorKind::DanglingEscape => "dangling '\\'",
            ErrorKind::Regex(ref err) => err,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.glob {
            None => self.kind.fmt(f),
            Some(ref glob) => {
                write!(f, "error parsing glob '{}': {}", glob, self.kind)
            }
        }
    }
}

impl std::fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            ErrorKind::InvalidRecursive
            | ErrorKind::UnclosedClass
            | ErrorKind::UnopenedAlternates
            | ErrorKind::UnclosedAlternates
            | ErrorKind::NestedAlternates
            | ErrorKind::TooManyNestedAlternates
            | ErrorKind::DanglingEscape
            | ErrorKind::Regex(_) => write!(f, "{}", self.description()),
            ErrorKind::InvalidRange(s, e) => {
                write!(f, "invalid range; '{}' > '{}'", s, e)
            }
        }
    }
}

fn new_regex(pat: &str, eager_dfa: bool) -> Result<Regex, Error> {
    regex_with_pool(pat, eager_dfa, None)
}

fn regex_with_pool(
    pat: &str,
    eager_dfa: bool,
    pool_capacity: Option<usize>,
) -> Result<Regex, Error> {
    let syntax = regex_automata::util::syntax::Config::new()
        .utf8(false)
        .dot_matches_new_line(true);
    let config = Regex::config()
        .dfa(eager_dfa)
        .which_captures(regex_automata::nfa::thompson::WhichCaptures::None)
        .utf8_empty(false)
        .nfa_size_limit(Some(10 * (1 << 20)))
        .hybrid_cache_capacity(10 * (1 << 20));
    let config = configured_pool(config, pool_capacity);
    Regex::builder().syntax(syntax).configure(config).build(pat).map_err(
        |err| Error {
            glob: Some(pat.to_string()),
            kind: ErrorKind::Regex(err.to_string()),
        },
    )
}

fn configured_pool(
    config: regex_automata::meta::Config,
    capacity: Option<usize>,
) -> regex_automata::meta::Config {
    match capacity {
        None => config,
        Some(capacity) => config.pool_capacity(capacity),
    }
}

fn new_regex_set(
    pats: Vec<String>,
    pool_capacity: Option<usize>,
) -> Result<Regex, Error> {
    let syntax = regex_automata::util::syntax::Config::new()
        .utf8(false)
        .dot_matches_new_line(true);
    let config = Regex::config()
        // Rule sets are compiled before the first directory can be visited.
        // Let the hybrid DFA build only the states that candidates use.
        .dfa(false)
        .match_kind(regex_automata::MatchKind::All)
        .which_captures(regex_automata::nfa::thompson::WhichCaptures::None)
        .utf8_empty(false)
        .nfa_size_limit(Some(10 * (1 << 20)))
        .hybrid_cache_capacity(10 * (1 << 20));
    Regex::builder()
        .syntax(syntax)
        .configure(configured_pool(config, pool_capacity))
        .build_many(&pats)
        .map_err(|err| Error {
            glob: None,
            kind: ErrorKind::Regex(err.to_string()),
        })
}

/// GlobSet represents a group of globs that can be matched together in a
/// single pass.
#[derive(Clone)]
pub struct GlobSet {
    len: usize,
    strats: Vec<GlobSetMatchStrategy>,
    pats: Vec<Glob>,
}

impl std::fmt::Debug for GlobSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("GlobSet").field(&self.pats).finish()
    }
}

impl GlobSet {
    /// Create a new [`GlobSetBuilder`]. A `GlobSetBuilder` can be used to add
    /// new patterns. Once all patterns have been added, `build` should be
    /// called to produce a `GlobSet`, which can then be used for matching.
    #[inline]
    pub fn builder() -> GlobSetBuilder {
        GlobSetBuilder::new()
    }

    /// Create an empty `GlobSet`. An empty set matches nothing.
    #[inline]
    pub const fn empty() -> GlobSet {
        GlobSet { len: 0, strats: vec![], pats: vec![] }
    }

    /// Restrict matching to paths beginning with the given component.
    /// Keep the original pattern indices and all compilation diagnostics.
    #[cfg(target_os = "linux")]
    #[doc(hidden)]
    pub fn restrict_to_component(&mut self, component: &str) {
        for strategy in &mut self.strats {
            match strategy {
                GlobSetMatchStrategy::Wildcard(globs) => {
                    globs.rules.retain(|(_, glob)| glob.may_match_under(component));
                    globs.reindex();
                }
                GlobSetMatchStrategy::RequiredExtension(exts) => {
                    for group in exts.0.values_mut() {
                        group.retain(|(_, matcher)| match matcher {
                            ExtensionMatcher::Wildcard(glob) => glob.may_match_under(component),
                            ExtensionMatcher::Regex(_) => true,
                        });
                    }
                }
                _ => {}
            }
        }
    }

    /// Whether every compiled pattern matches using only a file's basename.
    #[cfg(target_os = "linux")]
    #[doc(hidden)]
    pub fn uses_only_basename(&self) -> bool {
        self.strats.iter().all(|strategy| match strategy {
            GlobSetMatchStrategy::BasenameLiteral(_) | GlobSetMatchStrategy::Extension(_) => true,
            GlobSetMatchStrategy::Regex(strategy) => strategy.basename,
            GlobSetMatchStrategy::RequiredExtension(strategy) => {
                strategy.0.values().flatten().all(|(_, matcher)| {
                    matches!(matcher, ExtensionMatcher::Wildcard(glob) if glob.uses_basename())
                })
            }
            GlobSetMatchStrategy::Wildcard(globs) => {
                globs.rules.iter().all(|(_, glob)| glob.uses_basename())
            }
            _ => false,
        })
    }

    /// Returns true if this set is empty, and therefore matches nothing.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the number of globs in this set.
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns true if any glob in this set matches the path given.
    pub fn is_match<P: AsRef<Path>>(&self, path: P) -> bool {
        self.is_match_candidate(&Candidate::new(path.as_ref()))
    }

    /// Returns true if any glob in this set matches the path given.
    ///
    /// This takes a Candidate as input, which can be used to amortize the
    /// cost of preparing a path for matching.
    pub fn is_match_candidate(&self, path: &Candidate<'_>) -> bool {
        if self.is_empty() {
            return false;
        }
        for strat in &self.strats {
            if strat.is_match(path) {
                return true;
            }
        }
        false
    }

    /// Returns true if all globs in this set match the path given.
    ///
    /// This will return true if the set of globs is empty, as in that case all
    /// `0` of the globs will match.
    ///
    /// ```
    /// use globset::{Glob, GlobSetBuilder};
    ///
    /// let mut builder = GlobSetBuilder::new();
    /// builder.add(Glob::new("src/*").unwrap());
    /// builder.add(Glob::new("**/*.rs").unwrap());
    /// let set = builder.build().unwrap();
    ///
    /// assert!(set.matches_all("src/foo.rs"));
    /// assert!(!set.matches_all("src/bar.c"));
    /// assert!(!set.matches_all("test.rs"));
    /// ```
    pub fn matches_all<P: AsRef<Path>>(&self, path: P) -> bool {
        self.matches_all_candidate(&Candidate::new(path.as_ref()))
    }

    /// Returns true if all globs in this set match the path given.
    ///
    /// This takes a Candidate as input, which can be used to amortize the cost
    /// of preparing a path for matching.
    ///
    /// This will return true if the set of globs is empty, as in that case all
    /// `0` of the globs will match.
    pub fn matches_all_candidate(&self, path: &Candidate<'_>) -> bool {
        for strat in &self.strats {
            if !strat.matches_all(path) {
                return false;
            }
        }
        true
    }

    /// Returns the sequence number of every glob pattern that matches the
    /// given path.
    pub fn matches<P: AsRef<Path>>(&self, path: P) -> Vec<usize> {
        self.matches_candidate(&Candidate::new(path.as_ref()))
    }

    /// Returns the sequence number of every glob pattern that matches the
    /// given path.
    ///
    /// This takes a Candidate as input, which can be used to amortize the
    /// cost of preparing a path for matching.
    pub fn matches_candidate(&self, path: &Candidate<'_>) -> Vec<usize> {
        let mut into = vec![];
        if self.is_empty() {
            return into;
        }
        self.matches_candidate_into(path, &mut into);
        into
    }

    /// Adds the sequence number of every glob pattern that matches the given
    /// path to the vec given.
    ///
    /// `into` is cleared before matching begins, and contains the set of
    /// sequence numbers (in ascending order) after matching ends. If no globs
    /// were matched, then `into` will be empty.
    pub fn matches_into<P: AsRef<Path>>(
        &self,
        path: P,
        into: &mut Vec<usize>,
    ) {
        self.matches_candidate_into(&Candidate::new(path.as_ref()), into);
    }

    /// Adds the sequence number of every glob pattern that matches the given
    /// path to the vec given.
    ///
    /// `into` is cleared before matching begins, and contains the set of
    /// sequence numbers (in ascending order) after matching ends. If no globs
    /// were matched, then `into` will be empty.
    ///
    /// This takes a Candidate as input, which can be used to amortize the
    /// cost of preparing a path for matching.
    pub fn matches_candidate_into(
        &self,
        path: &Candidate<'_>,
        into: &mut Vec<usize>,
    ) {
        into.clear();
        if self.is_empty() {
            return;
        }
        self.visit_candidate_matches(path, |index| into.push(index));
        into.sort();
        into.dedup();
    }

    /// Returns the highest pattern index matching the candidate and predicate.
    pub fn last_matching_index(
        &self,
        path: &Candidate<'_>,
        include: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let mut last = None;
        let mut visit = |index| {
            if last.is_none_or(|previous| index > previous) && include(index) {
                last = Some(index);
            }
        };
        for strategy in &self.strats {
            // Ignore matching usually rejects every rule. A failed existence
            // check avoids borrowing and clearing the overlapping-match set.
            if let GlobSetMatchStrategy::Regex(regexes) = strategy {
                if regexes.map.len() > 1 && !regexes.is_match(path) {
                    continue;
                }
            }
            strategy.visit_matches(path, &mut visit);
        }
        last
    }

    fn visit_candidate_matches(
        &self,
        path: &Candidate<'_>,
        mut visit: impl FnMut(usize),
    ) {
        for strategy in &self.strats {
            strategy.visit_matches(path, &mut visit);
        }
    }

    /// Builds a new matcher from a collection of Glob patterns.
    ///
    /// Once a matcher is built, no new patterns can be added to it.
    pub fn new<I, G>(globs: I) -> Result<GlobSet, Error>
    where
        I: IntoIterator<Item = G>,
        G: AsRef<Glob>,
    {
        Self::build(globs, |pattern| pattern.as_ref().clone(), None)
    }

    fn build<I, G>(
        globs: I,
        into_owned: impl Fn(G) -> Glob,
        pool_capacity: Option<usize>,
    ) -> Result<GlobSet, Error>
    where
        I: IntoIterator<Item = G>,
        G: AsRef<Glob>,
    {
        let mut it = globs.into_iter().peekable();
        if it.peek().is_none() {
            return Ok(GlobSet::empty());
        }

        let mut len = 0;
        let mut pats = vec![];
        let mut lits = LiteralStrategy::new();
        let mut base_lits = LiteralStrategy::new();
        let mut exts = ExtensionStrategy::new();
        let mut prefixes = MultiStrategyBuilder::new();
        let mut suffixes = MultiStrategyBuilder::new();
        let mut required_exts = RequiredExtensionStrategyBuilder::new();
        let mut base_regexes = vec![];
        let mut regexes = vec![];
        for (i, pattern) in it.enumerate() {
            len += 1;
            let p = pattern.as_ref();
            match MatchStrategy::new(p) {
                MatchStrategy::Literal(lit) => {
                    lits.add(i, lit);
                }
                MatchStrategy::BasenameLiteral(lit) => {
                    base_lits.add(i, lit);
                }
                MatchStrategy::Extension(ext) => {
                    exts.add(i, ext);
                }
                MatchStrategy::Prefix(prefix) => {
                    prefixes.add(i, prefix);
                }
                MatchStrategy::Suffix { suffix, component } => {
                    if component {
                        lits.add(i, suffix[1..].to_string());
                    }
                    suffixes.add(i, suffix);
                }
                MatchStrategy::RequiredExtension(ext) => {
                    required_exts.add(i, ext, p);
                }
                MatchStrategy::BasenameRegex => {
                    base_regexes.push(i);
                }
                MatchStrategy::Regex => {
                    debug!(
                        "glob `{:?}` converted to regex: `{:?}`",
                        p,
                        p.regex()
                    );
                    regexes.push(i);
                }
            }
            pats.push(into_owned(pattern));
        }
        debug!(
            "built glob set; {} literals, {} basenames, {} extensions, \
             {} prefixes, {} suffixes, {} required extensions, \
             {} basename regexes, {} regexes",
            lits.literals.len(),
            base_lits.literals.len(),
            exts.0.len(),
            prefixes.literals.len(),
            suffixes.literals.len(),
            required_exts.0.len(),
            base_regexes.len(),
            regexes.len()
        );
        let mut strats = Vec::with_capacity(8);
        // Only add strategies that are populated
        if !exts.0.is_empty() {
            strats.push(GlobSetMatchStrategy::Extension(exts));
        }
        if !base_lits.literals.is_empty() {
            strats.push(GlobSetMatchStrategy::BasenameLiteral(base_lits));
        }
        if !lits.literals.is_empty() {
            strats.push(GlobSetMatchStrategy::Literal(lits));
        }
        if !suffixes.is_empty() {
            strats.push(GlobSetMatchStrategy::Suffix(suffixes.edge(Edge::Suffix)));
        }
        if !prefixes.is_empty() {
            strats.push(GlobSetMatchStrategy::Prefix(prefixes.edge(Edge::Prefix)));
        }
        if !required_exts.0.is_empty() {
            strats.push(GlobSetMatchStrategy::RequiredExtension(
                required_exts.build(pool_capacity)?,
            ));
        }
        let mut wildcards = Vec::new();
        for (indices, basename) in [(base_regexes, true), (regexes, false)] {
            // Keep byte checks bounded on mixed sets. Very large sets still
            // use the automaton for the whole group.
            let limit = if indices.len() <= 128 { 24 } else { 0 };
            let mut direct = 0;
            let mut builder = MultiStrategyBuilder::new();
            for i in indices {
                let pattern = &pats[i];
                let wildcard = if direct < limit && pattern.glob().len() <= 256 {
                    pattern.short_wildcard()
                } else {
                    None
                };
                if let Some(wildcard) = wildcard {
                    wildcards.push((i, wildcard));
                    direct += 1;
                } else {
                    let regex = if basename {
                        pattern.basename_regex()
                    } else {
                        pattern.regex().to_owned()
                    };
                    builder.add(i, regex);
                }
            }
            if !builder.is_empty() {
                let mut set = builder.regex_set(pool_capacity)?;
                set.basename = basename;
                strats.push(GlobSetMatchStrategy::Regex(set));
            }
        }
        if !wildcards.is_empty() {
            strats.push(GlobSetMatchStrategy::Wildcard(WildcardGroup::new(wildcards)));
        }

        Ok(GlobSet { len, strats, pats })
    }
}

impl Default for GlobSet {
    /// Create a default empty GlobSet.
    fn default() -> Self {
        GlobSet::empty()
    }
}

/// GlobSetBuilder builds a group of patterns that can be used to
/// simultaneously match a file path.
#[derive(Clone)]
pub struct GlobSetBuilder {
    pats: Vec<Glob>,
    pool_capacity: Option<usize>,
}

impl std::fmt::Debug for GlobSetBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlobSetBuilder").field("pats", &self.pats).finish()
    }
}

impl GlobSetBuilder {
    /// Create a new `GlobSetBuilder`. A `GlobSetBuilder` can be used to add new
    /// patterns. Once all patterns have been added, `build` should be called
    /// to produce a [`GlobSet`], which can then be used for matching.
    pub fn new() -> GlobSetBuilder {
        GlobSetBuilder { pats: vec![], pool_capacity: None }
    }

    /// Builds a new matcher from all of the glob patterns added so far.
    ///
    /// Once a matcher is built, no new patterns can be added to it.
    pub fn build(&self) -> Result<GlobSet, Error> {
        GlobSet::build(self.pats.iter(), Glob::clone, self.pool_capacity)
    }

    /// Set the number of cache slots for matchers shared by traversal workers.
    pub fn pool_capacity(&mut self, capacity: usize) -> &mut Self {
        self.pool_capacity = Some(capacity);
        self
    }

    /// Finish this builder and move its patterns into the new matcher.
    pub fn into_set(self) -> Result<GlobSet, Error> {
        GlobSet::build(self.pats, |pattern| pattern, self.pool_capacity)
    }

    /// Add a new pattern to this set.
    pub fn add(&mut self, pat: Glob) -> &mut GlobSetBuilder {
        self.pats.push(pat);
        self
    }
}

/// A candidate path for matching.
///
/// All glob matching in this crate operates on `Candidate` values.
/// Constructing candidates has a very small cost associated with it, so
/// callers may find it beneficial to amortize that cost when matching a single
/// path against multiple globs or sets of globs.
#[derive(Clone)]
pub struct Candidate<'a> {
    path: Cow<'a, [u8]>,
    basename: Cow<'a, [u8]>,
    ext: Cow<'a, [u8]>,
}

impl<'a> std::fmt::Debug for Candidate<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("Candidate")
            .field("path", &self.path.as_bstr())
            .field("basename", &self.basename.as_bstr())
            .field("ext", &self.ext.as_bstr())
            .finish()
    }
}

impl<'a> Candidate<'a> {
    /// Create a new candidate for matching from the given path.
    pub fn new<P: AsRef<Path> + ?Sized>(path: &'a P) -> Candidate<'a> {
        Self::from_cow(Vec::from_path_lossy(path.as_ref()))
    }

    /// Create a new candidate for matching from the given path as a sequence
    /// of bytes.
    ///
    /// Generally speaking, this routine expects the bytes to be
    /// _conventionally_ UTF-8. It is legal for the byte sequence to contain
    /// invalid UTF-8. However, if the bytes are in some other encoding that
    /// isn't ASCII compatible (for example, UTF-16), then the results of
    /// matching are unspecified.
    pub fn from_bytes<P: AsRef<[u8]> + ?Sized>(path: &'a P) -> Candidate<'a> {
        Self::from_cow(Cow::Borrowed(path.as_ref()))
    }

    /// The Linux walker already split the final, non-dot directory entry.
    #[cfg(target_os = "linux")]
    #[doc(hidden)]
    pub fn from_linux_leaf(path: &'a [u8], name: &'a [u8]) -> Candidate<'a> {
        debug_assert!(!name.is_empty() && name != b".." && !name.contains(&b'/'));
        debug_assert!(path.ends_with(name));
        let basename = Cow::Borrowed(name);
        let ext = file_name_ext(&basename).unwrap_or(Cow::Borrowed(B("")));
        Candidate { path: Cow::Borrowed(path), basename, ext }
    }

    fn from_cow(path: Cow<'a, [u8]>) -> Candidate<'a> {
        let path = normalize_path(path);
        let basename = file_name(&path).unwrap_or(Cow::Borrowed(B("")));
        let ext = file_name_ext(&basename).unwrap_or(Cow::Borrowed(B("")));
        Candidate { path, basename, ext }
    }

    fn path_prefix(&self, max: usize) -> &[u8] {
        if self.path.len() <= max { &*self.path } else { &self.path[..max] }
    }

    /// Returns the final component, including `..` for regex matching.
    fn basename_for_regex(&self) -> &[u8] {
        // Literal basename strategies skip `..`, but a regex can match it.
        if self.basename.is_empty() && self.path.ends_with(b"..") {
            b".."
        } else {
            &self.basename
        }
    }

    fn path_suffix(&self, max: usize) -> &[u8] {
        if self.path.len() <= max {
            &*self.path
        } else {
            &self.path[self.path.len() - max..]
        }
    }
}

// A position is local to this group. The stored pattern ID still controls
// precedence across groups. Folding bytes only adds candidates, and every
// selected rule is checked by the ordinary wildcard matcher.
#[derive(Clone, Debug)]
struct LeadingBytes {
    paths: [u64; 32],
    names: [u64; 32],
    always: u64,
}

impl LeadingBytes {
    fn candidates(&self, candidate: &Candidate<'_>) -> u64 {
        let mask = |table: &[u64; 32], bytes: &[u8]| {
            bytes.first().map_or(0, |&b| table[usize::from(b & 31)])
        };
        self.always | mask(&self.paths, &candidate.path)
            | mask(&self.names, candidate.basename_for_regex())
    }
}

#[derive(Clone, Debug)]
struct WildcardGroup {
    rules: Vec<(usize, ShortWildcard)>,
    index: Option<Box<LeadingBytes>>,
}

impl WildcardGroup {
    fn new(rules: Vec<(usize, ShortWildcard)>) -> Self {
        let mut group = Self { rules, index: None };
        group.reindex();
        group
    }

    fn reindex(&mut self) {
        self.index = None;
        if !(6..=64).contains(&self.rules.len()) {
            return;
        }
        let mut index = LeadingBytes { paths: [0; 32], names: [0; 32], always: 0 };
        for (i, (_, rule)) in self.rules.iter().enumerate() {
            if let Some((basename, mut buckets)) = rule.leading_buckets() {
                let table = if basename { &mut index.names } else { &mut index.paths };
                while buckets != 0 {
                    table[buckets.trailing_zeros() as usize] |= 1 << i;
                    buckets &= buckets - 1;
                }
            } else {
                index.always |= 1 << i;
            }
        }
        if self.rules.len() - index.always.count_ones() as usize >= 4 {
            self.index = Some(Box::new(index));
        }
    }
}

#[derive(Clone, Debug)]
enum GlobSetMatchStrategy {
    Literal(LiteralStrategy),
    BasenameLiteral(LiteralStrategy),
    Extension(ExtensionStrategy),
    Prefix(EdgeStrategy),
    Suffix(EdgeStrategy),
    RequiredExtension(RequiredExtensionStrategy),
    Regex(RegexSetStrategy),
    Wildcard(WildcardGroup),
}

impl GlobSetMatchStrategy {
    fn is_match(&self, candidate: &Candidate<'_>) -> bool {
        use self::GlobSetMatchStrategy::*;
        match *self {
            Literal(ref s) => s.is_match(candidate.path.as_bytes()),
            BasenameLiteral(ref s) => {
                !candidate.basename.is_empty()
                    && s.is_match(candidate.basename.as_bytes())
            }
            Extension(ref s) => s.is_match(candidate),
            Prefix(ref s) => s.is_match(candidate),
            Suffix(ref s) => s.is_match(candidate),
            RequiredExtension(ref s) => s.is_match(candidate),
            Regex(ref s) => s.is_match(candidate),
            Wildcard(ref globs) => {
                globs.rules.iter().any(|(_, glob)| glob.is_match(candidate))
            }
        }
    }

    fn visit_matches(
        &self,
        candidate: &Candidate<'_>,
        visit: &mut impl FnMut(usize),
    ) {
        use self::GlobSetMatchStrategy::*;
        match *self {
            Literal(ref s) => {
                s.visit_matches(candidate.path.as_bytes(), visit)
            }
            BasenameLiteral(ref s) => {
                if !candidate.basename.is_empty() {
                    s.visit_matches(candidate.basename.as_bytes(), visit);
                }
            }
            Extension(ref s) => s.visit_matches(candidate, visit),
            Prefix(ref s) => s.visit_matches(candidate, visit),
            Suffix(ref s) => s.visit_matches(candidate, visit),
            RequiredExtension(ref s) => s.visit_matches(candidate, visit),
            Regex(ref s) => s.visit_matches(candidate, visit),
            Wildcard(ref globs) => {
                if let Some(index) = &globs.index {
                    let mut bits = index.candidates(candidate);
                    while bits != 0 {
                        let position = bits.trailing_zeros() as usize;
                        bits &= bits - 1;
                        let (id, glob) = &globs.rules[position];
                        if glob.is_match(candidate) {
                            visit(*id);
                        }
                    }
                    return;
                }
                for (index, glob) in &globs.rules {
                    if glob.is_match(candidate) {
                        visit(*index);
                    }
                }
            }
        }
    }

    fn matches_all(&self, candidate: &Candidate<'_>) -> bool {
        use self::GlobSetMatchStrategy::*;
        match *self {
            Literal(ref s) => s.matches_all(candidate.path.as_bytes()),
            BasenameLiteral(ref s) => {
                !candidate.basename.is_empty()
                    && s.matches_all(candidate.basename.as_bytes())
            }
            Extension(ref s) => s.matches_all(candidate),
            Prefix(ref s) => s.matches_all(candidate),
            Suffix(ref s) => s.matches_all(candidate),
            RequiredExtension(ref s) => s.matches_all(candidate),
            Regex(ref s) => s.matches_all(candidate),
            Wildcard(ref globs) => {
                globs.rules.iter().all(|(_, glob)| glob.is_match(candidate))
            }
        }
    }
}

#[derive(Clone, Debug)]
struct PatternIndices {
    first: usize,
    duplicates: Vec<usize>,
}

impl PatternIndices {
    fn new(first: usize) -> Self {
        Self { first, duplicates: Vec::new() }
    }

    fn visit(&self, visit: &mut impl FnMut(usize)) {
        visit(self.first);
        self.duplicates.iter().copied().for_each(visit);
    }
}

#[derive(Clone, Debug)]
struct LiteralStrategy {
    literals: fnv::HashMap<Vec<u8>, PatternIndices>,
    // Literal byte lengths modulo 64, checked before hashing the path.
    lengths: u64,
}

impl LiteralStrategy {
    fn new() -> LiteralStrategy {
        LiteralStrategy { literals: fnv::HashMap::default(), lengths: 0 }
    }

    fn add(&mut self, global_index: usize, lit: String) {
        self.lengths |= 1 << (lit.len() % 64);
        self.literals
            .entry(lit.into_bytes())
            .and_modify(|indices| indices.duplicates.push(global_index))
            .or_insert_with(|| PatternIndices::new(global_index));
    }

    fn is_match(&self, path: &[u8]) -> bool {
        self.may_match_length(path.len()) && self.literals.contains_key(path)
    }

    fn matches_all(&self, path: &[u8]) -> bool {
        self.literals.len() == 1 && self.is_match(path)
    }

    #[inline(never)]
    fn visit_matches(&self, path: &[u8], visit: &mut impl FnMut(usize)) {
        if !self.may_match_length(path.len()) {
            return;
        }
        if let Some(hits) = self.literals.get(path) {
            hits.visit(visit);
        }
    }

    /// Returns whether a length could match, allowing collisions modulo 64.
    fn may_match_length(&self, len: usize) -> bool {
        self.lengths & (1 << (len % 64)) != 0
    }
}

#[derive(Clone, Debug)]
struct ExtensionStrategy(fnv::HashMap<Vec<u8>, PatternIndices>);

impl ExtensionStrategy {
    fn new() -> ExtensionStrategy {
        ExtensionStrategy(fnv::HashMap::default())
    }

    fn add(&mut self, global_index: usize, ext: String) {
        self.0
            .entry(ext.into_bytes())
            .and_modify(|indices| indices.duplicates.push(global_index))
            .or_insert_with(|| PatternIndices::new(global_index));
    }

    fn is_match(&self, candidate: &Candidate<'_>) -> bool {
        if candidate.ext.is_empty() {
            return false;
        }
        self.0.contains_key(candidate.ext.as_bytes())
    }

    fn matches_all(&self, candidate: &Candidate<'_>) -> bool {
        self.0.len() == 1 && self.is_match(candidate)
    }

    #[inline(never)]
    fn visit_matches(
        &self,
        candidate: &Candidate<'_>,
        visit: &mut impl FnMut(usize),
    ) {
        if candidate.ext.is_empty() {
            return;
        }
        if let Some(hits) = self.0.get(candidate.ext.as_bytes()) {
            hits.visit(visit);
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Edge {
    Prefix,
    Suffix,
}

impl Edge {
    fn haystack<'a>(self, candidate: &'a Candidate<'_>, length: usize) -> &'a [u8] {
        match self {
            Self::Prefix => candidate.path_prefix(length),
            Self::Suffix => candidate.path_suffix(length),
        }
    }

    fn matches(self, haystack: &[u8], literal: &[u8]) -> bool {
        match self {
            Self::Prefix => haystack.starts_with(literal),
            Self::Suffix => haystack.ends_with(literal),
        }
    }

    fn accepts(self, matched: aho_corasick::Match, length: usize) -> bool {
        match self {
            Self::Prefix => matched.start() == 0,
            Self::Suffix => matched.end() == length,
        }
    }
}

#[derive(Clone, Debug)]
enum EdgeMatcher {
    Direct(Vec<String>),
    Automaton(AhoCorasick),
}

#[derive(Clone, Debug)]
struct EdgeStrategy {
    edge: Edge,
    matcher: EdgeMatcher,
    map: Vec<usize>,
    longest: usize,
}

impl EdgeStrategy {
    fn is_match(&self, candidate: &Candidate<'_>) -> bool {
        let path = self.edge.haystack(candidate, self.longest);
        match &self.matcher {
            EdgeMatcher::Direct(literals) => literals.iter().any(|literal| {
                self.edge.matches(path, literal.as_bytes())
            }),
            EdgeMatcher::Automaton(matcher) => matcher.find_overlapping_iter(path)
                .any(|matched| self.edge.accepts(matched, path.len())),
        }
    }

    fn matches_all(&self, candidate: &Candidate<'_>) -> bool {
        let mut count = 0;
        self.visit_matches(candidate, &mut |_| count += 1);
        count == self.map.len()
    }

    fn visit_matches(
        &self,
        candidate: &Candidate<'_>,
        visit: &mut impl FnMut(usize),
    ) {
        let path = self.edge.haystack(candidate, self.longest);
        match &self.matcher {
            EdgeMatcher::Direct(literals) => {
                for (index, literal) in literals.iter().enumerate() {
                    if self.edge.matches(path, literal.as_bytes()) {
                        visit(self.map[index]);
                    }
                }
            }
            EdgeMatcher::Automaton(matcher) => {
                for matched in matcher.find_overlapping_iter(path) {
                    if self.edge.accepts(matched, path.len()) {
                        visit(self.map[matched.pattern()]);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
struct RequiredExtensionStrategy(
    fnv::HashMap<Vec<u8>, Vec<(usize, ExtensionMatcher)>>,
);

impl RequiredExtensionStrategy {
    fn is_match(&self, candidate: &Candidate<'_>) -> bool {
        if candidate.ext.is_empty() {
            return false;
        }
        match self.0.get(candidate.ext.as_bytes()) {
            None => false,
            Some(patterns) => {
                for &(_, ref pattern) in patterns {
                    if pattern.is_match(candidate) {
                        return true;
                    }
                }
                false
            }
        }
    }

    fn matches_all(&self, candidate: &Candidate<'_>) -> bool {
        if self.0.len() != 1 || candidate.ext.is_empty() {
            return false;
        }
        if let Some(patterns) = self.0.get(candidate.ext.as_bytes()) {
            for &(_, ref pattern) in patterns {
                if !pattern.is_match(candidate) {
                    return false;
                }
            }
            true
        } else {
            false
        }
    }

    #[inline(never)]
    fn visit_matches(
        &self,
        candidate: &Candidate<'_>,
        visit: &mut impl FnMut(usize),
    ) {
        if candidate.ext.is_empty() {
            return;
        }
        if let Some(patterns) = self.0.get(candidate.ext.as_bytes()) {
            for &(global_index, ref pattern) in patterns {
                if pattern.is_match(candidate) {
                    visit(global_index);
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
struct RegexSetStrategy {
    matcher: Regex,
    map: Vec<usize>,
    basename: bool,
    // We use a pool of PatternSets to hopefully allocating a fresh one on each
    // call.
    //
    // TODO: In the next semver breaking release, we should drop this pool and
    // expose an opaque type that wraps PatternSet. Then callers can provide
    // it to `matches_candidate_into` directly. Callers might still want to use a pool
    // or similar to amortize allocation, but that matches the status quo and
    // absolves us of needing to do it here.
    patset: Arc<Pool<PatternSet, PatternSetPoolFn>>,
}

type PatternSetPoolFn =
    Box<dyn Fn() -> PatternSet + Send + Sync + UnwindSafe + RefUnwindSafe>;

impl RegexSetStrategy {
    /// Returns the part of the path matched by these regexes.
    fn haystack<'a>(&self, candidate: &'a Candidate<'_>) -> &'a [u8] {
        if self.basename {
            candidate.basename_for_regex()
        } else {
            &candidate.path
        }
    }

    fn is_match(&self, candidate: &Candidate<'_>) -> bool {
        self.matcher.is_match(self.haystack(candidate))
    }

    fn find_matches(
        &self,
        candidate: &Candidate<'_>,
    ) -> PoolGuard<'_, PatternSet, PatternSetPoolFn> {
        let input = regex_automata::Input::new(self.haystack(candidate));
        let mut patset = self.patset.get();
        patset.clear();
        self.matcher.which_overlapping_matches(&input, &mut patset);
        patset
    }

    fn matches_all(&self, candidate: &Candidate<'_>) -> bool {
        if self.map.len() == 1 {
            return self.is_match(candidate);
        }
        let patset = self.find_matches(candidate);
        patset.is_full()
    }

    fn visit_matches(
        &self,
        candidate: &Candidate<'_>,
        visit: &mut impl FnMut(usize),
    ) {
        if let &[global_index] = self.map.as_slice() {
            if self.is_match(candidate) {
                visit(global_index);
            }
            return;
        }
        let patset = self.find_matches(candidate);
        for i in patset.iter() {
            visit(self.map[i]);
        }
        PoolGuard::put(patset);
    }
}

#[derive(Clone, Debug)]
struct MultiStrategyBuilder {
    literals: Vec<String>,
    map: Vec<usize>,
    longest: usize,
}

impl MultiStrategyBuilder {
    fn new() -> MultiStrategyBuilder {
        MultiStrategyBuilder { literals: vec![], map: vec![], longest: 0 }
    }

    fn add(&mut self, global_index: usize, literal: String) {
        if literal.len() > self.longest {
            self.longest = literal.len();
        }
        self.map.push(global_index);
        self.literals.push(literal);
    }

    fn edge(self, edge: Edge) -> EdgeStrategy {
        let matcher = if self.literals.len() <= 4 {
            EdgeMatcher::Direct(self.literals)
        } else {
            EdgeMatcher::Automaton(AhoCorasick::new(&self.literals).unwrap())
        };
        EdgeStrategy { edge, matcher, map: self.map, longest: self.longest }
    }

    fn regex_set(
        self,
        pool_capacity: Option<usize>,
    ) -> Result<RegexSetStrategy, Error> {
        let matcher = new_regex_set(self.literals, pool_capacity)?;
        let pattern_len = matcher.pattern_len();
        let create: PatternSetPoolFn =
            Box::new(move || PatternSet::new(pattern_len));
        let patset = match pool_capacity {
            Some(capacity) => Pool::with_capacity(capacity, create),
            None => Pool::new(create),
        };
        Ok(RegexSetStrategy {
            matcher,
            map: self.map,
            basename: false,
            patset: Arc::new(patset),
        })
    }

    fn is_empty(&self) -> bool {
        self.literals.is_empty()
    }
}

#[cfg(test)]
#[test]
fn last_matching_index_handles_misses_and_filtered_overlapping_regexes() {
    let mut builder = GlobSetBuilder::new();
    builder.add(Glob::new("[ab]at?").unwrap());
    builder.add(Glob::new("[bc]at?").unwrap());
    builder.add(Glob::new("bat1").unwrap());
    let set = builder.build().unwrap();

    assert_eq!(set.last_matching_index(&Candidate::new("dog1"), |_| true), None);
    assert_eq!(set.last_matching_index(&Candidate::new("bat1"), |_| true), Some(2));
    assert_eq!(set.last_matching_index(&Candidate::new("bat1"), |index| index == 0), Some(0));
}

#[derive(Clone, Debug)]
enum ExtensionMatcher {
    Wildcard(ShortWildcard),
    Regex(Regex),
}

impl ExtensionMatcher {
    fn is_match(&self, candidate: &Candidate<'_>) -> bool {
        match self {
            Self::Wildcard(wildcard) => wildcard.is_match(candidate),
            Self::Regex(regex) => regex.is_match(candidate.path.as_bytes()),
        }
    }
}

#[derive(Clone, Debug)]
enum ExtensionPattern {
    Wildcard(ShortWildcard),
    Regex(String),
}

#[derive(Clone, Debug)]
struct RequiredExtensionStrategyBuilder(
    fnv::HashMap<Vec<u8>, Vec<(usize, ExtensionPattern)>>,
);

impl RequiredExtensionStrategyBuilder {
    fn new() -> RequiredExtensionStrategyBuilder {
        RequiredExtensionStrategyBuilder(fnv::HashMap::default())
    }

    fn add(&mut self, global_index: usize, ext: String, glob: &Glob) {
        let pattern = match glob.short_wildcard() {
            Some(wildcard) => ExtensionPattern::Wildcard(wildcard),
            None => ExtensionPattern::Regex(glob.regex().to_owned()),
        };
        self.0
            .entry(ext.into_bytes())
            .or_default()
            .push((global_index, pattern));
    }

    fn build(
        self,
        pool_capacity: Option<usize>,
    ) -> Result<RequiredExtensionStrategy, Error> {
        let mut exts = fnv::HashMap::default();
        for (ext, patterns) in self.0 {
            let mut compiled = Vec::with_capacity(patterns.len());
            for (global_index, pattern) in patterns {
                let matcher = match pattern {
                    ExtensionPattern::Wildcard(wildcard) => {
                        ExtensionMatcher::Wildcard(wildcard)
                    }
                    // The extension already restricts the candidates, so a
                    // lazy DFA suffices for the general glob.
                    ExtensionPattern::Regex(regex) => {
                        ExtensionMatcher::Regex(regex_with_pool(
                            &regex, false, pool_capacity,
                        )?)
                    }
                };
                compiled.push((global_index, matcher));
            }
            exts.insert(ext, compiled);
        }
        Ok(RequiredExtensionStrategy(exts))
    }
}

/// Escape meta-characters within the given glob pattern.
///
/// The escaping works by surrounding meta-characters with brackets. For
/// example, `*` becomes `[*]`.
///
/// # Example
///
/// ```
/// use globset::escape;
///
/// assert_eq!(escape("foo*bar"), "foo[*]bar");
/// assert_eq!(escape("foo?bar"), "foo[?]bar");
/// assert_eq!(escape("foo[bar"), "foo[[]bar");
/// assert_eq!(escape("foo]bar"), "foo[]]bar");
/// assert_eq!(escape("foo{bar"), "foo[{]bar");
/// assert_eq!(escape("foo}bar"), "foo[}]bar");
/// ```
pub fn escape(s: &str) -> String {
    let mut escaped = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            // note that ! does not need escaping because it is only special
            // inside brackets
            '?' | '*' | '[' | ']' | '{' | '}' => {
                escaped.push('[');
                escaped.push(c);
                escaped.push(']');
            }
            c => {
                escaped.push(c);
            }
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use crate::glob::{Glob, GlobBuilder};

    use super::{GlobSet, GlobSetBuilder};

    fn build_glob_set(globs: &[&str]) -> GlobSet {
        let mut builder = GlobSetBuilder::new();
        for glob in globs {
            builder.add(Glob::new(glob).unwrap());
        }
        builder.build().unwrap()
    }

    #[test]
    fn bounded_affix_sets_keep_overlaps_duplicates_and_order() {
        use super::Candidate;

        for n in 1..=5 {
            let patterns = ["src*", "*main", "src/*", "*main", "s*", "*ain",
                            "src*", "*in", "src/m*", "*n"];
            let patterns = &patterns[..2 * n];
            let set = build_glob_set(patterns);
            let oracle: Vec<_> = patterns.iter()
                .map(|p| Glob::new(p).unwrap().compile_matcher())
                .collect();
            for path in ["src/main", "src/main/", "main", "s", "x/main", ""] {
                let hits: Vec<_> = oracle.iter().enumerate()
                    .filter_map(|(i, glob)| glob.is_match(path).then_some(i))
                    .collect();
                assert_eq!(set.matches(path), hits);
                assert_eq!(set.is_match(path), !hits.is_empty());
                assert_eq!(set.matches_all(path), hits.len() == patterns.len());
                assert_eq!(
                    set.last_matching_index(&Candidate::new(path), |i| i % 2 == 0),
                    hits.into_iter().rev().find(|i| i % 2 == 0),
                );
            }
        }
    }

    #[test]
    fn bounded_globs_match_regex_with_mixed_strategies() {
        use super::Candidate;

        let short = vec![
            "**/a[bc]*.txt".to_owned(),
            "a/**/[!b]?.txt".to_owned(),
            "a/**/z*?.txt".to_owned(),
            "a/**".to_owned(),
            "{a,b}/*.txt".to_owned(),
            "b/**/*.md".to_owned(),
        ];
        let long = (0..40).map(|i| format!("**/name{i:02}*[ab]?.txt")).collect();
        for separator in [false, true] {
            for patterns in [&short, &long] {
                let mut builder = GlobSetBuilder::new();
                let mut regexes = Vec::new();
                for pattern in patterns {
                    let glob = GlobBuilder::new(pattern)
                        .literal_separator(separator)
                        .build()
                        .unwrap();
                    regexes.push(glob.compile_matcher());
                    builder.add(glob);
                }
                let set = builder.build().unwrap();
                let mut found = Vec::new();
                for path in [
                    "", ".", "/", "ac.txt", "a/ac.txt", "a/nested/ac.txt",
                    "a/b7.txt", "a/nested/z7.txt", "b/a.md", "b/deep/a.md",
                    "name00ab.txt", "src/name23ab.txt", "src/name24ab.txt",
                    "src/name39ab.txt", "src/name40ab.txt", "a/zé.txt",
                    "a/z\n.txt",
                ] {
                    let candidate = Candidate::new(path);
                    let expected: Vec<_> = regexes
                        .iter()
                        .enumerate()
                        .filter_map(|(i, regex)| {
                            regex.is_match_candidate(&candidate).then_some(i)
                        })
                        .collect();
                    set.matches_candidate_into(&candidate, &mut found);
                    assert_eq!(found, expected, "{path:?}, separator={separator}");
                    assert_eq!(set.is_match_candidate(&candidate), !expected.is_empty());
                    assert_eq!(
                        set.matches_all_candidate(&candidate),
                        expected.len() == patterns.len(),
                    );
                }
            }
        }
    }

    #[test]
    fn literal_edge_strategies_match_with_and_without_an_automaton() {
        use super::{EdgeMatcher, GlobSetMatchStrategy};

        for count in [4, 5] {
            let patterns = (0..count).map(|index| format!("prefix-{index}*"))
                .chain((0..count).map(|index| format!("*suffix-{index}")));
            let set = GlobSet::new(patterns.map(|pattern| Glob::new(&pattern).unwrap())).unwrap();
            let edges: Vec<_> = set.strats.iter().filter_map(|strategy| match strategy {
                GlobSetMatchStrategy::Prefix(edge) | GlobSetMatchStrategy::Suffix(edge) => Some(edge),
                _ => None,
            }).collect();
            assert_eq!(edges.len(), 2);
            for edge in edges {
                assert_eq!(matches!(edge.matcher, EdgeMatcher::Direct(_)), count == 4);
            }
            assert_eq!(set.matches("prefix-3/middle/suffix-3"), vec![3, count + 3]);
        }
    }

    #[test]
    fn mixed_wildcard_groups_keep_the_byte_checks_bounded() {
        use super::GlobSetMatchStrategy;

        let mut builder = GlobSetBuilder::new();
        for index in 0..30 {
            builder.add(
                GlobBuilder::new(&format!("**/entry-{index:03}*"))
                    .literal_separator(true)
                    .build()
                    .unwrap(),
            );
        }
        builder.add(
            GlobBuilder::new("**/entry-[0-9][0-9][0-9]*")
                .literal_separator(true)
                .build()
                .unwrap(),
        );
        let set = builder.into_set().unwrap();
        assert!(set.strats.iter().any(|strategy| {
            matches!(strategy, GlobSetMatchStrategy::Wildcard(globs) if globs.rules.len() == 24 && globs.index.is_some())
        }));
        assert_eq!(set.matches("deep/entry-003-suffix"), vec![3, 30]);
        assert_eq!(set.matches("deep/entry-025-suffix"), vec![25, 30]);
    }

    #[test]
    fn a_lone_regex_retains_its_index_in_a_mixed_set() {
        let mut builder = GlobSetBuilder::new();
        builder.add(Glob::new("logs/run-a").unwrap());
        builder.add(Glob::new("logs/run-{a,b}").unwrap());
        let set = builder.into_set().unwrap();
        assert!(set.strats.iter().any(|strategy| matches!(
            strategy,
            super::GlobSetMatchStrategy::Regex(regex) if regex.map == [1]
        )));
        let candidate = super::Candidate::new("logs/run-a");
        assert_eq!(set.matches_candidate(&candidate), [0, 1]);
        assert!(set.matches_all_candidate(&candidate));
        assert_eq!(set.last_matching_index(&candidate, |i| i != 1), Some(0));
        assert!(set.matches("logs/run-c").is_empty());
    }

    #[test]
    fn small_wildcard_groups_preserve_pattern_order() {
        use super::{Candidate, GlobSetMatchStrategy};

        let patterns = [
            "artifacts/walkthrough*",
            "**/.output-*",
            "video-*/snapshots",
            "**/source-?",
            "artifacts/walkthrough*",
        ];
        let paths = [
            "artifacts/walkthrough",
            "artifacts/walkthrough-last",
            "artifacts/walkthrough/next",
            "deep/.output-metadata",
            "video-foo/snapshots",
            "deep/source-a",
            "unrelated",
        ];
        for literal_separator in [false, true] {
            let globs: Vec<_> = patterns
                .iter()
                .map(|pattern| {
                    GlobBuilder::new(pattern)
                        .literal_separator(literal_separator)
                        .build()
                        .unwrap()
                })
                .collect();
            let set = GlobSet::new(&globs).unwrap();
            if literal_separator {
                assert!(set.strats.iter().any(|strategy| {
                    matches!(strategy, GlobSetMatchStrategy::Wildcard(_))
                }));
            }
            let oracle: Vec<_> =
                globs.iter().map(Glob::compile_matcher).collect();
            for path in paths {
                let candidate = Candidate::new(path);
                let expected: Vec<_> = oracle
                    .iter()
                    .enumerate()
                    .filter_map(|(i, glob)| {
                        glob.is_match_candidate(&candidate).then_some(i)
                    })
                    .collect();
                assert_eq!(set.matches_candidate(&candidate), expected);
                for bound in 0..=globs.len() {
                    assert_eq!(
                        set.last_matching_index(&candidate, |index| index < bound),
                        expected.iter().copied().rev().find(|&index| index < bound),
                    );
                }
                assert_eq!(
                    set.is_match_candidate(&candidate),
                    !expected.is_empty()
                );
                assert_eq!(
                    set.matches_all_candidate(&candidate),
                    expected.len() == globs.len()
                );
            }
        }
    }

    #[test]
    fn extension_wildcards_agree_with_regex() {
        use super::{Candidate, MatchStrategy, new_regex};

        let patterns = [
            "**/*.rs.bk",
            "src/*/config.toml",
            "artifacts/*.json",
            "**/.watchdog-*.tmp",
            "a*aa.txt",
            "prefix*suffix.txt",
            "café*.txt",
            r"quoted\**.txt",
        ];
        let paths: &[&[u8]] = &[
            b"src/config.toml",
            b"src/v1/config.toml",
            b"src/v1/deep/config.toml",
            b".rs.bk",
            b"test/path/.rs.bk",
            b"other/watchdog.tmp",
            b"other/.watchdog-.tmp",
            b"other/.watchdog-\xff.tmp",
            b"artifacts/test.json",
            b"artifacts/nested/test.json",
            b"prefixsuffix.txt",
            b"prefix/child/suffix.txt",
            b"prefix\nsuffix.txt",
            b"prefixsuffix.txt\n",
            b"aa.txt",
            b"aaa.txt",
            b"quoted*.txt",
            "café.例.txt".as_bytes(),
            b"",
        ];

        for literal_separator in [false, true] {
            let mut builder = GlobSetBuilder::new();
            let mut reference = vec![];
            for pattern in patterns {
                let glob = GlobBuilder::new(pattern)
                    .backslash_escape(true)
                    .literal_separator(literal_separator)
                    .build()
                    .unwrap();
                if !pattern.starts_with("**/") || literal_separator {
                    assert!(matches!(
                        MatchStrategy::new(&glob),
                        MatchStrategy::RequiredExtension(_)
                    ));
                    assert!(glob.short_wildcard().is_some());
                }
                reference.push(new_regex(glob.regex(), true).unwrap());
                builder.add(glob);
            }
            let set = builder.build().unwrap();
            for path in paths {
                let candidate = Candidate::from_bytes(path);
                let expected: Vec<_> = reference
                    .iter()
                    .enumerate()
                    .filter_map(|(i, pattern)| pattern.is_match(&candidate.path).then_some(i))
                    .collect();
                assert_eq!(
                    set.matches_candidate(&candidate), expected, "{path:?}"
                );
                assert_eq!(
                    set.is_match_candidate(&candidate),
                    !expected.is_empty(),
                    "{path:?}"
                );
                assert_eq!(
                    set.matches_all_candidate(&candidate),
                    expected.len() == set.len(),
                    "{path:?}"
                );
            }
        }
    }

    #[test]
    fn debug_impl_is_concise() {
        let set = build_glob_set(&["src/**/*.rs", "*.c"]);
        assert_eq!(
            format!("{:?}", set),
            r#"GlobSet([Glob("src/**/*.rs"), Glob("*.c")])"#
        );
        assert_eq!(format!("{:?}", GlobSet::empty()), "GlobSet([])");
    }

    #[test]
    fn set_works() {
        let set = build_glob_set(&["src/**/*.rs", "*.c", "src/lib.rs"]);

        assert!(set.is_match("foo.c"));
        assert!(set.is_match("src/foo.c"));
        assert!(!set.is_match("foo.rs"));
        assert!(!set.is_match("tests/foo.rs"));
        assert!(set.is_match("src/foo.rs"));
        assert!(set.is_match("src/grep/src/main.rs"));

        assert!(!set.matches_all("src/lib.rs"));
        assert!(!set.matches_all("src/a/b.c"));

        let matches = set.matches("src/lib.rs");
        assert_eq!(2, matches.len());
        assert_eq!(0, matches[0]);
        assert_eq!(2, matches[1]);
    }

    #[test]
    fn empty_set_works() {
        let set = GlobSetBuilder::new().build().unwrap();
        assert!(!set.is_match(""));
        assert!(!set.is_match("a"));
        assert!(set.matches_all("a"));
    }

    #[test]
    fn matches_all_literals() {
        let set = build_glob_set(&["abc", "def"]);

        assert!(!set.matches_all("abc"));
        assert!(!set.matches_all("def"));

        let set = build_glob_set(&["abc"]);

        assert!(set.matches_all("abc"));
    }

    #[test]
    fn matches_all_basename_literals() {
        let set = build_glob_set(&["**/abc", "**/a.c"]);

        assert!(!set.matches_all("foo/abc"));
        assert!(!set.matches_all("foo/a.c"));

        let set = build_glob_set(&["**/a.c"]);
        assert!(set.matches_all("foo/a.c"));
    }

    #[test]
    fn matches_all_extensions() {
        let set = build_glob_set(&["**/*.rs", "**/*.c"]);

        assert!(!set.matches_all("foo/a.rs"));
        assert!(!set.matches_all("foo/a.c"));

        let set = build_glob_set(&["**/*.rs", "*.rs"]);
        assert!(set.matches_all("foo/a.rs"));
    }

    #[test]
    fn matches_all_required_extensions() {
        let set = build_glob_set(&["*.rs", "**/m*.rs", "a/*.rs"]);

        assert!(set.matches_all("a/main.rs"));

        assert!(!set.matches_all("main.rs"));
        assert!(!set.matches_all("a/lib.rs"));

        let set = build_glob_set(&["x/m*.a", "y/n*.b"]);

        for (path, index) in [("x/mt.a", 0), ("y/nz.b", 1)] {
            assert_eq!(set.matches(path), vec![index]);
            assert!(!set.matches_all(path));
            assert!(!set.matches_all_candidate(&crate::Candidate::new(path)));
        }
    }

    #[test]
    fn matches_all_prefix() {
        let set = build_glob_set(&["a*", "ab*", "ab/c*"]);

        assert!(set.matches_all("ab/c/def"));
        assert!(set.matches_all("ab/cd"));

        assert!(!set.matches_all("abc"));
        assert!(!set.matches_all("ab/x"));
        assert!(!set.matches_all("a"));
    }

    #[test]
    fn matches_all_suffix() {
        let set = build_glob_set(&["*.rs", "*s", "*/main.rs"]);

        assert!(set.matches_all("a/b/c/main.rs"));

        assert!(!set.matches_all("foo.rs"));
        assert!(!set.matches_all("as"));
    }

    #[test]
    fn matches_all_regex() {
        let set = GlobSet::new(&[
            GlobBuilder::new("c*").case_insensitive(true).build().unwrap(),
            Glob::new("*{rs,c}").unwrap(),
        ])
        .unwrap();

        assert!(set.matches_all("c/main.rs"));
        assert!(set.matches_all("C/main.c"));

        assert!(!set.matches_all("Ca"));
        assert!(!set.matches_all("foo.c"));
    }

    #[test]
    fn basename_regex_with_path_rules() {
        let globs: Vec<_> = ["**/.venv*", "**/*.py[cod]", "src/*"]
            .iter()
            .map(|pattern| {
                GlobBuilder::new(pattern)
                    .literal_separator(true)
                    .build()
                    .unwrap()
            })
            .collect();
        let set = GlobSet::new(globs).unwrap();
        assert_eq!(set.matches("src/module.pyc"), vec![1, 2]);
        assert_eq!(set.matches("src/nested/module.pyc"), vec![1]);
        assert_eq!(set.matches("src/.venv-new"), vec![0, 2]);
        assert!(set.matches_all("src/.venv.pyc"));
        assert!(!set.matches_all("src/nested/.venv.pyc"));
    }

    #[test]
    fn basename_regex_parent_component() {
        let set = GlobSet::new([
            GlobBuilder::new("**/.*").literal_separator(true).build().unwrap(),
            Glob::new("**/[.][.]").unwrap(),
        ])
        .unwrap();
        for path in ["..", "foo/..", "foo/bar/.."] {
            assert!(set.is_match(path), "{path}");
            assert!(set.matches_all(path), "{path}");
            assert_eq!(set.matches(path), vec![0, 1], "{path}");
        }
        assert!(!set.matches_all("foo/."));
        assert!(!set.matches_all("foo/a.."));
    }

    #[test]
    fn default_set_is_empty_works() {
        let set: GlobSet = Default::default();
        assert!(!set.is_match(""));
        assert!(!set.is_match("a"));
    }

    #[test]
    fn escape() {
        use super::escape;
        assert_eq!("foo", escape("foo"));
        assert_eq!("foo[*]", escape("foo*"));
        assert_eq!("[[][]]", escape("[]"));
        assert_eq!("[*][?]", escape("*?"));
        assert_eq!("src/[*][*]/[*].rs", escape("src/**/*.rs"));
        assert_eq!("bar[[]ab[]]baz", escape("bar[ab]baz"));
        assert_eq!("bar[[]!![]]!baz", escape("bar[!!]!baz"));
    }

    // This tests that regex matching doesn't "remember" the results of
    // previous searches. That is, if any memory is reused from a previous
    // search, then it should be cleared first.
    #[test]
    fn set_does_not_remember() {
        let mut builder = GlobSetBuilder::new();
        builder.add(Glob::new("*foo*").unwrap());
        builder.add(Glob::new("*bar*").unwrap());
        builder.add(Glob::new("*quux*").unwrap());
        let set = builder.build().unwrap();

        let matches = set.matches("ZfooZquuxZ");
        assert_eq!(2, matches.len());
        assert_eq!(0, matches[0]);
        assert_eq!(2, matches[1]);

        let matches = set.matches("nada");
        assert_eq!(0, matches.len());
    }

    #[test]
    fn debug() {
        let mut builder = GlobSetBuilder::new();
        builder.add(Glob::new("*foo*").unwrap());
        builder.add(Glob::new("*bar*").unwrap());
        builder.add(Glob::new("*quux*").unwrap());
        assert_eq!(
            format!("{builder:?}"),
            "GlobSetBuilder { pats: [Glob(\"*foo*\"), Glob(\"*bar*\"), Glob(\"*quux*\")] }",
        );
    }
    #[test]
    fn literal_length_filter() {
        let lengths = [0, 1, 63, 64, 65, 127, 128, 129];
        let mut patterns: Vec<_> =
            lengths.iter().map(|&len| "a".repeat(len)).collect();
        patterns.extend(["é.py".to_owned(), r"foo\*bar".to_owned()]);
        let set = GlobSet::new(patterns.iter().map(|pattern| {
            GlobBuilder::new(pattern).backslash_escape(true).build().unwrap()
        }))
        .unwrap();
        for (i, &len) in lengths.iter().enumerate() {
            let path = "a".repeat(len);
            assert!(set.is_match(&path));
            assert_eq!(set.matches(&path), vec![i]);
        }
        assert_eq!(set.matches("é.py"), vec![8]);
        assert_eq!(set.matches("foo*bar"), vec![9]);
        for len in [2, 62, 66, 126, 130] {
            assert!(!set.is_match("a".repeat(len)));
        }
        let literal = "a".repeat(65);
        let duplicates = GlobSet::new([
            Glob::new(&literal).unwrap(),
            Glob::new(&literal).unwrap(),
        ])
        .unwrap();
        assert!(duplicates.matches_all(&literal));
        assert_eq!(duplicates.matches(&literal), vec![0, 1]);
        assert!(!duplicates.is_match("a"));
        assert!(!duplicates.matches_all("a"));
        assert!(!duplicates.is_match("b".repeat(65)));
    }

    #[test]
    fn basename_literal_length_filter() {
        let lengths = [1, 63, 64, 65, 127, 128, 129];
        let mut patterns: Vec<_> = lengths
            .iter()
            .map(|&len| format!("**/{}", "a".repeat(len)))
            .collect();
        patterns.extend(["**/é.py".to_owned(), r"**/foo\*bar".to_owned()]);
        let set = GlobSet::new(patterns.iter().map(|pattern| {
            GlobBuilder::new(pattern).backslash_escape(true).build().unwrap()
        }))
        .unwrap();
        for (i, &len) in lengths.iter().enumerate() {
            let path = format!("parent/{}", "a".repeat(len));
            assert!(set.is_match(&path));
            assert_eq!(set.matches(&path), vec![i]);
        }
        assert_eq!(set.matches("parent/é.py"), vec![7]);
        assert_eq!(set.matches("parent/foo*bar"), vec![8]);
        let literal = "a".repeat(65);
        let glob = Glob::new(&format!("**/{literal}")).unwrap();
        let duplicates = GlobSet::new([&glob, &glob]).unwrap();
        let path = format!("parent/{literal}");
        assert!(duplicates.matches_all(&path));
        assert_eq!(duplicates.matches(&path), vec![0, 1]);
        assert!(!duplicates.is_match("parent/a"));
        assert!(!duplicates.is_match(format!("parent/{}", "b".repeat(65))));
        let parent = GlobSet::new([Glob::new("**/..").unwrap()]).unwrap();
        assert!(!parent.is_match("parent/.."));
        assert!(!parent.matches_all("parent/.."));
    }
}
