# Native search architecture and reliability review

## Scope and evidence

Reviewed the candidate relative to Kujo base
`90ff01d7b8a3d992513dbec71b937b1f5cc0863f`. Reviewed the CLI route, parser,
matching, decoding, selection, context, printer, and task dispatch. The reviewer
worked on the native binding and Kujo module. The CLI, matcher, and traversal
review findings are independent of their implementation.

| Surface | Reviewed source |
| --- | --- |
| Runtime routing | `src/main.rs`, `src/bin/rg.rs`, `src/lib.rs`, `Cargo.toml` |
| Shared search and output | `src/search/args.rs`, `command.rs`, `scan.rs`, `context.rs`, `input.rs`, `walk.rs` |
| File access and cancellation | `src/path_security.rs`, `src/interpreter/capabilities.rs`, `src/interpreter/tasks.rs` |
| Standard library | `modules/search.kujo`, `src/module.rs`, `src/type_checker.rs`, `src/interpreter/native_functions/search.rs` |

The CLI and the standalone entrypoint use the same engine as `std.search`.
The Kujo module owns record collection and the language task adapter.
Rust owns the current CLI orchestration, caller-scoped multi-file visitation,
and search hot paths. The visitor entrypoints are native aliases so callbacks
run in the language caller's scope. Multi-file visitation needs that same
boundary for interpreter callbacks that reference the caller's globals. The matcher, decoder, and walker use component libraries and
operate on local input. The reviewed default search path performs no
subprocess or network calls in source. Runtime tracing of those absence
claims remains outstanding.

## Review findings

| Area | Observation | Release implication |
| --- | --- | --- |
| File access | The shared opener requests nonblocking access and validates the opened file handle. Native calls for opening or enumerating paths pass the existing filesystem-read capability check before dispatch. | Filesystem-read is ambient authority. A walker entry's path can change before it is opened. Kujo's existing Workcell containment and OS permissions remain the isolation boundary. |
| Traversal | The walker delegates directory identity, ignore handling, depth, and symlink loops to the `ignore` library and preserves raw paths on Unix. | Parent Git configuration, symlink races, mount boundaries, and platform-specific behavior require fixtures on the target platforms. |
| Matcher | The default automata engine bounds regex compilation and uses the engine's bounded matching strategies. PCRE2 is explicit or selected by the optional auto engine and has per-match ceilings in the compiled expression. | Long or dense input still drives total work. Deadlines take effect at cooperative boundaries after an in-progress PCRE2 match or a blocking OS read returns. |
| Memory and I/O | The line scanner reuses storage through borrowed input chunks. Before-context retains prior records, multiline materializes its input and spans, path sorting collects entries, and parallel CLI output may spool to disk. | Large lines, dense matches, large context, and large traversals need explicit throughput, memory, and disk-pressure evidence. The native API defaults bound input bytes, submatch counts, and walked files. The CLI's application defaults are separate. |
| Task lifetime | Native visitors can stop scans and traversal. Native file tasks use the existing bounded task lane, which exposes cancellation to the reader and visitor boundaries. | A single walker iterator step can traverse ignored subtrees before yielding. A visitor can itself block. End-to-end prompt cancellation in all environments remains unverified. |
| Output | JSON and text formatters receive structured records with original or decoded bytes. Binary and non-UTF-8 JSON representations are handled without requiring the native API to parse rendered output. | Terminal behavior, broken pipes, error streams, and platform-specific data handling require direct consumer tests. |
| CLI scope | Search-specific argument parsing bypasses the general runtime startup path. The optional standalone name is gated at build time. | Coverage of supported options and install behavior must be established against the compatibility inventory and real downstream consumers. |

## Reproduced checks

- The pre-change Kujo executable accepted the syntax of
  `modules/search.kujo` with `kujo check modules/search.kujo`. This establishes
  language syntax only. The rebuilt integrated executable then passed all
  four `tests/search_native_contracts.rs` contracts in both VM and interpreter
  modes, including caller-scoped callbacks, native captures, two independent
  file tasks, stdin and filesystem-read enforcement. The test harness was
  compiled directly with rustc against the existing test dependency cache.
