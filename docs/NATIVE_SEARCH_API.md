# Native search API

Use `std.search` from a Kujo program to search text and bytes directly. The
module is embedded in the Kujo runtime and works without project setup. Its
matching, record scanning, context selection, and filesystem traversal share
the engine used by `kujo grep`.

```kujo
from std.search import compile, visit

let todo := compile("TODO|FIXME", {})
func show_match(event) {
    print(event["line"])
    print(event["submatches"])
    return true
}
let stats := visit("notes\nTODO patch the tests\n", todo, {}, show_match)
print(stats["matched_lines"])
```

## Functions

| Function | Behavior |
| --- | --- |
| `compile(patterns, options)` | Validate a string or array of strings and return a reusable pattern descriptor. Recently used matchers have a bounded cache. |
| `visit(input, pattern, options, visitor)` | Scan a string or byte buffer. |
| `visit_file(path, pattern, options, visitor)` | Open and scan a regular file. |
| `start_file(path, pattern, options, visitor)` | Start an independent file scan through the bounded Kujo task runtime and return its task handle. |
| `visit_stdin(pattern, options, visitor)` | Scan standard input. |
| `visit_paths(roots, options, visitor)` | Stream file paths and diagnostics from an ignore-aware walk. |
| `visit_files(roots, pattern, walk_options, scan_options, visitor)` | Scan selected files, forward traversal diagnostics, and aggregate statistics. |
| `collect_matches(input, pattern, options, max_records)` | Collect records from memory with an explicit record ceiling and an 8 MiB accounting budget for retained bytes and metadata. |

`visit_file`, `start_file`, `visit_paths`, and `visit_files` require filesystem-read access in
restricted execution. The same policy applies inside the visitor. Visitors are
synchronous. Return `true` or `null` to continue, or `false` to stop. Visitor
errors propagate to the caller. A stopped visitor can retain previously
delivered records. Kujo task cancellation and scan deadlines take effect at
cooperative boundaries after the current operating-system read returns.

`visit_files` visits files sequentially in traversal order. A visitor stop
ends both the active scan and traversal. Walk limits apply to the traversal,
while scan limits and scan deadlines apply separately to each input file.
A file-open or scan error terminates `visit_files`. The visitor receives
traversal diagnostics as events. For parallel scans, call `start_file` on independent
paths and use `await_task` or `cancel_task` with the returned handles. Each
task inherits the caller's capabilities and the existing runtime task cap.

## Pattern and scan options

Pass `{}` for defaults. Pattern options are `fixed`, `case` (`"sensitive"`,
`"insensitive"`, or `"smart"`), `word`, `whole_line`, `multiline`, `dotall`,
`unicode`, `crlf`, `null_data`, and `engine` (`"default"`, `"auto"` or
`"pcre2"`). Unicode is enabled by default and other booleans default to false.
Advanced PCRE2 matching requires a Kujo build with the `search-pcre2` feature.
Pattern source is limited to 1 MiB and 1,024 expressions.

Scan options are `invert`, `null_data`, `skip_binary`, `max_matches`, `max_bytes`,
`timeout_ms`, `before`, `after`, `encoding`, and `captures`. The scan option `null_data`
overrides the compiled pattern's record separator. Text and byte buffers are
searched raw by default. File and stdin searches detect byte-order marks by
default. Choose `"none"` to preserve input bytes, `"auto"` for BOM detection, or
an explicit encoding label such as `"utf-16le"`. The byte budget defaults to
64 MiB per input and applies to decoded bytes when transcoding. A byte-limit error can follow earlier complete records. A partial
record at the limit never becomes a match. Context sizes are measured in
records and capped at 10,000 on each side. Native before-context storage
charges buffered record bytes, per-copy overhead, and queue capacity to an
8 MiB budget. A scan
returns an error if buffering the requested before-context window would
exceed that budget. Context events expose empty submatch arrays. Context-mode match limits count
match records, which may span multiple lines in multiline mode. Multiline
matching buffers the bounded input before emitting records. The scanner
allows up to 100,000 submatches per record in line mode or per input in
multiline mode.

## Traversal options

Pass a nonempty array of roots. Options include `hidden`, `follow`, `ignore`,
`require_git`, `one_file_system`, `max_depth`, `max_filesize`, `max_files`,
`timeout_ms`, `globs`, `iglob`, `types`, and `types_not`. Include and exclude
globs are supported. `globs` are applied before case-insensitive `iglob`
overrides. The default file limit is 100,000. Hidden paths and symlink
following are off by default. Normal ignore processing is enabled, with Git
ignore rules applying within a Git repository by default.

Traversal sends a `file` event with `path` and `explicit`, or a `diagnostic`
event with `message` and `ignore_rule`. Paths are strings when representable
as UTF-8. On Unix, non-UTF-8 paths are byte values and can be passed directly
to a subsequent search call.

## Record format and statistics

Match and context events contain `kind`, `path`, `line`, `column`, `offset`,
`bytes`, `encoding` and `submatches`. The encoding field records the selected
encoding mode. Offsets index the decoded byte stream after transcoding. In-memory and stdin events have a null path. Lines
and columns are one-based. Absolute offsets and submatch starts and ends
are zero-based byte positions, and submatch ends are exclusive. A submatch's
range indexes the event's `bytes`, which includes the record terminator when
present. A context or inverted match without a submatch has a null column.
Events own their byte data and remain valid after the visitor returns.

A scan returns `bytes_scanned`, `matched_lines`, `matches`, `binary_offset`,
and `stopped`. A match is counted when it reaches the visitor, even if the
visitor stops without retaining it. In binary-skip mode `binary_offset` identifies a detected zero
byte. `stopped` reports an explicit stop by the visitor. Traversal reports
`files`, `diagnostics`, and `stopped`, including termination at its file
limit.

Set `captures` to true to add numbered and named capture groups to submatches
in line-oriented scans. Each group's dictionary contains `index`, `name`,
`start` and `end`. Group zero covers the complete match. Unnamed groups have
a null name. Unmatched groups have null offsets. The combined capture group
limit is 100,000 entries per record.

`collect_matches` charges each retained record's byte payload, 4 KiB of
record metadata, 2 KiB per submatch or capture group, and up to four bytes
per character in capture names. It sets `truncated` when the next record
would exceed this budget or the requested record limit. Visitors can
process larger result sets one record at a time.
