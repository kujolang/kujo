# Search from the command line

A standard Kujo build includes `kujo grep`. Run it from any directory.

```sh
kujo grep "TODO" .
kujo grep --json "function" ./src
kujo grep --files
kujo grep -n -C 3 "error"
kujo grep -F -g '*.kujo' 'import ' .
```

Use `-t` to select registered file types, `--type-list` to enumerate them,
and `-g` to apply a glob override. Directory searches respect ignore files
and skip hidden files by default. Explicit files bypass traversal filters.
Use `-u`, `-uu`, and `-uuu` for progressively less restrictive selection.
Set `RIPGREP_CONFIG_PATH` to a file with one option or argument per line.
`--no-config` disables this configuration lookup.

The default regex engine supports Unicode and avoids backtracking.
`--fixed-strings` enables literal search. Use `-U` for multiline expressions.
Line mode streams input, while multiline can buffer the entire input and
its match spans. Web encoding labels are accepted with `--encoding`. The
automatic mode recognizes UTF-8 and UTF-16 signatures. A byte-order mark
takes precedence over a named encoding. `--encoding none` searches raw bytes. Default binary detection uses NUL bytes. Use
`--max-bytes` to limit the bytes read per input before text decoding. On
compressed or preprocessed input, the limit applies to the helper's
output. `--regex-size-limit` controls default-engine compilation and
`--dfa-size-limit` sets its lazy DFA cache capacity. `--passthru` prints
unmatched lines alongside matches. `--trim` removes leading ASCII whitespace
from printed matches and context without changing their source offsets.
`--stop-on-nonmatch` stops after the first nonmatching line after a match.

Use `-z` to stream decompressed files through codecs found on `PATH`. Kujo
recognizes gzip, bzip2, xz, LZ4, LZMA, Brotli, Zstandard and Unix compress
suffixes and checks supported file signatures when the name does not identify
an available decoder. A missing decoder leaves that input eligible for raw
search. Compressed archive contents are searched as one byte stream.

Use `--pre PROGRAM` to search a trusted program's stdout and `--pre-glob GLOB`
to restrict the inputs it receives. Kujo passes the path as one argument and
the open input file on stdin. The most recent positive `-z` or `--pre` takes
precedence. Kujo invokes the program directly and Windows expects an executable
with an `.exe` extension. Standard input and ordinary search skip these
transforms. Diagnostics from helper stderr retain up to 16 KiB. A failure
reported by a helper during early close can yield exit status 2 after
matching output has already been printed. Kujo gives a helper a short grace
period to exit after EOF or early close and then reaps it.

`--json` emits search events as JSON Lines. Match spans and offsets use
bytes in the searched input, after decoding when applicable. JSON also
represents strings that contain invalid UTF-8 as base64 bytes. Use the
[standard library](../NATIVE_SEARCH_API.md) for programmatic search inside
Kujo without launching a process.

Use `--colors match:fg:cyan` to configure ANSI colors. Multiple settings
apply in argument order. `--hyperlink-format vscode` emits OSC 8 links
when the pathname is displayed and ANSI output is enabled. For example,
`kujo grep -Hn --color=always --hyperlink-format vscode TODO src/main.kujo`
forces linked paths when stdout is redirected. `--hostname-bin` overrides
the host used by link formats with `{host}`. Use `--debug` or `--trace` to
see search diagnostics on stderr.

Generate a Kujo man page or shell completions with `--generate man`,
`--generate complete-bash`, `--generate complete-zsh`,
`--generate complete-fish`, `--generate complete-powershell`, or
`--generate complete-nushell`. Generated option completions are scoped
to the entry point that emits them.

Exit status 0 indicates a match or a successful informational command,
1 means no result, and 2 signals an error. Quiet mode can return 0 after a
match even when another input was inaccessible.

## Optional standalone executable

Build explicitly from a checkout. Enable `search-pcre2` as well if the
consumer requires lookaround or backreferences.