- With upstream ripgrep 16.0.0 (`669cb4c755`) on macOS x86-64 and the isolated
  pre-integration candidate, closing the stdout reader in `--line-buffered`
  yielded upstream exit 1 and candidate exit 0, both with empty stderr.
  This held when the consumer read zero or one line first. The observation
  is tied to the pre-integration executable. After the broken-pipe fix,
  upstream, `kujo grep`, and the relinked standalone candidate all returned 1
  with empty stderr when the consumer read zero or one line.
- The first integrated standalone candidate panicked when the match span
  included a line terminator and replacement sliced the terminator-stripped
  record. The fixture `foo\nbar\n`, with arguments
  `-Ur x 'foo\n' file` and `-U --vimgrep -r x 'foo\n' file`, yielded
  exit 101 from Kujo and exit 0 from upstream. With
  `-Uo 'foo\n' file`, Kujo emitted a second LF. With
  `-Uor x 'foo\n' file`, Kujo emitted LF where upstream emitted `x\n`.
  After the printer fix, all four cases matched upstream stdout, stderr, and
  exit status through both repository CLI binaries.

To exercise the closed-pipe case, pass the upstream and Kujo candidate paths
as script arguments. A full native CLI path can be tested by replacing the
second command array with the Kujo binary and its `grep` subcommand.

```python
import pathlib
import subprocess
import sys
import tempfile

with tempfile.TemporaryDirectory() as directory:
    text = pathlib.Path(directory) / "record"
    text.write_bytes(b"match\n" * 10_000)
    for command in [[sys.argv[1]], [sys.argv[2]]]:
        with subprocess.Popen(
            [*command, "--line-buffered", "match", str(text)],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        ) as process:
            process.stdout.readline()
            process.stdout.close()
            print(command, process.wait(timeout=10), process.stderr.read())
```

## Gate assessment

Source inspection supports the shared-engine boundary and existing
filesystem authority model. Release qualification still requires executable
evidence for regex, ignore and output parity, cancellation, performance,
and cross-platform behavior.

## Continuation review of external input

The normal search path still opens local data directly. The optional `-z`
and `--pre` input paths launch a decoder or preprocessor and stream its
stdout. The preprocessor receives the filename as one argument. Compressed
input uses the already-open regular file.

The continuation reviewer reproduced an early-close status mismatch on
macOS with both Kujo entry points and the pinned ripgrep oracle. A helper
printed one matching line, wrote a diagnostic to stderr, and exited 7.
Full scans returned 2 everywhere. With `-m1` or `-l`, the oracle returned 2
and surfaced the diagnostic, while both Kujo commands returned 0 with
empty stderr. Kujo's search currently leaves this exit to the input
reader's destructor, which reaps or kills the direct child without
reporting its result.

Source review also found that the helper's stderr can fill the temporary
volume. The 16 KiB diagnostic limit applies after exit. A descendant can
survive cancellation or hold a pipe open because the destructor owns only
the direct child. A decoded multiline stream can grow beyond the
original file-size limit. An explicit `--max-bytes` now bounds the
searched helper output. These concerns apply to the explicitly selected
transform path. Release qualification requires bounded diagnostic retention,
process-tree cleanup, and executable early-close tests that preserve
diagnostic-bearing helper failures.


## Follow-up helper review

The subsequent implementation preserves matching output on a diagnostic-bearing
early helper exit, retains at most 16 KiB of stderr, and uses an owned Unix
process group or Windows Job Object. The Unix implementation snapshots
queued pipe bytes once the leader is reaped. Four independent macOS checks
with attached or detached children holding one or both pipes completed in
roughly 0.1 seconds, while the children were set to sleep for 1.7 seconds.
Unix signal contracts verified SIGINT and SIGTERM cleanup.

A trusted helper can deliberately create a separate Unix session. Those
descendants remain beyond process-group cleanup. A long-running helper can
also delay broken-pipe detection until its parallel output batch completes.
