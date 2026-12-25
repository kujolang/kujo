# Serious scripting roadmap and implementation checklist

[Main roadmap](../ROADMAP.md) · [Source and ecosystem audit](audits/serious-scripting.md) · Started 2026-12-25

A developer should be able to write a small script, check it in CI, hand it to
someone without Kujo installed and recover when a real job fails. Use one
ordinary reporting tool to test that progression. It must work offline without
a model, hosted service or agent framework.

This is a sequence of engineering decisions. No release dates, new command
names or syntax are reserved. The audit is complete at its recorded revisions.
Current implementation states appear below. Existing capabilities count toward a
row once the owning team links evidence that they pass its acceptance test.

## Delivery order

| Phase | Initiatives | Exit decision |
|---|---|---|
| [A. Check a script](#phase-a) | 01 strict checks, 02 native types, 09 API discovery | Can the editor and CI explain the same errors before execution? |
| [B. Share a tool](#phase-b) | 04 CLI development, 03 standalone distribution | Can a second person run a packaged report on a clean machine? |
| [C. Process large inputs](#phase-c) | 05 process pipelines, 06 data transformation, 08 typed input | Does the report remain correct with large, malformed and slow inputs? |
| [D. Recover a job](#phase-d) | 11 broader replay, 07 recoverable workflows | Can a user reproduce a read offline and resolve a lost write response? |
| [E. Integrate with hosts](#phase-e) | 10 language interoperability, 12 embedding | Can existing applications call Kujo, and does embedding earn its maintenance cost? |

The numbers preserve the original priority list. Dependencies govern execution.
Start 01 and 02 together. Begin 09 with the first verified signatures. A CLI
prototype can proceed while checking matures. The byte pipeline and CSV reader
can progress independently. Start the subprocess prototype once the CLI and
typed input contracts settle. Recovery and embedding have separate gates.

### How to use this checklist

Use the row ID in issues, commits and verification records. Change **Open** to
**Active**, **Verified** or **Deferred**. For Verified, link the owning revision,
fixture, command, observed result and target. For Deferred, record the reason,
owner and condition for reconsideration. A deferred requirement narrows the
advertised scope. It cannot establish a passing gate.

Before each initiative, recheck the [audit](audits/serious-scripting.md) against
current main and the owning package. Prefer an existing verified API, then an
example or Kujo package. Add a Rust primitive only for a demonstrated runtime
gap. Maintain source execution as the fallback throughout.

### Shared fixtures and first pull request

Use a proposed `orders-report` example with local CSV input, a currency
column, integer minor units and a paid flag. The first fixture contains two
paid USD rows of 125 and 375 cents, an unpaid USD row of 900 and a paid EUR
row of 200. Expected sorted totals are EUR 200 and USD 500. Never add unlike
currencies. Keep human output, JSON and the expected file independently checked.

| ID | State | Deliverable |
|---|---|---|
| S1 | Verified | Capture the [typing probe](audits/serious-scripting.md#reproducible-typing-baseline), a valid call and a dynamic call as CLI and editor regression tests. Assert existing behavior before adding options. |
| S2 | Verified | Implement the tiny report in ordinary Kujo with current APIs. Commit inputs, expected outputs and a failing row. Register example behavior in `tests/docs_examples.rs` and the examples index. |
| S3 | Verified | Record baseline runtime revision, fixture hashes, OS, architecture, command, elapsed time and peak memory when measurable. Keep large inputs generated locally from a fixed seed. |
| S4 | Verified | Add a separate local publish fixture with a durable operation counter, lookup by key and a mode that commits then drops the reply. Use it for D only. Keep the basic report free of workflow dependencies. |

## Phase A

**Verified · 2026-12-25.** [Verification by row](audits/serious-scripting-phase-a.md)
covers all 12 Phase A rows on macOS x86-64 with all Cargo features enabled.
The [native signature tests](../tests/serious_scripting.rs) account for all
479 builtin names. VM, interpreter and dual mode each passed 150 of 150
runnable fixtures.

**Check a script before it runs.** The developer should be able to correct a
bad call in the editor or CI without changing what an untyped script means.

### 01. Opt-in strict checking

Owner — compiler, CLI and LSP maintainers. Starts with S1. Follow
[optional typing](OPTIONAL_TYPING_DESIGN.md).

| ID | State | Implementation and verification |
|---|---|---|
| 01a | Verified | Define which definite argument, assignment and return mismatches fail the opt-in check. Separate unknown types and unresolved imports from proven mismatches. Document diagnostic severity and exit mapping. |
| 01b | Verified | Feed the parsed program and module context through shared analysis. Cover the fast and full CLI paths. Preserve ordinary check JSON and both execution modes. |
| 01c | Verified | Test imported functions, mixed typed and dynamic modules, shadowing and a valid correction. Assert stable file, location and diagnostic identity across CLI and editor. Verify checks never execute top-level writes. |
| 01d | Verified | Publish a CI example with a single-file opt-in first. Trial project-wide adoption on an existing Kujo tool and classify false positives before proposing configuration defaults. |

**Pass** when the mismatch fails only under the selected policy, the correction
passes and existing dynamic programs keep their behavior.

### 02. Native API type coverage

Owner — builtin and analysis maintainers. Can start with S1. Reuse the
[native parity campaign](audits/native-api-representation-parity.md).

| ID | State | Implementation and verification |
|---|---|---|
| 02a | Verified | Compare builtin names, aliases, arity, checker registrations, capability gates and actual results. Publish counts for precise, partial, dynamic and missing signatures for the build under test. |
| 02b | Verified | Start with `spawn_process`, `execute_status` and `pipe_commands`. Describe every ProcessResult field, optional arguments and failure path. Keep the text pipeline distinct. |
| 02c | Verified | Reuse descriptors in checker, hover and completion. Verify `success` resolves and a misspelled field yields a useful location. Test valid alternate arities and capability denial. |
| 02d | Verified | Expand by family through file, JSON, HTTP, database and AI APIs. Compare VM and interpreter fixtures, mark conditional results explicitly and fail CI on new unexplained gaps. |

**Pass** the first slice when every process field is covered by positive and
negative checks. Track family coverage separately until each public name has a
verified signature or a documented reason it remains dynamic.

### 09. Machine-readable API discovery

Owner — docgen, CLI and editor maintainers. Requires 02b for the first slice.

| ID | State | Implementation and verification |
|---|---|---|
| 09a | Verified | Extend docgen's builtin records using 02. Include runtime version, feature availability, aliases, signature, capabilities, error cases, examples and canonical references. Represent unknowns explicitly. |
| 09b | Verified | Offer offline exact lookup and bounded text search. Specify deterministic ranking, tie order, pagination, no-match behavior and a versioned JSON shape. |
| 09c | Verified | Compare generated entries with enabled builtins and editor results. Run examples with minimal permissions. Snapshot alias, unavailable-feature, ambiguous and unknown queries. |
| 09d | Verified | Have one editor or MCP consumer read the same data. Test an older consumer against additive fields and measure response size on a clean offline install. |

**Pass** when a user can discover the process API, required permission and
correct result field offline, then verify the example under 01.

## Phase B

**Verified · 2026-12-25.** [Audit and acceptance evidence](audits/serious-scripting-phase-b.md)
covers S2, S3 and all nine Phase B rows. The [orders report](ORDERS_REPORT.md)
ships as a relocatable directory with a pinned runtime. All five
[recipient targets](audits/serious-scripting-phase-b.md#target-evidence)
passed, including offline Linux x64 and arm64 runs. The one-file experiment
remains a comparison only.

**Give someone a working tool.** Start with the report and its data files.
Success means the recipient can run and troubleshoot it without a source tree.

### 04. First-class CLI development

Owner — first-party Kujo module maintainers. Starts with S2. Extend the
[CLI parser](CLI_PARSER_PACKAGE.md) while preserving its pure parse contract.

| ID | State | Implementation and verification |
|---|---|---|
| 04a | Verified | Inventory two existing Kujo CLIs for duplicated parsing and rendering. Define a reusable command description for subcommands, option types, defaults, examples and help. |
| 04b | Verified | Layer conversion, validation and explicit precedence for flags, allowed environment values, config and defaults above parsing. Keep config and environment reads opt-in. |
| 04c | Verified | Generate help and one shell completion from the same description. Route progress and diagnostics separately from JSON. Disable prompts and color for noninteractive tests. |
| 04d | Verified | Convert the report and trial a second existing tool. Test aliases, repeated flags, empty values, spaces, Unicode paths, the option terminator, invalid input, exit codes and redirected streams. |

**Pass** when both consumers share the parser and help logic, existing syntax
still works and a caller can parse successful JSON without filtering output.

### 03. Standalone application distribution

Owner — runtime packaging and Kennel maintainers. Requires S2 and the command
contract from 04. Coordinate with the [native compiler checklist](NATIVE_COMPILATION_CHECKLIST.md).

| ID | State | Implementation and verification |
|---|---|---|
| 03a | Verified | Compare source plus runtime, [explicit bytecode plus matching runner](BYTECODE_ARTIFACTS.md) and the experimental AOT subset against the same report. Record supported imports, assets, external tools, size, startup and restrictions. |
| 03b | Verified | Assemble a relocatable directory for one target. Pin the runner, entry, dependency closure, lock provenance, asset paths and checksums. Reject unsupported imports, missing files, path collisions and incompatible runners before launch. |
| 03c | Verified | Define read-only asset lookup relative to the application, separate writable user data and preserve capability controls. Test an unrelated working directory, moved bundle, denied read and modified asset. Exclude credentials and review captured module text. |
| 03d | Verified | Build twice from pinned inputs and compare manifests and payloads. Test on a clean Linux x64 host offline with no Kujo, Kennel, project tree or warm cache. Verify stdout, stderr, exit status and rollback to the previous bundle. |
| 03e | Verified | Measure one-file packaging against the directory baseline. Decide whether extraction, signing, updates and size justify it. Qualify Linux arm64, macOS x64 and arm64, and Windows x64 separately before advertising those targets. |

**Pass** the first target when an independent recipient reproduces the report
and the missing-asset diagnostic. Label whether the deliverable is a directory,
a single-file VM application or a native executable. Keep untested targets open.

## Phase C

**Verified · 2026-12-25.** [Audit, budgets and evidence](audits/serious-scripting-phase-c.md)
covers all 14 rows. Pipeline checks passed on the five supported targets.
The million-row CSV and JSONL trials passed on Linux x64. The [streaming
report](../examples/stream_orders.kujo) retains at most 4096 currency groups.

**Process data larger than memory.** Keep the tiny report as an oracle.
Compare identical outputs across processing modes and measure memory as input
grows. A bounded reader alone cannot bound an unbounded group-by operation.

### 05. Streaming process pipelines

Owner — process runtime maintainers. Requires 02b for result shapes. Keep
`pipe_commands` and its existing sequential semantics available.

| ID | State | Implementation and verification |
|---|---|---|
| 05a | Verified | Specify a separate argv-based byte pipeline. Define input, output sinks, per-stage stderr limits, exit codes, timeout scope, cancellation and early consumer exit behavior. Preserve the process versus shell permission distinction. |
| 05b | Verified | Start connected stages concurrently, drain diagnostic streams independently and bound queues. Reuse existing environment, working directory and redaction controls. Close descriptors and reap started children on partial startup. |
| 05c | Verified | Use portable fixture programs to pass invalid UTF-8, zero bytes and input larger than capture limits. Require the downstream stage to acknowledge a first chunk before the producer finishes. Compare final bytes and stage statuses. |
| 05d | Verified | Exercise a slow consumer, a missing middle command, simultaneous stderr traffic, early exit, timeout and cancellation. Check bounded completion, no leaked children and documented platform differences. |
| 05e | Verified | Compare peak memory at 1× and 10× input with fixed queues. Add a scheduled large-log trial. Prototype bounded parallel jobs and group shutdown in a Kujo module before considering native supervision. |

**Pass** when stages demonstrably overlap, binary output is exact, failures
identify the responsible stage and measured memory stays within a predeclared
budget on each supported target.

### 06. Data transformation and streaming

Owner — standard modules and data package maintainers. Starts with S2 and S3.
Use 05 only for external producers.

| ID | State | Implementation and verification |
|---|---|---|
| 06a | Verified | Compare CSV parsing, JSONL chunks, external sort, awk and jq visitors on the report. Record type conversions, maximum record sizes, ordering and error offsets. |
| 06b | Verified | Provide a common Kujo iteration pattern for CSV and JSONL. Add incremental CSV support if required. Test split quotes, multiline fields, BOM, CRLF, split UTF-8, empty input, malformed rows and early stop. |
| 06c | Verified | Compose filter, projection, grouping and integer aggregation in Kujo. Specify overflow, duplicate keys, missing values and stable order. Bound distinct keys or spill to an existing external sort with cleanup. |
| 06d | Verified | Generate one million records and compare against independently calculated totals. Vary chunk size and cardinality independently. Track elapsed time, peak memory and temporary disk use. Simulate write failure and verify no partial final file. |
| 06e | Verified | Document extension points for database cursors, spreadsheets and columnar formats. Assign a package owner only where a real second workload needs one. |

**Pass** when tiny and large CSV and JSONL equivalents agree, bad records have
actionable locations and high cardinality either stays bounded or fails cleanly.

### 08. Typed external data validation

Owner — language analysis, schema and standard module maintainers. Requires 02
and S2. Coordinate error locations with 06.

| ID | State | Implementation and verification |
|---|---|---|
| 08a | Verified | Map supported struct fields, arrays, optional fields and nested values to the existing JSON Schema subset. Specify absent versus null, unknown fields, defaults and unsupported recursive shapes. |
| 08b | Verified | Implement a Kujo adapter first. Reuse validation before constructing a typed value. Keep CSV string conversion explicit and avoid silent numeric, boolean or currency coercion. |
| 08c | Verified | Return bounded errors with field path, row when available, expected type and actual kind. Omit sensitive values. Test malformed input, deep nesting, multiple errors and the error count limit. |
| 08d | Verified | Validate the same order from JSON, CSV and a recorded API response. Compare results in both runtimes and demonstrate a failed row cannot reach the publish step. |

**Pass** when valid representations yield equal values, invalid data fails at
the boundary and unsupported shapes produce an explicit diagnostic.

## Phase D

**Verified · 2026-12-25.** [Audit and evidence](audits/serious-scripting-phase-d.md)
covers S4 and all nine initiative rows. [Run the example](RECOVERABLE_ORDERS.md)
on a retained POSIX host with a cooperating local destination.

**Recover without duplicating a write.** Use the local publish fixture in S4.
Keep three operations distinct. Planning describes expected changes, replay
supplies test inputs and recovery checks what the destination actually did.

### 11. Broader record and replay

Owner — Kujo adapter and Replay Lab maintainers. Starts with S4 and 08.
Use [strict AI replay](AI_RUNTIME.md) as a compatibility control.

| ID | State | Implementation and verification |
|---|---|---|
| 11a | Verified | Pick one read-only HTTP request. Define canonical request identity, selected headers, response size, fixture version, repeated-call order and deterministic miss behavior. Keep live recording explicit. |
| 11b | Verified | Use synthetic inputs and allowlisted fields. Strip credentials, cookies and private payloads before persistence. Reject unapproved content and test sentinel absence in fixtures, diagnostics and logs. |
| 11c | Verified | Implement strict lookup before transport creation. Test hits, missing and corrupt fixtures, changed inputs and sequence exhaustion with networking denied. Verify zero live attempts and unchanged AI cassettes. |
| 11d | Verified | Package a minimal reproduction with versions, input hashes, required permissions and approved fixtures. Reproduce on a second machine. Evaluate file snapshots, process output, database reads and injected time separately. |

**Pass** when a second user can reproduce the same report and failure offline.
Keep write simulation confined to fakes. A recorded success cannot prove a
live write happened.

### 07. Simplified recoverable workflows

Owner — Dispatch with Ability, Workcell and example maintainers. Requires S4,
08 and the offline read fixture from 11. Use [existing recovery rules](RETAINED_HOST_RECOVERY.md).

| ID | State | Implementation and verification |
|---|---|---|
| 07a | Verified | Build a small Kujo example for validate, render, publish and verify. Map each step to existing Dispatch operations. Document required state, input and tool identity, evidence and invalidation rules. |
| 07b | Verified | Expose a plan through the example. Label reads, proposed writes, required permissions and opaque commands. Verify planning performs no mutation at the destination and never executes an opaque command to discover its effects. |
| 07c | Verified | Persist the operation key before submission. Kill the controller before submission, after destination commit and after local acknowledgement. Restart with retained state and verify the destination before accepting or retrying work. |
| 07d | Verified | Exercise changed input, concurrent resume, missing authority, stale evidence and unavailable lookup. Block uncertain cases for review. Keep repair, approval and execution separate. Verify parent outputs before declaring success. |
| 07e | Verified | Register explicit cleanup for temporary files, record cleanup failure and preserve evidence for review. Attach a sanitized RunLedger receipt and use Eval to check final contents and the destination counter. |

**Pass** when the lost-reply case produces one confirmed publication on the
cooperating fixture, unknown outcomes remain blocked and a new operator can
explain the decision from retained evidence. This establishes no general
exactly-once or rollback guarantee.

## Phase E

**Verified · 2026-12-25.** [Audit, measurements and decision](audits/serious-scripting-phase-e.md)

The [report wrapper](HOST_REPORT.md) passed with four callers. One report
took 29.668 ms at p95 and a 16-report panel took 36.605 ms on Linux x64.
The private Rust probe passed lifecycle checks. Both process budgets held,
so the conditional session work ends here. No public Rust session or C ABI.

**Use Kujo from an existing application.** Establish a portable process
boundary before accepting the lifetime and compatibility costs of embedding.

### 10. General-purpose language interoperability

Owner — CLI and integration maintainers. Requires 04 and 08. Reuse 03 for
clean-host distribution. Compare Ability and Dispatch protocols in the audit.

| ID | State | Implementation and verification |
|---|---|---|
| 10a | Verified | Choose one exported report function. Compare a Kujo wrapper around current run behavior with a dedicated invocation entry. Document module resolution, export visibility, input limits and permitted effects. |
| 10b | Verified | Specify versioned JSON input and output, numeric bounds, nulls, diagnostics, exit codes and protocol negotiation. Keep application printing separate from the result. Reject unsupported values and non-exported names. |
| 10c | Verified | Implement one Kujo reference caller and minimal PHP, JavaScript and Python consumer tests using argument arrays and the same fixtures. Keep the integration logic in Kujo. Test Unicode, malformed input, oversized replies, timeout and cancellation. |
| 10d | Verified | Compare outputs, error identities and exit codes on a clean host. Measure startup, repeated calls and batch throughput. Document upgrade compatibility and retain the one-shot path as fallback. |

**Pass** when all three external callers receive the same totals and typed
failure without parsing human text or installing an agent SDK.

### 12. Embeddable runtime

Owner — Rust library and VM maintainers. Requires 10d and a named host workload
with measured latency or lifecycle requirements.

| ID | State | Implementation and verification |
|---|---|---|
| 12a | Verified | Compare subprocess, batched calls and current Rust library use on the same workload. Review the experimental export builder in the audit. Record a threshold and a go or defer decision before adding a public interface. |
| 12b | Verified | If justified, prototype a narrow Rust session with explicit configuration, imports, capabilities, input, output, cancellation and teardown. Define thread ownership and reentrancy. Keep per-session state independent of process globals. |
| 12c | Verified | Run repeated creation and destruction, two hosts with different permissions, failed imports, cancellation and host callback errors. Check memory growth, retained tasks, output isolation and parity with 10. |
| 12d | Verified | Require a second consumer before proposing a C ABI. Compare existing export tests for handle lifetime, ownership, output buffers and errors. Document version negotiation, supported targets, panic containment and fallback. |

**Pass** the decision gate with a measured deferral or a qualified prototype.
Publish an embedding contract only after lifecycle tests and independent host
adoption. Use process isolation for workloads that require it.

## Verification and release checklist

**V1–V4 verified · 2026-12-25.** V5 awaits an independent participant.
[Follow-up hardening across all twelve initiatives](audits/repository-hardening-2026-12-25-serious-scripting.md) records the corrected contracts, regression runs and before/after measurements.

[Integrated candidate and evidence by gate](audits/serious-scripting-qualification.md)

| ID | State | Required evidence for each applicable delivery |
|---|---|---|
| V1 | Verified | [Full suite and local gates](audits/serious-scripting-qualification.md#v1--regression-evidence). Run the owning repository's targeted tests. In Kujo run `cargo fmt --check`, `cargo check` and targeted Rust tests. For runtime changes run the full suite and VM and dual language gates from [AGENTS.md](../AGENTS.md). |
| V2 | Verified | [Consumer checks](audits/serious-scripting-qualification.md#v2--consumer-contracts). For CLI payload changes update [machine contracts](CLI_MACHINE_READABLE_CONTRACTS.md), CLI JSON tests, diagnostics goldens where affected and [changelog](../CHANGELOG.md) together. Exercise an existing consumer. |
| V3 | Verified | [Effect limits and platform checks](audits/serious-scripting-qualification.md#v3--who-enforces-each-limit). For new effects verify restricted denial, least-permission success, limits, cancellation and redaction. Record which limits the runtime enforces, which require the host and which are estimates. |
| V4 | Verified | [Release samples and budgets](audits/serious-scripting-qualification.md#v4--verified-for-the-specified-workloads). For performance claims record comparable release builds, input size, target, repetitions and raw outcomes against S3. Set budgets before qualification. Report regressions and unsupported measurements. |
| V5 | Open | [Trial and return sheet prepared](SERIOUS_SCRIPTING_TRIAL.md). Have an independent user follow the documented path on a clean installation. Record time to first success, errors, intervention and rollback. Link evidence by initiative and target before changing release claims. |

Keep this plan separate from [performance ranking](LANGUAGE_INDEX_ROADMAP.md),
native compilation and experimental ecosystem promotion. A successful prototype
may close an engineering question without changing the stable runtime.