```sh
cargo build --locked --release --no-default-features --features search-rg,search-pcre2 --bin rg
./target/release/rg --version
./target/release/rg --files
```

Use `target\release\rg.exe` on Windows. Invoke the binary by absolute path
or configure the application to point to it in a dedicated user-owned
directory. For a PATH-based trial on Unix, use
`PATH="$PWD/target/release:$PATH" rg --version` for one invocation.
Remove the configured path to return to the system ripgrep. The standard
installer and normal release archives do not install or replace `rg`.

The standalone executable identifies itself as Kujo native search. This is
an experimental compatibility profile. Keep upstream ripgrep available for
consumers requiring particular flags, version formats, terminal behavior or
error text. See the [16.0.0 flag inventory](compatibility.json) and
[verification report](verification.md).

## Repeating a search on Linux

For repeated queries on a trusted local source tree, set `KUJO_GREP_CACHE`
to a dedicated, private directory outside the tree. For example, from a
checkout with a separate temporary directory, run the following commands.

```sh
cache=$(mktemp -d)
KUJO_GREP_CACHE="$cache" kujo grep -n TODO src
KUJO_GREP_CACHE="$cache" kujo grep -n TODO src
```

The first search records files without matches. Repeating the query still
walks the tree, checks ignore rules and reads matching files. A changed file
identity, size, modification time or change time forces a new scan. Files
owned by other users, hard links, empty files and files changed in the
current second always get scanned. An unavailable or damaged cache falls
back to scanning. Leave the variable unset to disable reuse.

Use this option only where metadata reliably tracks writes and access
remains stable. Avoid it on network or virtual filesystems, with concurrent
memory-mapped writers, or when checking for read errors on every file.
Use a trusted location with mode 0700 owned by the caller. Kujo reserves
the `kujo-grep-*` cache names there. It stores file metadata and a digest
of the query and settings, which can reveal information about a search.
No matching lines or source contents are stored. Eight slots hold up to
32,768 file stamps each. Remove the dedicated directory to clear the cache.

Reuse applies to ordinary parallel single-root directory searches with
one default-engine pattern. Explicit files, standard input, JSON, counts,
context, transformations, restricted byte ranges and multiline searches
retain the normal scan. The embedded `std.search` API does not use this cache.

### Watching one query on a stable Linux tree

For a self-contained source distribution, a foreground watcher can keep
the matching path list in memory. Use a dedicated cache directory as above.
For example, in one terminal with an unpacked Linux source tree, run

```sh
export KUJO_GREP_CACHE=$(mktemp -d)
KUJO_GREP_WATCH=serve kujo grep -n TODO linux/drivers/net >/dev/null &
watcher=$!
```

Wait for the readiness message on stderr, then run the same query from
the same working directory. Pipe the result when using a terminal.

```sh
KUJO_GREP_WATCH=use kujo grep -n TODO linux/drivers/net | cat
```

The server scans once and sends matching paths through a local Unix socket.
Each client reopens the files and searches them again. It never replays
saved lines. The first observed change, a lost watch, queue overflow or
120 seconds without a client ends the session. Restart to warm it again.
To stop early, run `kill "$watcher"` while the process is running. If
interrupted, use a fresh cache directory for the next session because the
socket file can remain. A client without a matching session falls back to
the regular directory search with the metadata cache.

Use a trusted, stable local filesystem with Linux inotify and /proc.
Avoid mount changes, memory-mapped writers and external changes that
inotify cannot observe. This mode is for one explicit directory with no
links, special files, nested repositories or external ignore rules.
It excludes Git worktrees, globs, types, extra ignore files and size
filters. The tree is limited to 32,768 entries and the matching paths
to 1 MiB. It requires parallel, ungrouped output to a pipe or device.
Redirecting to a regular file keeps normal output-file exclusion.
Ineligible commands can run as ordinary searches. An unsupported tree can
return a diagnostic during setup. Only a readiness message confirms the
server started. See the [Linux comparison](rawgrep-comparison.md) for
how to measure preparation and repeated queries separately.
