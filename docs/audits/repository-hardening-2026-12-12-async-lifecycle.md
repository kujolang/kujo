# Repository hardening, pass 7 — promises, backpressure and shared state

## Repository and baseline

`kujolang/kujo` implements a Rust bytecode VM and interpreter with shared
native async operations. The isolated hardening worktree on
`codex/runtime-hardening-20261212` started at `42b7e9922924f29ca8e3571128b8ddcd272da01e`.
Verified implementation: `a98f9145b1d7aa10b475546f3e141a478d6f2ea8`. The changed paths use the
existing Tokio, futures and standard-library synchronization primitives.

Earlier passes covered CLI inputs, agent and package state, formatters,
DocGen and TLS, filesystem batches, database leases, and module imports.
This pass traced native promise aggregation, both runtime wait paths,
channel backpressure and shared values. The exact prior executable
reproduced a mixed cached/pending failure in both engines. Indexing a
pending-only result array with original input positions panicked and
closed the aggregate promise. The normal CLI reported runtime exit 4.

Baseline format checks passed. The prior executable passed all 150
runnable fixtures under each of VM, dual and interpreter modes, with 11
configured skips. The shared counter returned its expected scalar.

## Findings

| ID | Priority | Area | Finding and evidence | Action | Status |
|---|---|---|---|---|---|
| D12A-01 | P0 | Promise aggregation | The worker shadowed the original results with a shorter pending-only array, losing cached values and panicking for some original indices. | Keep one input-sized results array through completion. Verify interleaved, repeated and cached inputs at a concurrency limit of one in Rust and through the CLI. | Fixed |
| D12A-02 | P0 | Argument validation | An earlier cached rejection could hide a later argument that was not a promise. | Validate every input before reporting the first cached rejection. Cover a cached rejection followed by a non-promise. | Fixed |
| D12A-03 | P1 | Wait scheduling | The aggregate cloned every waiter before applying the concurrency limit. | Clone and poll each waiter only when admitted by the existing bounded join. Preserve input order and shared completions. | Fixed |
| D12A-04 | P0 | Channel backpressure | A cancellable task blocked in a full channel send never observed its flag and could keep an admission slot occupied. | Share the send path across engines and let cancellable senders check their flag during backpressure. Check that the queued message survives and the cancelled send stays out of the queue. | Fixed |
| D12A-05 | P0 | Promise waiting | A task blocked in a promise wait could stay admitted after cancellation. | Give blocking waits a cancellation-aware path in the VM, interpreter and `promise_wait`. Keep cancellation local to the waiter. Verify that a second waiter still receives the producer result. | Fixed |
| D12A-06 | P1 | Shared state | The global store held a redundant per-entry mutex and allocated copies of keys on reads and integer updates. Replacing a value could destroy it while holding the store lock. | Keep synchronization in the owning mutex, borrow lookup keys and drop removed values after unlocking. Check checked-add and shared-state contracts and benchmark a VM counter. | Fixed |

## Coverage and compatibility

| Checklist | Evidence |
|---|---|
| 0–1 | Reviewed earlier hardening reports, current async dispatch, task admission, shared promise state and channel consumers. Recorded the starting revision, prior baseline and direct two-engine regression. |
| 2–4 | Traced pending receiver allocation, cached results, task wait lifetimes, queue locking and shared-state lookups. Used paired measurements where applicable. |
| 5–6 | Concurrent waits are used by agent scripts. Their result shape and rejection reporting remain usable, and detailed debug traces stay behind the existing option. Prompt schemas, tool registration, provider replay and handoff payloads were outside these native paths. |
| 7–10 | Reviewed capacity, task admission, cancellation races, closed-channel errors, shared state, aliases and original input ordering. Channel methods retain FIFO and backpressure. |
| 11 | Reused the locked Tokio and futures dependencies and Rust synchronization. |
| 12–14 | Added direct and two-engine regression tests and updated the standard library and language references. Existing CI collects the new tests without a timing ratchet. |
| 15–16 | Retained the standard public Rust channel representation, promise receipt, native dispatch and current wait aliases. Kept other concurrency compatibility surfaces. |
| 17–18 | Applied and verified the changes against the gates below. |

Builtin signatures, CLI output schemas, configuration, environment
variables and persisted formats retain their existing contracts. Valid
mixed aggregates now produce every result in input order. A cancelled
wait does not publish a rejection into the producer's cache. Cancellation
stops the current task wait and preserves independently running work.

Cancellation of blocking provider, filesystem, or subprocess effects was
outside these code paths. No cross-repository changes are required. No
additional P0 or P1 follow-ups were established within the reviewed scope.

## Performance

Three alternating before/after pairs ran the same 8,000-step shared counter
in the VM using the locked macOS debug binaries. Each step incremented and
read the shared slot. Every run emitted the same `8000` result.

| Measurement | Before median | After median | Observed range |
|---|---:|---:|---|
| Elapsed time | 0.36 s | 0.37 s | Before 0.36–0.37 s, after 0.37–0.38 s |
| User plus system CPU | 0.35 s | 0.36 s | Both 0.35–0.36 s |
| Peak RSS | 11.35 MiB | 11.41 MiB | Before 11.33–11.41 MiB, after 11.32–11.43 MiB |

The benchmark shows no clear speed or memory improvement. The source
removes the per-value mutex, read-key allocation and eager clone of
inactive aggregate waiters. Those changes reduce specific operations.
Throughput under contention and cross-platform performance were outside
the measurement.

## Verification

```sh
cargo fmt --all --check
git diff --check
export RUSTC_WRAPPER="$EVIDENCE_DIR/rustc-with-ram-link.sh"
export KUJO_PASS7_LINKER="$EVIDENCE_DIR/link-on-ram.sh"
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --lib -j 1
export RUSTC_WRAPPER=/Volumes/KujoPass7Scratch/rustc-ram-output.sh
export TMPDIR=/Volumes/KujoPass7Scratch/runtime-tmp
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --lib -j 1
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked \
  --test channel_progress_contracts --test concurrency_lifecycle_contracts -j 1
"$CARGO_TARGET_DIR/debug/kujo" test --runtime vm
"$CARGO_TARGET_DIR/debug/kujo" test --runtime dual
"$CARGO_TARGET_DIR/debug/kujo" test --runtime interpreter
```

The first attempt hit the host storage limit during LLVM code generation.
The retry routed code generation outputs, linking and test temporary files to
a temporary RAM volume with the same default features and assertions.
The library suite passed 1,476 tests with 9 ignored.
The channel suite passed 1 test and the lifecycle suite passed 20. All
150 runnable fixtures passed in each of VM, dual and interpreter mode with
11 configured skips. Both direct probes returned `[41, 42]`. Format and
whitespace checks passed. Verification ran on macOS and covered the stated
Rust integration suites.

Baseline and candidate receipts and the timing harness are preserved under
`.audit-evidence/hardening-round7-20261212/` in the original checkout. The
local Rust wrapper used a temporary RAM volume for generated artifacts.
