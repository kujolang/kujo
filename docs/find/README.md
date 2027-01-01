# Native Find

`kujo find` discovers filesystem entries in-process. Native Rust consumers can
use `kujo::find::Discovery`, and Kujo programs can use the embedded `std.find`
module. All three interfaces, including the optional `fd` executable, use the
same discovery engine and grep's ignore-aware traversal.

```sh
kujo find --extension kujo --type file
kujo find -g '*.rs' src tests
kujo find --json --metadata --confined-to "$PWD" -E target -E .git -e kujo
kujo find --allow-process-exec -e kujo -x printf '%s\n' '{}'
cargo build --locked --release --no-default-features --features find-fd --bin fd
./target/release/fd -0 -t f -e kujo
```

Use `-0` when forwarding arbitrary names to another process. The CLI writes
native Unix filename bytes. Windows text output uses Rust's encoded native
string representation. JSON paths are strings when Unicode and otherwise
objects with `encoding` and `units`. The encodings are `unix-bytes` and
`windows-utf16`.

## Compatibility with fd 10.5.2

| Feature | Status | Behavior |
| --- | --- | --- |
| Regex, glob, fixed strings, smart/sensitive/insensitive case | Supported | Regex examines native encoded bytes and can match newlines. Globs respect component separators. `--and` intersects expressions. |
| Hidden entries and ignore rules | Supported | `-H`, `-I`, `-u`, `--no-ignore-vcs`, and `--no-require-git`. Uses `.gitignore`, `.ignore`, and `.fdignore` with grep's shared ignore engine. Ignore files have an 8 MiB and 65,536-line input limit. |
| File types, extensions, depth, size, and time | Supported | Repeatable types and extensions, executable or empty, min/max/exact depth, inclusive sizes with units, and strict modification-time tests. An extension suffix requires a valid Unicode character other than a newline immediately before its dot. Time accepts RFC 3339, local date/time, `@seconds`, or Jiff duration forms such as `1d`. |
| Multiple roots, absolute and relative paths, exclusions | Supported | Root order affects overlapping results. `--full-path` matches the absolute path. Excludes use the first root as their glob base. |
| Symlinks, cycles, one filesystem | Supported on tested filesystem | `-L` follows symlinks and walks report cycles. Mount detection uses the platform support in the shared walker. |
| Max results, quiet, raw and newline output | Supported | `--max-results`, `-1`, `-q`, `-0`, and `--strip-cwd-prefix`. Parallel limits return the first available matches. |
| Parallelism and ordering | Partial | `-j 1..32` selects worker count. Parallel traversal has a maximum depth of 256. `--sort` gives native path ordering across roots and uses serial traversal with a 64 MiB default sort budget. `--max-sort-bytes` changes the budget. Exhaustion returns a diagnostic before emitting sorted entries. fd's small-result ordering heuristic is outside the contract. |
| Color | Partial | Basic directory and symlink ANSI styles. Honors `NO_COLOR` for automatic mode and always emits raw NUL records. fd's `LS_COLORS` styling and hyperlinks are unsupported. |
| Command execution | Partial | `-x` and `-X` require `--allow-process-exec`. Place the command after the search arguments. Supports whole-argument `{}`, `{.}`, `{/}`, `{//}`, and `{/.}` replacements. Batch mode may launch multiple bounded argv batches. Child output is inherited. Windows accepts native executables and rejects batch files. Embedded replacements and multiple command clauses are unsupported. |
| Other fd options | Unsupported | Ownership, tracked-only discovery, prune-on-match, `--list-details`, custom ignore-file paths, path-separator substitution, and shell completion generation. |

`--json` emits one entry per line on stdout. Each entry has `kind`, `path`,
`depth`, `file_type`, `symlink`, and `metadata`. Metadata is null unless
`--metadata` is set. Diagnostics are JSON Lines on stderr with `kind`,
`code`, `message`, and `path`. Plain mode prints recoverable traversal
diagnostics with `--show-errors`. Exit 0 indicates success, or a match in
quiet mode. Exit 1 indicates a root, process, or resource failure, or no
quiet match. Exit 2 indicates usage or configuration failure. Exit 5 indicates
output I/O failure. A downstream pipe closing ends the search.

