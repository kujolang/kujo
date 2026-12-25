# Phase C verification

[Checklist](../SERIOUS_SCRIPTING_ROADMAP.md#phase-c) · 2026-12-25

## Audit before implementation

Checked db7369d0 against origin/main 3abd1362. Existing process and web data
handlers agree across those revisions. Keep the Phase B fixtures independent.

* 05. [system.rs](../../src/interpreter/native_functions/system.rs) buffers each
  pipe_commands stage and decodes final UTF-8. Reuse its command settings,
  spool, redaction, group termination and Windows jobs. Use OS pipes for the
  missing concurrent path. Dispatch a397e6d and Workcell bc3f47a use process
  execution for orchestration and evidence. Keep job policy in Kujo.
* 06. parse_csv_rows checks quotes and widths but needs a complete bounded
  string. jsonl_read_chunk and jsonl_sort cap the file at 512 MiB. Reuse
  regular file checks, CSV conversion, JSON nesting checks and atomic
  json_file_write. The awk and jq modules have separate visitor contracts.
  Add one byte cursor for stable regular files, including larger files.
* 08. [Validator](../STANDARD_LIBRARY.md) already supports properties, required,
  array items, bounds, patterns and local schemas. Ability 1310603 uses
  json_schema_validate in its pack contracts. Spec cd548f6 owns spec tooling.
  Neither provides a typed order constructor. Keep conversion and field
  policy in Kujo and share the validator across input representations.

## Budgets declared before trials

For each platform run the same pipeline at 4 MiB and 40 MiB with 4096
bytes captured per stream. Limit parent peak RSS growth to 32 MiB and
absolute peak to 256 MiB. Exclude compiler and child memory. Require exact
byte counts, bounded completion and the downstream handshake independently.
The data trial caps records per batch, bytes and distinct currencies
separately. Generate data locally and exclude generators from timing.

## Pipeline contract

`pipe_bytes(commands, options?)` runs 1–32 argv arrays under process-exec.
There is no shell expansion. The first input defaults to EOF or accepts
the existing process stdin text/bytes spool. Each OS pipe carries raw bytes
directly, including NUL. Child stderr streams and final stdout drain separately.
Use spawn_process options for cwd, environment and redaction (up to 128
nonempty strings and 64 KiB total). Redaction applies only at parent drains.
Captures use max_output_bytes per stream (1 MiB default, 64 MiB aggregate
limit). Overflow discards excess capture while continuing to drain.
stream_stdout_path requires filesystem-write and receives the complete redacted
stream through a same-directory temporary file published only on success,
without replacing an existing path. Budget disk separately. Other stream
sinks are rejected.

Check success, timed_out, cancelled, stdout (bytes), stdout_truncated and
stages in input order. Each stage has success, exitcode (-1 without an exit
code), stderr (bytes) and stderr_truncated. All stages must succeed. An early
consumer closes its pipe and the producer decides how to handle broken pipe.
One timeout_ms (default 30000) covers spooling, startup and draining, checked
between blocking OS calls. cancel_file requires filesystem-read. Unix also
observes SIGTERM/SIGINT. On interruption terminate Unix process groups or
Windows jobs and reap children. Escaped Unix descendants are outside the group.
Startup interruption and spawn errors raise a runtime error with zero-based
stage after cleanup. Drain and publication errors also raise runtime errors.

## Record processing

Call `read_records(path, format, offset, max_rows, max_bytes)` at offset 0,
then use the returned offset until eof, or stop between calls. Offsets count
source bytes including terminators. Each call opens the stable regular file
again. Use only cursors from the same unmodified input. No snapshot is held.
The reader looks ahead at most one byte past its budget. Records must fit
within the budget, including a leading UTF-8 signature and CRLF. Empty lines
can yield a batch with no rows and a larger offset. Never infer EOF from
row count. CSV retains strings and embedded newlines. Quoting and common
width are checked per batch. Check expected width on every row across calls.
JSONL returns decoded values, skips whitespace lines and keeps the final
value of repeated object keys. Errors identify the batch or record start
in bytes and, when available, the local parse position.

[Streaming orders](../../examples/stream_orders.kujo) uses a fixed three-column
header and accepts only three-letter uppercase currencies, unsigned minor
amounts up to 18 digits and lowercase true/false in CSV. JSONL requires
exactly those three fields with string, int and bool types. Reject bad rows
even when unpaid. Repeated paid currencies add with checked signed 64-bit
totals. Reject a new paid key beyond the configured limit (maximum 4096).
JSON keys sort lexically. Use the batch API to constrain input allocations
and the key limit to constrain retained state. No sort spill is needed.
The only temporary output is json_file_write's no-replace staging file.

For a database producer, fetch a bounded page in stable primary-key order
within a consistent snapshot and carry the last key. A spreadsheet adapter
can project a bounded range with explicit cell types and sheet row numbers.
A columnar reader can project a row group into bounded slices with explicit
null masks. Each should provide rows, a continuation and eof to the same
consumer. No second workload currently justifies a new package owner.

## Typed boundary

[validation.kujo](../../modules/validation.kujo) takes explicit JSON Schema
descriptors. Map int, numeric, bool and string fields to integer, number,
boolean and string. Use object properties, required names and array items
recursively. Omit optional names from required. Only type null accepts
explicit null. Set additionalProperties to false to close the shape,
otherwise extras are allowed. The order descriptor is closed. References,
defaults, combinators, non-identifier field names and descriptors deeper
than 16 are unsupported. The existing validator enforces resource limits
before a second pass rejects integral floats at int fields.

validate_fields returns ok, errors and truncated for ordinary validation
results. Errors carry a trusted schema path, row (pass null if unavailable),
expected type and actual kind. Unknown names become /*. Request 1–64 errors.
Invalid descriptors and exhausted validation budgets return a problem.
validated_order converts only CSV strings and constructs Order after success.
[Publish fixture](../../tests/fixtures/phase_c/publish.kujo) checks ok before
writing. The streaming example specializes the same checks in its hot loop
to avoid building a schema and struct per row.

## 05a–e process evidence

The `pipeline_jobs` helper validates its arguments before returning even
for empty work. Supply an array of at most 256 jobs, integer width 1–8,
a nonempty stop path and a positive integer timeout in milliseconds.

[Runtime 3fa0ae9c](https://github.com/kujolang/kujo/commit/3fa0ae9c)
and [five-target fixture 14ea5696](https://github.com/kujolang/kujo/actions/runs/51745308901)
use `cargo build --locked --all-features --bin kujo` with dev debug info
disabled and `node scripts/phase-c/pipeline.cjs`. The producer waits for
the slow reader's first-block acknowledgement. Both fill stderr. The
harness compares every output byte, including NUL and invalid UTF-8, and
checks per-stage capture size, exit codes, cleanup, broken pipe, startup
failure, timeout, cancellation, redaction and permission denial.
The weekly Linux job also runs `--large` with 256 MiB.

| Parent peak RSS in bytes | 4 MiB | 40 MiB |
|---|---:|---:|
| [Linux x64](https://github.com/kujolang/kujo/actions/runs/51745308901/job/159965475782) | 49,537,024 | 49,356,800 |
| [Linux arm64](https://github.com/kujolang/kujo/actions/runs/51745308901/job/159965475919) | 35,348,480 | 35,426,304 |
| [macOS arm64](https://github.com/kujolang/kujo/actions/runs/51745308901/job/159965475585) | 22,888,448 | 22,888,448 |
| macOS 26.6.2 x64 local | 11,440,128 | 11,403,264 |
| [Windows x64](https://github.com/kujolang/kujo/actions/runs/51745308901/job/159965475741) | 13,729,792 | 12,984,320 |

Unix uses process_usage from inside Kujo. Windows samples PeakWorkingSet64
from a retained process handle. These single-run checks qualify the stated
memory budget only.

[Job waves cde4d7c8](https://github.com/kujolang/kujo/commit/cde4d7c8)
accept at most 256 pipelines in waves of 1–8. Use a fresh stop path for
each group. An external marker stops active pipelines and prevents the next
wave. Each async worker has its own pipeline deadline and 1024-byte stream
captures. The [overlap test](../../tests/fixtures/phase_c/cancel.kujo)
requires two child processes to rendezvous before requesting cancellation.
The initial synchronous mapper ran serially on the interpreted callback
path. Async callbacks allow both jobs to start before the join.

## 08a–d validation evidence

[Adapter and fixtures f4bf83ff](https://github.com/kujolang/kujo/commit/f4bf83ff)
and [contract tests 24c3e081](https://github.com/kujolang/kujo/commit/24c3e081)
use `cargo test --locked --all-features --test serious_scripting_phase_c typed_boundary`.
VM and interpreter output must match byte for byte. The recorded API body,
first JSONL object and first CSV data row all yield USD, 125, true.
Nested array diagnostics stop at two and mark truncation. The fixtures cover
absent, null, unknown and sensitive inputs, defaults, depth, references,
invalid decimal conversion and publication after validation.

## 06a–e comparison and measurements

[Report and generator 24c3e081](https://github.com/kujolang/kujo/commit/24c3e081)
use the [S2 CSV](../../examples/orders-report/orders.csv) and
[matching JSONL](../../tests/fixtures/phase_c/orders.jsonl).
Run `target/debug/kujo run scripts/phase-c/compare.kujo -- /tmp/new-sorted.jsonl`
from the repository root with a fresh path. The macOS x64 VM and interpreter
produced byte-identical comparison output. The paid projections were USD 125,
USD 375 and EUR 200. Both streaming reports matched the Phase B oracle
(EUR 200 and USD 500) with one row per batch.

| Existing path | Types and order on S2 | Limits and failure locations |
|---|---|---|
| parse_csv_rows | Strings, including header, source order | 8 MiB input, invalid quote byte or CSV record position |
| jsonl_read_chunk | Decoded integer and boolean, source order | 512 MiB file, line must fit byte budget, line-local parse position |
| jsonl_sort | EUR first, USD ties stable, original types | 512 MiB file, one oversized line can exceed the sort budget, line-local parse position |
| awk visit_records | Printed fields in source order with comma separator | 8 MiB record, NR/FNR for logical records, no CSV quoting |
| jq visit_json | Typed paid objects in source order | 8 MiB JSON value, parser line and column, no resumable byte cursor |

[Linux x64 all-feature run 9983785e](https://github.com/kujolang/kujo/actions/runs/51746158559/job/159968198925)
ran `node scripts/phase-c/data.cjs` against the debug binary with debug
symbols disabled. One run per cell. Time includes process startup and atomic
publication. Peak RSS comes from GNU time. The generator repeats four rows
per currency i, paying only the first and fourth for 2i + 5 units per cycle.
It checks stdout and the published file against the closed-form total.
Every cell passed. Bytes below are logical file sizes and RSS, rounded
seconds are elapsed wall time. Temporary disk is one staged result, measured
by the size of that same file after publication. No spill files remained.

| Rows | Keys | Batch | CSV bytes | JSONL bytes | CSV s | JSONL s | CSV peak | JSONL peak | Temp bytes |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 10,000 | 4 | 128 | 115020 | 415000 | 0.420 | 0.568 | 57659392 | 56537088 | 63 |
| 10,000 | 4 | 4096 | 115020 | 415000 | 0.405 | 0.562 | 64077824 | 63406080 | 63 |
| 10,000 | 100 | 128 | 124520 | 424500 | 0.415 | 0.566 | 58626048 | 55517184 | 1485 |
| 10,000 | 100 | 4096 | 124520 | 424500 | 0.405 | 0.560 | 64593920 | 64593920 | 1485 |
| 1,000,000 | 100 | 4096 | 12450020 | 42450000 | 39.055 | 53.751 | 67047424 | 66310144 | 1685 |

[Boundary tests](../../tests/serious_scripting_phase_c.rs) exercise split
quotes, multiline data, BOM, CRLF, partial UTF-8, empty files, invalid rows,
early stop, duplicate keys, overflow, too many groups and output failure.
A one-byte write limit leaves no destination or staging file. An existing
destination retains its original contents. [Cursor fix 5e806d7a](https://github.com/kujolang/kujo/commit/5e806d7a)
also checks that a U+FEFF at the beginning of a later field survives a batch
boundary. Only the initial file signature is stripped.

## Verification commands

At 5e806d7a on macOS 26.6.2 x64 use the following from the repository root.
The all-feature integration selection passed 324 tests. VM, interpreter and
dual each passed 150 runnable fixtures with 11 skipped. Dual used zero
fallbacks. Strict checks passed for the two modules and report. Eight local
10,000-row trials passed. The Intel Mac provided the fifth pipeline target
locally after the first hosted Intel job was cancelled in the queue.
Its repeat measured 11,575,296, 11,493,376 and 11,460,608 bytes of RSS
at 4, 40 and 256 MiB. Both runtimes also read a sparse-file record at
byte 536,870,913 and passed six bytes including NUL and invalid UTF-8
through two cat stages with environment inheritance disabled.

```sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
cargo fmt --check
cargo check --locked --all-features --bin kujo
cargo test --locked --all-features --lib
cargo test --locked --all-features --no-fail-fast \
  --test serious_scripting --test serious_scripting_phase_b \
  --test serious_scripting_phase_c --test native_json \
  --test docs_examples --test readme_contracts --test cli_contracts \
  --test cli_json_contracts --test diagnostics_golden \
  --test markdown_unchecked_contract --test vm_interpreter_parity_surfaces \
  --test native_api_security_boundaries
for mode in vm interpreter dual; do target/debug/kujo test --runtime "$mode"; done
for f in modules/validation.kujo modules/pipeline_jobs.kujo examples/stream_orders.kujo; do
  target/debug/kujo check --strict "$f"
done
node scripts/phase-c/pipeline.cjs --large
node scripts/phase-c/data.cjs --small
```

The macOS x64 library run passed 1,737 tests with nine ignored. Formatting
and the all-feature binary check passed. A Linux repeat exposed two workers
racing to create the no-overwrite stop file. [Fixture correction 2f28c270](https://github.com/kujolang/kujo/commit/2f28c270)
gives the first worker sole responsibility for writing the marker once
both worker-specific files exist. All five Phase C tests passed locally
after the correction, including 50 consecutive runs of pipeline_waves
(each exercising both runtimes).

[Linux x64 rerun at 2f28c270](https://github.com/kujolang/kujo/actions/runs/51748487096/job/159975635438)
passed 1,752 library tests (nine ignored), 20 scripting tests, the visitor
comparison and all ten data trials. The million-row repeats measured 43.094 s
and 67,166,208 peak bytes for CSV, 61.431 s and 66,658,304 peak bytes for
JSONL. Both matched the oracle and staged 1,685 bytes. The scheduled large
runs take effect once the workflows reach the default branch.

[Five-target repeat at 5e806d7a](https://github.com/kujolang/kujo/actions/runs/51747210588)
passed every pipeline check, including hosted Intel macOS. The largest
increase from 4 to 40 MiB was 140 KiB on Linux arm64.

| Parent peak RSS in bytes | 4 MiB | 40 MiB |
|---|---:|---:|
| Linux x64 | 49,311,744 | 49,053,696 |
| Linux arm64 | 35,479,552 | 35,622,912 |
| macOS x64 | 11,067,392 | 10,997,760 |
| macOS arm64 | 22,560,768 | 22,577,152 |
| Windows x64 | 13,819,904 | 13,049,856 |
