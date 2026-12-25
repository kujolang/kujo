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
