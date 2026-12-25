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

## Local verification · macOS x86-64

With debug symbols and incremental compilation disabled, the all-feature
build passed formatting, checking, strict checks for all four Kujo program
and module files, and the four-caller harness. [d07dd3bc](../../tests/serious_scripting_phase_e.rs)
covers both engines, an unrelated working directory with a shadow module,
private and missing imports, denied file access, the independent oracle,
invalid UTF-8, exact and over-limit inputs and oversized real totals.
The first concurrent run lost the executable at spawn. Both the isolated
binary rerun and the ordinary Cargo rerun passed all three tests.

The [d8938a0b lifecycle test](../../examples/report_host_probe.rs)
observed zero language task admissions, starts or detachments across
the fixture suite and 200 cycles. The debug probe's peak RSS moved from
18,558,976 to 18,796,544 bytes. Peak RSS includes allocator effects and
cannot establish a leak rate or guarantee bounded long-term memory.
Only the release runner below informs the latency decision.

```sh
cargo fmt --check
cargo check --locked --all-features --bin kujo --example report_host_probe
cargo build --locked --all-features --bin kujo --example report_host_probe
cargo test --locked --all-features --test serious_scripting_phase_e
env -u KUJO_MODULE_PATH KUJO_ISOLATED_IMPORTS=1 cargo test --locked --all-features --example report_host_probe
scripts/report-host/verify.sh "$PWD/target/debug/kujo"
```

Additional all-feature gates passed. The library had 1,737 passes and nine
ignored tests. Phases A–D, captured scopes and embedded task globals passed,
including the opt-in Phase D ecosystem check. CLI, CLI JSON, diagnostics,
docs examples, Markdown checklist, native capability, README and parity
suites passed 293 tests. VM, interpreter and dual each passed 150 language
fixtures with 11 skips. Dual needed no interpreter fallback.

## 10d and 12a · release measurements and decision

[Linux x64 run](https://github.com/kujolang/kujo/actions/runs/51790847659)
at [a178eafa](https://github.com/kujolang/kujo/commit/a178eafad7ed8beaeea81631fb414cedd86ba51e)
used Ubuntu 24.04, Cargo release, all features, LTO off and 16 codegen
units for both executables. [Raw microseconds](serious-scripting-phase-e-results.json)
cover 21 runs per row including the first. First means first observed in
that mode, without flushing caches. Rates use total reports over elapsed time.
Every output matched the oracle. The VM subprocess includes startup and exit.
The library includes a fresh interpreter and parsing on each call.

| Path | Input bytes | First ms | Median ms | p95 ms | Reports/s |
|---|---:|---:|---:|---:|---:|
| One process | 259 | 29.730 | 23.279 | 29.668 | 41.49 |
| Process, 16 reports | 3,544 | 29.730 | 32.267 | 36.605 | 495.04 |
| S3 source CSV | 73 | 25.830 | 21.142 | 24.686 | 46.92 |
| Rust, one report | 259 | 2.121 | 1.034 | 1.259 | 901.29 |
| Rust, 16 reports | 3,544 | 9.505 | 9.553 | 9.691 | 1,675.23 |

The single process median exceeds the same-build S3 CSV by 2.137 ms.
S3 includes file access and a different parser. This comparison cannot
attribute that difference to JSON alone. The earlier macOS S3 run used a
different target and build. Linux peak RSS stayed at 17,506,304 bytes and
the thread count stayed at one across 200 cycles. These are endpoint samples.

**Decision.** Keep the one-shot wrapper and batch panel refreshes. Both
process p95 values clear the budgets declared in 73818b66. The faster
library path therefore does not justify a supported session. Row 12b
verifies the conditional decision and private lifecycle experiment only.
Rust library maintainers should reopen it for a demonstrated lifecycle need
or if a measured process budget is missed and the library clears it by the
declared speed factor. The C ABI still requires a second consumer.

To reproduce in a clean checkout with the same settings, run

```sh
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build --locked --release --all-features --bin kujo --example report_host_probe
env -u KUJO_MODULE_PATH KUJO_ISOLATED_IMPORTS=1 target/release/examples/report_host_probe "$PWD/target/release/kujo"
```
