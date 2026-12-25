# Phase E · host report verification

[Roadmap](../SERIOUS_SCRIPTING_ROADMAP.md#phase-e) · 2026-12-25

## Audit before implementation

Checked dc6208a8 and origin/main 61784cb6. The Phase D branch retains
Phase B's independent S2 oracle and Phase C's typed order adapter.

* 10. Kujo already supplies run, isolated entry imports, bounded stdin,
  restricted effects, deterministic JSON and process deadlines. A fixed
  wrapper can explicitly import one symbol and reserve stdout for a single
  result. A dedicated invoke command would still need a visibility policy,
  a value codec, a print sink, permission checks and identical diagnostics
  across both engines. It would also require a new runtime on each host.
  Start with the wrapper and keep the existing run contract.
* [Ability 1310603](https://github.com/kujolang/ability/blob/1310603/src/runtime.kujo)
  validates schemas before and after handlers and attaches policy receipts.
  [Dispatch a397e6d](https://github.com/kujolang/dispatch/blob/a397e6d/src/core/portable_commitments.kujo)
  uses sorted keys, bounded JSON and safe integers for commitments. Reuse
  the integer range and the validation module. The report has no approval,
  participant identity or workflow state. No SDK or portable digest needed.
* 12. [data_runner](../../src/data_runner.rs) runs trusted files in a fresh
  VM. [Captured scope tests](../../tests/captured_scope_embedding_contracts.rs)
  demonstrate mutable interpreter environments. Neither is a stable session
  contract. [Experimental builder](https://github.com/kujolang/kujo/blob/a1cd08282063e8b8776c70c40e2fab6e1bd28109/tools/exports/README.md)
  embeds trusted source, disables default features and keeps thread-local
  state. Its counter and lease tests inform the decision below.

## Decision rule declared before measurements

The named host is the Orders Report preview. One edit refreshes one S2
ledger. A whole panel refreshes 16 independent ledgers at once. These are
engineering budgets for this example, not customer SLAs. Use 21 measured
samples per mode on a clean Linux x64 runner with the same all-feature
release build. Include spawn, input, output and exit. Record first launch,
repeated single calls and batches separately. Nearest-rank p95 must be at
most 150 ms for one edit and 500 ms for a panel. Require exact parity first.
Consider a session only if the process path misses a budget and library use
meets it at least twice as fast, or if an independent host needs in-process
lifecycle control. Otherwise defer a supported interface. Require a second
independent consumer before considering a C ABI. Treat lifecycle checks as
a private experiment regardless of speed.

## 10a–10d · process contract

[Wrapper afccb420](https://github.com/kujolang/kujo/commit/afccb420de1b957c553f8492b0324a020d475115)
reuses Phase C's JSON adapter and the independent S2 totals (EUR 200, USD 500).
The [wire guide](../HOST_REPORT.md) specifies the fixed import, shape, errors,
permitted effects, upgrade path and one-shot fallback. No native CLI payload
or new effect changed. A request selector cannot import private helpers.

[Clean recipient run](https://github.com/kujolang/kujo/actions/runs/51791184747)
at [427dfd91](https://github.com/kujolang/kujo/commit/427dfd91624f352ba5fe57fafc7a7b576b8f9435)
verified the Phase B npm archive and executable digests on Ubuntu 24.04 x64.
It extracted only the source and test closure under a path containing a space.
Kujo 1.11.0, PHP 8.3.6, Node 22.23.5 and Python 3.12.3 each matched all
16 [wire vectors](../../tests/fixtures/report_host/cases.json), including
errors and exit statuses. Each also passed oversized stdout, invalid JSON
output, separate stderr, a 200 ms deadline and cancellation during a busy
loop. The 84 checks took 7.981 seconds after setup. This automated run does
not establish independent human onboarding time (V5).

## 12b–12d · lifecycle and ABI review

The private [probe](../../examples/report_host_probe.rs) gives each call
a fresh interpreter, fixed module path, restricted capabilities, a data
binding and private print sink. The calling thread owns the interpreter.
Only one evaluation runs at a time. It drops the interpreter before calling
the host sink with borrowed JSON, so the callback cannot reenter a live
session. Host cancellation is cooperative at entry and before delivery.
The test cancels before entry and verifies a callback error, a missing
import, separate output sinks and simultaneous host objects with opposite
filesystem read policies. It then repeats creation and teardown 200 times.
This fixed synchronous workload exercises no async host shutdown. Hard
deadlines, ambient process configuration and independent failure domains
remain reasons to keep the process route.

[Counter and lease fixtures](https://github.com/kujolang/kujo/blob/a1cd08282063e8b8776c70c40e2fab6e1bd28109/tools/exports/test)
cover thread-local handles, binary labels with embedded zeroes, distinct
output slots, transient copies, replacement, rejection and disposal.
An immutable buffer remains borrowed until its owner/index content changes,
the owner is invalidated or its thread exits. A successful replacement
releases the prior lease. Rejection releases the incoming leased input.
The [generator](https://github.com/kujolang/kujo/blob/a1cd08282063e8b8776c70c40e2fab6e1bd28109/tools/exports/generate.rs#L355)
maps invalid UTF-8, invalid result shapes and caught Rust unwinds to declared
fallbacks. An abort or invalid foreign pointer cannot be contained this way.
Its tested scope is Intel macOS, matching generated signatures, no recursive
entry, cross-thread handles or unload with live instances. There is no ABI
negotiation. This is a historical comparison, not a new target qualification.

PHP, Node and Python consume one report protocol. They supply no second
independent native lifecycle requirement. Before proposing a C ABI the VM
maintainers need two independent embedding consumers, per-target ownership
and panic tests, explicit ABI version and feature negotiation before handle
creation, and process fallback on incompatibility. No header or library is
published here.
