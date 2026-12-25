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
