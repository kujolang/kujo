# CLI Machine-Readable Contracts

Status: stable v1.0.0 contract
Contract version: `1.0.0`
Last updated: 2026-05-31

This document defines automation-facing contracts for Kujo CLI JSON outputs and exit behavior.
The [Orders Report host example](HOST_REPORT.md) defines its own stdin and stdout protocol under `run`. Its exit 4 JSON is written by the script and leaves CLI diagnostics unchanged.


## Exit-Code Policy

Kujo user-facing commands follow this policy:

- `0`: command completed successfully
- `1`: command completed with a generic command failure or unmet gate (for example failed `test-run` assertions or benchmark throughput gate failures)
- `2`: command-line usage/argument parse error (Clap-level usage failure)
- `3`: lexical/parser diagnostic failure
- `4`: runtime execution/semantic failure
- `5`: IO failure (for example missing input file, read/write/create failure)
- `6`: internal/tooling failure (for example unexpected runtime panic surfaces or JSON serialization failure)

Notes:

- Commands that intentionally gate behavior (for example format check mode) can define their own failure status. See each command contract.
- For automation, treat any non-zero exit as failure unless a command-specific policy explicitly documents otherwise.
- `tests/cli_contracts.rs` and `tests/cli_json_contracts.rs` lock these exit-code contracts.

For `kujo doctor --json`, the `repo.working_tree` check reports an exact
changed-path count when the Git status preview fits. When Git status exceeds
the preview budget, the check retains its warning and reports
`changed paths (preview truncated)` in `observed`.

## Error Shape Policy

Current stable v1.0.0 baseline for CLI `--json` mode:

- `stdout` is reserved for machine-readable JSON payloads on successful command execution.
- `stderr` carries human-readable error text for failures.
- A non-zero exit code indicates failure.

Experimental `kujo grep --json` emits JSON Lines, with zero or more search
events followed by a summary. It follows the search command's status contract
of 0 for results, 1 for no results, and 2 for errors. Read any emitted events
alongside the process status because a later input can fail after earlier
matches have already streamed to stdout. See the [native search guide](search/usage.md).

Exception for `kujo run --json-runtime-diagnostics`:

- runtime/VM execution failures emit a machine-readable JSON error payload on `stdout`
- `stderr` is suppressed for those JSON-mode runtime failures
- non-zero exit code remains authoritative (`4` for runtime failures, `6` for internal failures in JSON serialization/panic paths)

Exception for `kujo lsp-rename --json`:

- runtime rename failures emit a machine-readable JSON error payload on `stdout`
- `stderr` is suppressed for those JSON-mode rename failures
- non-zero exit code remains authoritative (`4` for runtime failures, `6` for internal failures in JSON serialization/panic paths)

Exception for `kujo pack run --json`:

- workflow reports with status `fail` are written to `stdout` with exit code `1`
- if a child process exits unsuccessfully and emits a structured report with a different status, Kujo returns exit code `4` with the process error on `stderr`

Automation recommendation:

- Read JSON only from `stdout` on zero exit.
- Read JSON from `stdout` on non-zero exit when a command-specific exception above applies.
- Treat non-zero exit as authoritative failure signal.
- Capture `stderr` for troubleshooting and classification.

## Stable JSON Output Surfaces

The following command families are covered by schema-gating integration tests in `tests/cli_json_contracts.rs`.

### `kujo repl`

The REPL accepts submissions up to 1 MiB. Open delimiters, block comments,
and interpolation expressions can continue across lines. Mismatched closing
delimiters and unterminated ordinary strings are submitted for diagnostics.
Closing stdin while the editor is waiting for a continuation exits with code
`4`. A runtime error stops the current submission and leaves later
submissions usable. `:vars` lists user bindings in alphabetical order with
secret values redacted and startup names omitted. `:reset` clears user
bindings.

### `kujo bench`

