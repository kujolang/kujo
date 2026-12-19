# Kujo-maintained globset patch

This directory contains the source of globset 0.4.22 from crates.io.
The extension-specific strategy selects candidate paths by extension
before applying a regular expression. Kujo disables eager dense DFA
construction for these individual expressions. The regular-expression
parser, lazy DFA, pattern ordering, and glob filtering retain their
existing implementations.

An extension-gated glob containing one ordinary star between literals
now uses byte prefix and suffix comparisons. A separator-sensitive star
checks the intervening bytes for a slash. The existing parser, extension
index and basename classifier determine where this is valid. Case-insensitive,
oversized and more complex patterns still use the regex compiler.

Glob parsing builds tokens immediately and generates regex text when a
matcher or diagnostic requests it. Escaping writes into the final buffer.
The one-shot builder transfers those patterns to the matcher.

Short case-sensitive byte patterns with multiple stars, recursive segments,
single-byte wildcards, or ASCII classes can use a 64-state automaton.
When the last token must consume one byte, its transition mask rejects
incompatible endings before scanning the path. Optional and recursive
endings still run the full automaton.
Small regex groups and the bounded extension strategy use the automaton
in addition to the one-star shortcut. The regex compiler handles larger
groups, alternation, and case folding under its existing size limits.

- Upstream release commit `669cb4c755db20b26c3af3d923c042ae224c7496`
- Upstream source [crates/globset](https://github.com/BurntSushi/ripgrep/tree/669cb4c755db20b26c3af3d923c042ae224c7496/crates/globset)
- Crates.io archive SHA-256 `71217a07f20b48b4938c14203b77b610f8a7fa6762c3f75394a10c5f31e5aee0`
- License and attribution in `COPYING`, `LICENSE-MIT`, and `UNLICENSE`

Compare repository traversal and ignore behavior with the pinned ripgrep
oracle before dropping or updating this patch.

Short ASCII globs with literals and isolated wildcards build their tokens
in a single pre-sized buffer. The token-parity test compares this path
with the general parser.

Up to four literal prefixes or suffixes of at most 128 bytes per group
use direct byte comparisons. Larger groups retain Aho-Corasick. The
affix test compares overlapping and duplicate globs with individually
compiled matchers on both sides of the cutoff.

The short wildcard strategy also accepts up to 16 middle tokens starting
with a positive ASCII class, followed by literals, additional such classes
and at most one star. A byte mask per fixed position checks the two sides
without backtracking. Singleton dots and underscores are permitted inside
classes. Other unsupported classes keep the regex path.

The Linux leaf constructor takes a relative candidate and its known
final component from the directory record. It preserves the existing
extension rules and avoids scanning for the last separator again.

Mixed short wildcard groups can index rule positions by the first byte
of the path and basename. Rules with unconstrained first bytes remain eligible on every
input. Bucket collisions receive the same full match check as all other
candidates. Component restriction rebuilds the index after removing rules.
Mandatory leading ASCII classes contribute every accepted byte to the
index. An initial star never constrains the candidate's first byte.
