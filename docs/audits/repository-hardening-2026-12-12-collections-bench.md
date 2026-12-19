# Kujo collections and benchmark hardening, December 12, 2026

## Repository and baseline

Kujo is a Rust language runtime with a bytecode VM, interpreter, native
collection functions, and a benchmark CLI. The pass started on `main` at
`610a81dbd5bd5067a13e078fcfe1d3f701de4d1c`. The verified implementation ends
at `689f5ff3f579ef6448d9f177fa7cd94caa789415`. The isolated worktree preserved the native-search checkout.

The prior verification at this exact baseline passed 1,457 selected Rust
tests, four supplemental documentation tests, and 150 fixtures in each
runtime mode. Fresh baseline probes reproduced the callback and benchmark
failures below. Earlier passes addressed lexer/parser, formatting, package
metadata, and runtime input boundaries. This pass followed collection
callback execution and benchmark result reporting from their entry points.

## Findings

| ID | Priority | Finding and fix | Status |
| --- | --- | --- | --- |
| CB-01 | P0 | Interpreter collection callbacks could treat a runtime error as truthy, print a partial result, or continue invoking callbacks after a failure. `map`, `filter`, `reduce`, `find`, `any`, and `all` now return the first runtime error immediately. Explicit `Err(value)` return values remain data. | Fixed |
| CB-02 | P0 | The VM fast path accepted extra arguments to the same six functions. Check exact arity before dispatch and let the shared native path produce invalid-arity diagnostics. | Fixed |
| CB-03 | P0 | `unique` used debug text as a key and could keep values that runtime equality treats as duplicates, including mixed numbers and signed zero. Reuse the ordered set implementation and retain the first representative. Exact keys still use hashing. Indexed scalar comparison validates narrow candidates with the same epsilon predicate and preserves exact integer comparisons. Compound values use the existing equality scan. | Fixed |
| CB-04 | P0 | The benchmark CLI returned success with zero measured iterations, an empty directory, or failed required runtime modes. Reject zero iterations, report an empty directory, and return a failure after printing the per-mode report when interpreter or VM fails. JIT results remain informational. | Fixed |
| CB-05 | P1 | Benchmark file loading bypassed the regular-file and 1 MiB source ceiling. Reuse the bounded reader before UTF-8 decoding. | Fixed |
| CB-06 | P0 | Benchmark summary helpers summed durations directly and could overflow even when the mean or median was representable. Reuse the overflow-safe mean and selection-based median from the statistics module. | Fixed |

The collection regression exercises all six callbacks in both runtime entry
points and proves callbacks after the failure do not run. The initial broad
run also exposed a success fixture that passed a zero-parameter function
as a one-parameter callback. The fixture now checks that invalid callback
separately and uses a valid predicate for success assertions. Indexed numeric
deduplication is compared with the ordered reference scan across mixed
numeric values, epsilon boundaries, signed zero, NaN, infinities, rounding
above `2^53`, and prefixed sets. CLI tests cover both exit codes and output,
including an oversized source. Existing successful benchmark output,
signatures, schemas, file formats, configuration, and environment settings
are unchanged. `docs/STANDARD_LIBRARY.md` and the CLI contracts describe the
behavior corrections.

## Performance

A standalone debug-profile probe called each implementation on 4,000 scalar
values with 2,000 distinct elements. It verified equivalent outputs for
these fixtures and used thread CPU time to avoid counting scheduler waits.
The measurements use 20 alternating pairs after four warm-up pairs on Intel
macOS.

| Fixture | Baseline median CPU ms (range) | Candidate median CPU ms (range) |
| --- | ---: | ---: |
| Integer | 13.24 (11.81–14.22) | 8.92 (8.33–9.46) |
| Float | 15.19 (14.65–16.27) | 9.08 (8.72–10.00) |
| Mixed numeric | 14.71 (13.91–15.84) | 14.29 (13.70–15.32) |

The mixed ranges overlap. The probe measures the collection operation and
leaves CLI startup, compound values, and release-build performance outside
its scope.

## Verification

The selected locked Cargo suites passed 1,457 tests with 9 ignored.
The build reused the matching vendor directories from the original checkout.

```sh
cargo --config 'profile.dev.package.kujolang.debug=0' \
  --config 'profile.dev.incremental=false' test --locked --no-fail-fast \
  --lib --test cli_contracts -j 1
```

The candidate passed all 150 runnable fixtures in each of
`kujo test --runtime vm` and `kujo test --runtime dual`. The fixture
inventory skipped 11 in each mode. Three supplemental documentation policy
and README tests passed via `rustc --edition=2021 --test -C debuginfo=0`
with the worktree's Cargo manifest directory. `cargo fmt --all --check`,
`git diff --check`, `cargo audit --no-fetch --deny warnings`,
`bash .github/scripts/check-release-state.sh`, and
`bash scripts/release_candidate_gate.sh --roadmap-only` passed.

## Audit coverage

| Phases | Evidence |
| --- | --- |
| 0–1 | Confirmed the remote baseline, existing workspace changes and previous exact-revision checks. Reproduced runtime callback errors and misleading benchmark success on the starting binary. |
| 2–4 | Removed unreachable native collection arity branches, stopped work after callback failures, passed owned arguments directly, indexed ordered scalar deduplication and shared statistics helpers. Bounded benchmark input before allocating or parsing it. |
| 5–6 | Reviewed the report consumed by shell automation. Per-mode output remains available and exit status now carries required-mode failure. The changed paths are independent of AI prompts, tool registration, retries, and replay. |
| 7–10 | Checked parity of callback return and error handling, deterministic first representative selection, numeric boundaries, regular-file reads, and usable exit codes. No effect capability changes were needed. |
| 11–13 | Kept the dependency graph and lockfile. Added focused CLI and unit regressions without timing-based thresholds. |
| 14–16 | Updated public docs and the changelog. No companion repository is required. No new configuration or secondary implementation was introduced. |
| 17–18 | Implemented and verified the fixes within the local macOS matrix. |

Cross-platform and release-profile timings remain unmeasured.