## Standard library

```kujo
from std.find import open, next, close, collect, visit

let cursor := open(["src"], {"extensions": ["rs"], "max_results": 10})
let first := next(cursor)
close(cursor)
```

Open returns a cursor or a diagnostic dictionary. `next` returns one entry
or diagnostic at a time and returns null on exhaustion. Cursor aliases share
one position. Task cancellation is bound to the opening task. `close` releases the walker and any workers. `visit` invokes a
synchronous callback for each event and returns entry and diagnostic counts.
Return false to stop. `collect` adds an explicit event count limit of 1–10,000
and an 8 MiB retained-payload budget, and returns `events` and `truncated`.

| Options | Shape |
| --- | --- |
| `patterns`, `extensions`, `exclusions`, `types`, `sizes` | Arrays of strings. Use the corresponding CLI flag values. |
| `mode`, `case` | `regex`, `glob`, or `fixed`. Case is `smart`, `sensitive`, or `insensitive`. |
| `full_path`, `hidden`, `follow`, `one_file_system`, `metadata`, `sorted` | Booleans, default false. |
| `ignore`, `vcs_ignore`, `require_git` | Booleans, default true. |
| `min_depth`, `max_depth`, `threads` | Integers. The default minimum depth and thread count are 1. |
| `max_results`, `max_visits`, `timeout_ms` | Nonnegative integers. The default language walk budget is 1,000,000 walker steps. Walk steps include ignored entries and may differ from result counts or between serial and parallel traversal. |
| `max_sort_bytes` | Retained sort budget in bytes when `sorted` is true. Defaults to 64 MiB. |
| `modified_after_ms`, `modified_before_ms` | Signed milliseconds from the Unix epoch. |
| `confined_to` | Directory authority for confined traversal. Use explicit `exclusions` for the confined search's ignore policy. |

Filesystem discovery requires the runtime `filesystem-read` capability.
Native callbacks keep their normal capability checks. Task cancellation,
deadline and walk-budget exhaustion emit a final diagnostic. Pass explicit
budgets for long-lived integration work. Limits are cooperative between
filesystem calls. On Unix, valid paths are Kujo strings and invalid UTF-8
paths are bytes. Windows preserves non-Unicode paths as a dictionary with
`encoding: "windows-utf16"` and a `units` array.

Confined discovery opens the caller-selected directory once and uses that
descriptor as its authority. Supply roots relative to the anchor or absolute
paths spelled beneath it. Every explicit root component and descendant
directory is opened relative to a held directory with link following
disabled. Metadata and emptiness checks also use held directories. A junction
or symbolic link can be reported as a link. Traversal skips its target.

Confined discovery runs serially and limits depth to 256. It uses explicit
exclusions and skips implicit ignore-file reads, including inherited and
global sources. On Unix, the executable filter uses the captured permission
bits. The CLI rejects command execution in confined mode.

The anchor is a trusted caller choice. If a directory is renamed after its
descriptor has been acquired, the held descriptor still refers to the same
directory. Output paths are discovery labels and can become stale across
renames. Use a descriptor-relative operation to open content later. The Rust
`Entry.metadata` field uses capability-compatible metadata. CLI and Kujo
metadata dictionaries keep their existing field shapes.

For Scout, Workcell, Dispatch, and Factory consumers, copy the bounded
discovery pattern from the [workspace example](../../examples/native_find_workspace.kujo).
The example requires only the Kujo runtime. No ecosystem package dependency
is needed.

### Tiny Builds spelling

Use `kujo find --tiny src -type f -name '*.rs' -print0` for an explicit
subset of the benchmark syntax. This maps roots, -name or -iname, -type,
-mindepth, -maxdepth, -L, -xdev, -empty, -executable, -print and -print0
onto the same discovery engine, with hidden entries included and ignore
files disabled. Use --allow-process-exec before a final -exec command
terminated with a quoted semicolon or plus. The native engine's type filters
and root handling apply. Grouped expressions, printf and arbitrary predicates
are unsupported. Ordinary find invocations retain their existing syntax.