The benchmark runner accepts regular UTF-8 Kujo source files up to 1 MiB.
`--iterations 0` returns usage exit code `2`. An empty benchmark directory
returns I/O exit code `5`. The command prints the benchmark report and returns
exit code `4` if a required interpreter or VM run fails, including when a
listed source file cannot be read. The JIT row is informational, so an
unsupported or unavailable JIT does not affect the exit status.

### `kujo test` fixtures

Fixtures run in filename order. A fixture passes when both its normalized
output and its exit code match. The default exit code is 0. A fixture that
intentionally exits with a different code can specify a decimal value from
0 to 255 in a sibling file such as `example.exit` for `example.kujo`.
This setting applies to every runtime mode.

Each child has a 120-second deadline and a 1 MiB limit per output stream.
Timeouts, oversized output, unreadable snapshots, and publication failures
fail verification with exit code 3. Updating or creating a snapshot requires
a matching exit code and publishes a complete regular file by replacement.
Snapshot destinations that are symbolic links are refused.

### `kujo serve`

TLS startup reads the certificate and private key from regular files, with a
4 MiB limit on each. The startup URL shows the bound address and actual port,
including the port assigned by the OS when `--port 0` is used.

### `kujo format --json`

The `--check` and `--write` flags are mutually exclusive in both output modes.
Combining them yields usage exit code `2` before opening or changing the file.
A formatting mismatch with `--check` returns exit code `4` and reports
`needs_formatting` in JSON mode.
Formatting preserves block comments and interpolated string contents. Editor
range formatting returns an empty edit list when a selection cuts through
a protected comment or string.
Both `format` and `lint` accept regular UTF-8 inputs up to 8 MiB.
Plain formatter previews print the exact formatted bytes. `format --write`
and `lint --fix` stage a sibling replacement, preserve permission bits and
update a symbolic link’s target. Hard links retain the previous file contents.
An edit fails if it detects a concurrent source change.
CLI and editor formatting
cap formatted output at 8 MiB. The CLI returns exit code `5` for an oversized
input and `4` for oversized output, with no file mutation. An unchanged
`--write` leaves the file's modification time intact.

Top-level object fields:

- `command` (string, constant `"format"`)
- `file` (string)
- `status` (string: `"preview" | "already_formatted" | "needs_formatting" | "written"`)
- `changed` (boolean)
- `options` (object)
  - `indent` (number)
  - `line_length` (number)
  - `sort_imports` (boolean)
  - `check` (boolean)
  - `write` (boolean)
- `formatted_source` (string or null)

The formatter preserves the bytes inside string literals, interpolation
expressions, and comments. Line endings outside those spans are normalized to LF.

### `kujo lint --json`

With `--fix`, stdout contains only the issue array, including when fixes are
applied. The issues describe the source before the fixes, so their locations
refer to the original input. Error-severity issues return exit code `4`
with the issue array on stdout. Unused private bindings declared with `let`,
`mut`, or `const` can get prefix fixes. Exported bindings and bindings
referenced by interpolation keep their names. If parsing a module with exports
produces diagnostics, lint suppresses prefix fixes for that module. A single
`--fix` invocation can apply multiple prefix fixes on the same source line.
Each reported replacement line is based on the original input. The
fallible-call warning uses source tokens to identify calls, try braces, and
inline error handling.
Autofixes preserve LF, CRLF, and bare CR line endings.

Top-level array of issue objects. Per item fields:

- `rule_id` (string)
- `line` (number)
- `column` (number)
- `severity` (string)
- `message` (string)
- `fix` (object or null)

### `kujo check --json`

Top-level object fields:

- `command` (string, constant `"check"`)
- `file` (string)
- `status` (string, currently `"ok"`)
- `statement_count` (number)
- `bytecode_instruction_count` (number)

### `kujo docgen --json`

Top-level object fields:

