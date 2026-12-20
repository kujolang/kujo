# Kujo performance handoff · after Phase XII

Work in a separate worktree. Follow AGENTS.md. Preserve unrelated changes.
The shipping runtime stays VM-first. Do not merge, change the default or
publish without explicit authorization. Record each experiment, including
losses, and keep diagnostic builds separate from production comparisons.

## 1. Review integration first

At the 2026-12-20 fetch, origin/main was 1a454bd7. Phases I–VII and
the integration branch were ancestors. Phase VIII–XI (787211ca, 15 new
commits) is an ancestor of XII (5071208e, 45 more). One PR from
codex/native-performance-phase-12 to main covers both, including later
report-only commits. No separate cherry-picks. Refresh before acting.

```sh
git fetch origin
trial=origin/codex/native-performance-phase-12
git merge-base --is-ancestor origin/codex/native-performance-8-11 "$trial"
git rev-list --left-right --count origin/main..."$trial"
git diff --stat origin/main..."$trial" -- src tests Cargo.toml .github
git worktree add -b codex/native-performance-qualification ../kujo-qualification "$trial"
```

If main advanced, test its integration in that worktree. Review defaults,
dependencies, packaging, CI schedules, unrelated fixes and raw artifact sizes.
Run the [offline reconstruction](readiness.md) on the historical snapshot.
Keep historical receipts immutable. Requalify any changed runtime or build.
Separate the decision to integrate opt-in improvements from enabling them.

## 2. Reduce actual compiler memory

Measure VM and automatic peaks in the same executable. Require compiler
activation, emission, finalization and return. Only Windows passed the
stock generated probe. Profile first-touch code pages, scratch and mapping
retention across distinct functions and teardown. Repeat the [PGO study](profiles.md)
with the shipping toolchain and independent training data. Preserve VM
memory. Require both point and upper bounds strictly below 15% for every
primary, application, weighted, generated and multi-function case. Report
absolute bytes. Repeat retained-memory tests after cache saturation.

## 3. Resolve startup and cold regressions

Use dedicated Intel Mac controls, same-directory copies, A/A, reversed
paths and at least 100 balanced pairs per condition in two campaigns.
Compare V/VI where practical and main/XI/XII with the new build. Require
median regression below 3%, p95 below 5% and passing interval controls.
Check Apple Silicon median and p95, Intel first output and Intel/Windows
bytecode latency. Measure first compilation with the same timer in both
binaries. Separate the first two Linux log traversals from steady state.
Investigate cache construction and conversion without delaying accounted work.

## 4. Close the measured throughput gaps

- Reproduce Intel fixed8 against both main and XI. Inspect machine code and
  alignment. Compare strided7, signed inputs, odd widths, aliases and mutation.
- Sweep short calls from 1 to 80,000. Isolate timing floor, entry guards,
  dispatch and return. Compare matched block composition for arithmetic
  and long calls. Keep per-call and batched measurements separate.
- Profile invoice processing on both Linux targets. Separate JSON parsing,
  lookup, allocation and projection. Check multiple schemas and verify output.
- Measure scatter crossover past 100 calls, reporting first use and cumulative
  elapsed time. Preserve warm tree, scatter and log improvements.
- Add independent checkable cold compilation controls for Go and Rust if
  pursuing original compile-speed claims. Separate frontend, bytecode,
  native linking and startup. No general Rust safety claim follows from parity.

## 5. Requalify before promotion

Extend the existing verification tools with new revisions and receipts.
Run the [validation matrix](validation.md), no-JIT and minimal builds,
capabilities, cancellation, recursion, error parity, ownership, strict replay,
packaged installs and explicit rollback. Verify scheduled protection on main.
Run two matched production campaigns and mixed soaks on all five hosts.
Verify archive hashes, executable identities, outputs and native coverage.
Recompute the 200 cells and report every failure. Keep the VM default
until every applicable gate passes. A default change requires fresh tests
and measurements on the actual new build.

See [platform evidence](platforms.md) and [the original audit](../native-runtime-phase-12.md).