- `command` (string, constant `"docgen"`)
- `file` (string)
- `output_dir` (string)
- `module_doc_path` (string)
- `builtin_doc_path` (string or null)
- `item_count` (number)
- `languages` (array of strings)
- `project_json_path` (string)
- `gaps_json_path` (string)
- `capabilities_json_path` (string)
- `ai_tasks_path` (string or null)
- `diagnostics_count` (number)
- `undocumented_count` (number)
- `broken_link_count` (number)
- `warning_count` (number)
- `adapter_health` (object keyed by language id)
  - per-language object fields:
    - `files_scanned` (number)
    - `symbols_extracted` (number)
    - `doc_blocks_attached` (number)
    - `placeholders_emitted` (number)
- `cache_stats` (object)
  - `hits` (number)
  - `misses` (number)
- `gate_failures` (array of strings)
- `discovery_skip_counts` (object)
  - `max_file_size` (number)
  - `max_depth` (number)
  - `max_files` (number)
  - `invalid_encoding` (number)
- `discovery_limits` (object)
  - `max_file_size_bytes` (number)
  - `max_depth` (number)
  - `max_files` (number)
- `link_validation_skip_counts` (object)
  - `max_link_checks` (number)
  - `max_external_checks` (number)
  - `max_total_time` (number)
- `summary` (object)
  - `schema_version` (string, constant `"docgen-summary/v1"`)
  - includes mirrored totals plus `adapter_health`, `cache_stats`, `discovery_limits`, `discovery_skip_counts`, and `link_validation_skip_counts`

Implementation note:
- The `kujo docgen --json` payload is emitted from a typed single-source builder in `src/docgen/core.rs` (`build_cli_json_payload`) and guarded by both shape assertions and a fixture-backed snapshot test in `tests/cli_json_contracts.rs`.

### `kujo run --json-runtime-diagnostics`

Top-level object fields:

- `command` (string, constant `"run"`)
- `status` (string, constant `"error"`)
- `kind` (string, constant `"runtime_diagnostic"`)
- `contract_version` (string, currently `"1.0.0"`)
- `exit_code` (number, usually `4` for runtime/VM execution failures)
- `diagnostic` (object)
  - shape matches the shared diagnostic JSON contract fields:
    - `code`, `severity`, `subsystem`, `message`, `help`, `file`, `line`, `column`
- `runtime_kind` (string, optional; present when runtime error kind metadata is available)
- `call_stack` (array of strings, optional; present for runtime errors surfaced with stack context)

For direct vector builtin errors the CLI can fill the existing file, line
and column fields when the entry script has a single identifiable call.
Repeated references, aliases without a direct call and bytecode without
source retain unknown coordinates. Invalid `vec_top_k` counts identify the
argument and actual type. The JSON envelope and exit codes are unchanged.
`run --typed-builtins` is opt-in for both engines and changes script values
as documented in [the standard library](STANDARD_LIBRARY.md#typed-builtins).

### LSP CLI helper surfaces (`--json`)

Covered commands:

- `lsp-complete`
- `lsp-definition`
- `lsp-references`
- `lsp-hover`
- `lsp-diagnostics`
- `lsp-rename`
- `lsp-code-actions`

Each command has a stable top-level payload kind (array/object/null as applicable) with required field assertions in `tests/cli_json_contracts.rs`.

`kujo lsp-diagnostics --json` item fields:

- `code` (string, stable diagnostic code such as `KUJOLEX001` or `KUJOPARSE001`)
- `severity` (string, currently `"error"`)
- `subsystem` (string, one of `lexer`, `parser`, `lsp`)
- `message` (string)
- `line` (number)
- `column` (number)
- `file` (string or null)
- `help` (string or null)

`kujo lsp-rename --json` failure payload fields:

- `command` (string, constant `"lsp-rename"`)
- `status` (string, constant `"error"`)
- `kind` (string, currently `"runtime_error"`)
- `contract_version` (string, currently `"1.0.0"`)
- `exit_code` (number, currently `4` for runtime rename failures)
- `message` (string)

## Deterministic Human-Readable Test Summary Contracts

`kujo test` is intentionally human-readable, but these summary fields are contract-tested for operator tooling:

- `Runtime strategy: <mode>` is always emitted in summary output.
- `Fixture outcomes: passed=<N>, failed=<N>, skipped=<N>, expected_fail=<N>, runnable=<N>, discovered=<N>` is always emitted in summary output. `runnable` is the denominator used by `Passed <N>/<N> tests`; `discovered` additionally includes fixtures skipped because their first three lines declare `Run with: kujo test-run` or a `# Inventory: skip` comment. Inventory skips require their dedicated harness or explicit provider configuration; they are not executed or snapshotted by `kujo test`.
- A fixture may provide `<name>.interpreter.out` for exact interpreter-only diagnostics or advisory warnings. Interpreter mode and dual fallback use this file when present; VM mode continues to use `<name>.out`. No diagnostic lines are discarded by this override.
- `--runtime dual` summary includes split counters:
  - `vm_primary=<N>`
  - `interpreter_fallback=<N>`
- Per-fixture fallback marker (`[dual fallback: interpreter]`) is emitted only when dual mode actually falls back for that fixture.

Coverage is locked in `tests/cli_contracts.rs`:

- `cli_test_discovers_and_runs_expected_fixtures`
- `cli_test_reports_fixture_failures_with_verification_exit_code`
- `cli_test_runtime_dual_mode_keeps_vm_primary_for_vm_drift_fixture`
- `cli_test_runtime_vm_mode_executes_vm_drift_fixture_without_snapshot_mismatch`

## Dual-Mode Inventory And Human Render Expectations

- Canonical dual-mode command inventory and stability classification:
  - `docs/CLI_DUAL_MODE_OUTPUT_INVENTORY.md`
- Human-render helper migration status and intentionally low-level residual call sites:
  - `docs/OUTPUT_HELPER_MIGRATION_NOTE.md`

Human-render determinism policy:

- Snapshot-style tests should use deterministic, no-color render paths where available.
- For operator-facing colorized paths, `NO_COLOR=1` should route to deterministic plain-text output when supported.
- Snapshot/test updates for human text must only happen when output intent changes are deliberate and documented in the same change.

## Agent Project Contracts

Agent Project commands use versioned payload identifiers:

- `kujo-agent-new/v1` for successful scaffolds, including `provider` and the
  boolean `credential_ready`; a live provider without a configured credential
  fails unless `--no-credential` explicitly requests a config-only scaffold.
- `kujo-agent-inspect/v1` for inspection. `external_state.credential` exposes
  only the declared name, configured state, and source; it never exposes a value.
- `kujo-agent-run/v1` and `kujo-agent-eval/v1` for execution and evaluation.
- `kujo-agent-auth/v1` for credential set/status/remove operations. Payloads may
  expose the provider or connector target, credential environment-variable name,
  scope, storage class, and status, but never credential bytes.
- `kujo-agent-error/v1` on Agent Project JSON-mode failures written to `stderr`.

When `kennel.toml` has malformed dependency metadata, `agent inspect --json`
exits with code `2` and emits `kujo-agent-error/v1`. `doctor agent --json`
includes the failed `agent.dependencies.manifest` check in its Doctor report.
If a child stream exceeds 8 MiB, the Agent Project command exits with code `1`.
In JSON mode it emits `kujo-agent-error/v1` on stderr and no result on stdout.

Agent Project manifests, provider and integration JSON files, and file prompts
must be regular UTF-8 files no larger than 8 MiB. Input failures use the
existing error payload when JSON output is requested. Agent runs without
`--workcell` reject prompts longer than 6,000 Unicode scalar values with
exit code 2 before invoking integrations. Workcell runs in one checkout
serialize image preparation and execution with `.kujo-agent/workcell.lock`.
Each receipt can refer to its own private `.kujo-agent/workcell-run-*.json`.

Agent credentials must never be accepted as ordinary command arguments because
arguments may be retained in shell history or visible in process listings.

## Contract Change Rules

Any payload-affecting change to the documented JSON shapes requires all of the following in the same change set:

- update this document
- update `tests/cli_json_contracts.rs` contract assertions
- add/update a `CHANGELOG.md` contract-impact note

## Negative-Path Fixture Guarantees

`tests/cli_json_contracts.rs::cli_json_negative_paths_have_stable_failure_signals` locks these failure-path automation guarantees:

- missing input files for JSON-mode `format`/`lint` exit with code `5`, emit no JSON payload on `stdout`, and report a deterministic read-failure message on `stderr`
- malformed CLI parameters (for example non-numeric `--line`) exit with code `2`, emit no JSON payload on `stdout`, and return Clap usage diagnostics on `stderr`
- unknown-symbol `lsp-rename --json` requests exit with code `4`, emit deterministic JSON error payloads on `stdout`, and keep `stderr` empty

## `kujo upgrade [VERSION] --json`

Success writes one JSON object to stdout; download progress goes to stderr.
Errors follow the normal stderr diagnostic convention, with no failure JSON:
exit 2 for malformed arguments, exit 4 for upgrade resolution, ownership,
transport, verification, permission, and replacement failures, and exit 6 for
an internal blocking-worker failure. Successful checks, no-ops, and installs
exit 0.

```json
{
  "current_version": "1.3.0",
  "target_version": "1.3.0",
  "status": "up_to_date",
  "changed": false,
  "platform": "macos-arm64",
  "destination": "/Users/example/.local/bin/kujo",
  "installation": "standalone",
  "upgrade_available": false,
  "backup": null
}
```

Versions are normalized without `v`. `status` is `upgrade_available`,
`up_to_date`, `newer_local`, `upgraded`, or `downgraded`. `changed` is true only
for installation; `upgrade_available` compares the original installed version
with the target (strictly greater), including after installation. `platform`
is `linux-x64`, `linux-arm64`, `macos-x64`, `macos-arm64`, or `windows-x64`.
`destination` is the resolved running executable path. `installation` is
`standalone`, `npm`, `cargo`, `development`, or `managed`. `backup` is null
unless replacement succeeded, then it names the retained prior executable.

`--check` resolves latest or an exact target and writes no installation, lock,
staging, backup, or receipt files. Managed installations may check successfully;
installation attempts fail with original-package-manager guidance. A newer
local version is preserved when resolving latest, even with downgrade opt-in.
Explicit older targets require `--allow-downgrade` only when installing.
See [runtime upgrade](RUNTIME_UPGRADE.md) for integrity and recovery limits.

## Installed-tool import isolation

`kujo run --isolated-imports FILE -- ARGS...` disables implicit `.`/`./modules` roots and automatic Kennel lockfile discovery. Imports use entry-file roots and explicit `KUJO_MODULE_PATH` roots; filesystem operations still use the caller's current directory. The mode propagates to child Kujo processes through `KUJO_ISOLATED_IMPORTS=1`. Isolated mode passes exact script arguments through a JSON array in `KUJO_SCRIPT_ARGS_JSON`, including empty argv and empty arguments. Non-isolated runs ignore this JSON override. This does not restrict program permissions and is not a sandbox. Default runs retain existing import lookup behavior.

Interpreter-specific fixture expectations are limited to intentional diagnostic
contracts: `error_no_stack_test`, `test_undefined_var`, and
`error_call_stack_test` use the interpreter subsystem/code; `simple_error_test`
also preserves explicit annotation and undefined-function warnings;
`test_http_headers` preserves the static warning for its intentionally invalid
header-key argument. Runtime output, error text, and call stacks remain exact.

## Runtime measurement artifacts

`kujo run --measurements new-report.json program.kujo` uses the normal VM and
scheduler path and writes `kujo.runtime-measurements/v1` separately from stdout.
See [the measurement contract](RUNTIME_MEASUREMENTS.md) and
[`schemas/runtime-measurements-v1.schema.json`](../schemas/runtime-measurements-v1.schema.json).
The flag conflicts with `--interpreter`; it does not enable JIT or add capabilities.
The destination must not exist (including symlinks). Creation/write failure exits
5; argument conflict exits 2. Parse failures create no artifact. Runtime failures
retain exit 4 and existing diagnostics, and record `runtime_error` when export
succeeds. Compile errors and runner panics record their distinct outcomes.
Abrupt process termination need not produce a valid artifact. Never accept an
empty/truncated report as completion or continuation authority.
On a [bytecode cache](BYTECODE_CACHE.md) hit, source read and lookup time
remain in `source_parse_wall_ns` and `bytecode_compile_wall_ns` stays zero.
Cache publication is outside the compile span. No fields or exit codes change.

Additive native boundary/function entry and owned-argument dispatch counters are
specified in `RUNTIME_MEASUREMENTS.md`. Older v1 reports may omit them; absence is
unavailable, not zero or evidence that native execution did not occur.

## Opt-in Windows descendant lifetime

`kujo run <file> --kill-children-on-exit` establishes an unnamed, non-inheritable
Windows job handle before parsing or executing the script. The job uses
`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` without either breakaway flag. The runtime
keeps the sole handle until Windows closes it at process termination, including
forced termination by an external host. Descendants inherit job membership;
they do not inherit ownership of the job handle. Normal `run` behavior is
unchanged when the flag is omitted.

Failure to establish or join the job exits with runtime error code 4 before
script effects. Non-Windows platforms explicitly reject the flag. Nested-job
restrictions imposed by the parent host may prevent admission; they are not
silently bypassed. This flag neither grants effects nor supplies a filesystem,
network, credential, adversarial-code or multi-tenant sandbox. It does not roll
back effects already performed. External hosts must still preserve uncertain
completion after timeout or cancellation.

Implementation reference (accessed 2026-09-30):
https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects
and https://learn.microsoft.com/en-us/windows/win32/procthread/nested-jobs.


## `kujo find --json`

Native Find emits entry objects as JSON Lines on stdout and diagnostic objects
as JSON Lines on stderr. Consumers must check the exit code and inspect
stderr for recoverable traversal faults. See the
[Native Find wire contract](find/README.md#compatibility-with-fd-1052) for
field shapes, raw-path encodings and exit statuses.

## Execution flags in Kujo 1.12.0

`kujo run` uses checked Rust execution plans with bytecode fallback. The
compatibility flags `--jit` and `--auto-jit` use that same runtime without
native compilation. Use `--vm` for ordinary bytecode or `--interpreter` for
the tree-walking interpreter. Combining `--vm` or `--auto-jit` with any other selector above is a
usage error (exit 2). The JSON output and diagnostic channels are unchanged.

### Historical engineering trials

See the [engineering record](audits/native-runtime-performance-2026-12-18.md).

Phase VI changes when the CLI creates a worker pool. The check payload,
diagnostics, exit codes and execution flags remain unchanged. The native
cost reports are engineering artifacts outside the CLI JSON schema.

Phase V preserves the selection rules and JSON schemas. Worker diagnostics
are developer traces on stderr. A guard miss is internal and does not
create a new exit code or success payload.

## Phase VII engineering trial

Plain run and check file arguments can bypass command-tree construction. Options that select structured output still use their existing parsers. Exit codes, diagnostic destinations and JSON schemas are unchanged.

### Experimental standalone compilation

Only builds with Cargo feature `experimental-aot` reserve `native`.
Use `kujo native FILE -o OUTPUT [--target linux-x86_64]`. Success creates a
new Linux ELF and exits 0 silently by default. With `--stats`, success
prints one line to stdout after publication. Space-separated decimal
fields in order are `header_bytes`, `code_bytes`, `literal_bytes`,
`total_bytes` and `spill_bytes`, each written as `name=value`. The first
three sum to the file length. Spill storage is stack space, excluded
from the file. A failed compilation emits no statistics. Errors use stderr. Invalid targets and
usage exit 2, lexical or syntax failures 3, unsupported programs and expansion
limits 4, file and publication errors 5, internal encoding failures 6.
Directories, kujo.toml, kujo.lock, imports and exports are unsupported
inputs (4). A standalone source does not consult adjacent package metadata.
The optional `--untrusted` flag denies stdin and stdout. Either
`--allow-stdin` or `--allow-stdout` selects restricted mode and grants
only the named streams. With no policy flags both are permitted.
Capability denials exit 4 before output creation. Unsupported policy
flags exit 2. See the [effect matrix](EXPERIMENTAL_AOT.md#phase-4-executable-capabilities).
There is no JSON mode or interpreter fallback. See the
[preview scope](NATIVE_COMPILATION_CHECKLIST.md).

## Experimental utility events v1

For each of `kujo du`, `kujo awk` and `kujo jq`, put Kujo-specific options
before ordinary arguments. `--kujo-capabilities` prints a JSON object with
version 1, tool name, experimental and events booleans, max_record_bytes
and supported permissions. `--kujo-untrusted` denies filesystem reads.
`--kujo-allow-fs-read` restricts capabilities to reads. Standalone launchers
do not reserve these options.

`--kujo-events` emits UTF-8 JSON Lines. Each object includes version 1 and kind.
Data events have kind `data` and carry du bytes and path (or path_base64
for non-UTF-8 Unix paths), awk record number and exact output text, or jq
value. A `diagnostic` has code and message. Codes are entry, du, awk and jq.
A `complete` event ends the stream with status, count of data events (null
when unavailable after an error) and truncated. Reject missing completion,
truncated output and unexpected statuses even if some data was emitted.
An I/O failure can prevent delivery of the final event. Stream order follows
operand and program order. Directory siblings are sorted by native path.

Without filesystem identity, du accepts apparent sizes for a single
non-directory operand or independent leaves with explicit link counting
(`-l`). Allocation, traversal and deduplication report an entry error.

Ordinary mode has no envelope. du returns 1 on errors, awk returns 2 on
errors or the program's explicit exit status, jq uses 2 for usage, 3 for
filter compilation, 4 for no output with -e and 5 for invalid JSON or evaluation errors where
classified. jq -e returns 1 for final false/null and 4 for no output.
Unexpected VM failures can return 4. Experimental status mappings are
covered by tests/utility_cli.rs.

### Explicit bytecode

`kujo build-bytecode FILE -o NEW.kujobc` emits no stdout on success.
`kujo run-bytecode [OPTIONS] FILE.kujobc -- ARGS...` and
`kujo-bytecode [OPTIONS] FILE.kujobc -- ARGS...` preserve program stdout.
For [v1 artifacts](BYTECODE_ARTIFACTS.md) the exit codes are as follows.

| Exit | Meaning |
|---:|---|
| 0 | Build or execution completed |
| 2 | Usage, wrong artifact extension or non-VM mode |
| 3 | Source lexer or parser diagnostic during build |
| 4 | Compilation, unsupported representation, invalid artifact, ABI mismatch or runtime error |
| 5 | I/O, missing input or output already exists |
| 6 | Internal runtime failure |

Build and artifact validation failures use stderr. After validation,
`--json-runtime-diagnostics` uses the existing `run` envelope on stdout,
including its command field and VM stack conventions. With `--measurements`
the entry source and bytecode compilation wall counters are zero. Artifact
I/O, decoding and verification occur before VM setup and are included only
in external end-to-end timings. These counters do not measure module parsing.

### Experimental batch execution

`kujo-light run FILE -- ARGS...` and
`kujo-light run-bytecode FILE.kujobc -- ARGS...` use the corresponding
source or bytecode contracts. Successful compact batches emit their buffered
stdout at completion. Options including capabilities, diagnostics and
measurements use the matching full companion. Measurement files therefore
describe the full runtime. Use an external timer for the compact path.
Missing command or unsupported subcommand exits 2. Failure to locate or
start a required companion or write compact output exits 5.
See [batch limits and rollback](LIGHT_RUNTIME.md).

## Strict check

`kujo check FILE --strict --json` retains the normal success object. On a
static type failure it exits 4 with empty stdout and one JSON array on stderr.
Each entry uses the LSP diagnostic shape with code `KUJOLSP002`, severity
`error` and the supplied file path. Positions use the editor's best available
location, falling back to line 1, column 1 when no symbol can be located.
Earlier usage, input, parsing and compilation failures retain their ordinary
contracts. Plain check and run do not opt in. The diagnostics CLI resolves
sibling imports relative to its input just as the editor does.
When supplied, the second argument of `spawn_process`, `execute`,
`execute_status`, `pipe_commands` and `pipe_bytes` must be a dictionary.
Strict checks and editor diagnostics flag known incompatible types.
Option names and individual values still undergo runtime checks.

## Offline builtin discovery

Use `kujo api spawn_process --exact --json` to look up a registered name,
`kujo api process-exec --json` to search by capability, or
`kujo api --limit 100 --offset 0 --json` to page through the local inventory.
Search is case sensitive. Rank by exact name, prefix, substring, canonical
name substring, then capability substring. Ties use ascending name order.
The limit defaults to 20 and accepts 1 through 100. Offset counts matching
names from zero. Queries longer than 256 bytes and empty exact queries are
usage errors. No matches and past-end offsets succeed with an empty items array.

The `kujo.api/v1` object contains runtime version, query, exact, limit,
offset, total matches, global coverage counts and items. Item names are
unique. Canonical names and aliases come from runtime registration. Capability
and allow-flag arrays list static gates. Additional effects may depend on
options or external commands. A null feature or feature_enabled means no
feature mapping is supplied. False means that feature is disabled in this
build. A registered name alone does not guarantee availability on this host.

Coverage measures checker information. A precise entry has concrete argument
and return types. Partial includes optional or unknown types and known returns
with no recorded parameters. Dynamic has no parameter detail and an unknown
return. Missing means no checker entry, including after gradual fallback.
Each item includes `coverage_reason`. A precise entry has null here. A
partial or dynamic entry explains the remaining uncertainty, including
option-dependent results such as PostgreSQL diagnostics, streamed HTTP
responses and structured AI errors. The explanation is descriptive text.
Branch on the coverage class rather than matching the text. For example,
`kujo api db_query --exact --json` reports why the result remains Any.
Counts do not measure runtime correctness. Null signature, result_type, fields,
arity, errors or example means unspecified. An arity object has min and max,
with null max for unbounded calls. Consumers must ignore new fields.

Process signatures and field descriptions are also available through hover
and completion. Docgen now includes the three process signatures in builtin
records. The discovery examples use a Kujo executable on PATH. Review any
example before running it with the indicated permissions.

### Source script arguments

`kujo run [HOST OPTIONS] FILE -- ARGS...` gives `args()` the parsed script
arguments, including empty strings and literal unit separators. A source
invocation without script arguments yields an empty array even with host flags
such as `--interpreter`. A non-isolated invocation with no supplied arguments
still honors the legacy `KUJO_SCRIPT_ARGS` environment override. See the
[CLI module](CLI_PARSER_PACKAGE.md) for typed conversion.

### Scripting reference

`kujo reference` and `kujo reference --compact` print a curated scripting
reference. `--agent` includes example syntax and excludes `--compact`.
Either form accepts `--json` to print one object with integer `version` 1,
`functions` (ordered objects with string `signature` and `result`) and
`examples` (an array of source lines, empty without agent mode).
This command requires no files or network. The full inventory remains
in [the standard library](STANDARD_LIBRARY.md).

## Experimental built-in utility commands

The [runtime utility matrix](utilities/RUNTIME_TOOLS.md) describes byte-stream
output. These filters write data to stdout and diagnostics to stderr. Success
and a downstream reader closing a pipe return 0. Usage or configured limits
return 2 and ordinary I/O errors return 1. Diff returns 1 for differences and
2 for trouble. Sort checking returns 1 for disorder and 2 for trouble. Xargs
returns 123 for ordinary child failures, 124 for exit 255, 125 for a signal,
126 for launch failure or 127 for a missing program. No JSON envelope is
added. Existing search, discovery and event contracts remain independent.
