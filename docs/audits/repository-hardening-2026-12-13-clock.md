# Kujo clock and duration hardening, December 13, 2026

## Repository and baseline

This pass started at kujolang/kujo main
`9879058bdce274afbae6ba92a4fee22e347d80f3`. The verified implementation is
`a7879a7ecebd35353184c1b6e93529d1a4121c4c`. Kujo exposes its clock builtins through Rust's interpreter and
VM. The implementation uses Jiff for wall-clock timestamps and Rust's
`Instant` for monotonic intervals.

On Intel macOS, the previous verified binary matched the checked-in
date/time output in both execution modes. A separate baseline probe found
that `now()` discarded fractional seconds, an elapsed value from the
nanosecond timer could precede a near-zero first reading from the
millisecond timer after a 25 ms delay, and `format_duration(-1250)`
returned `-1250000000ns`.

## Findings and changes

| ID | Priority | Finding | Correction and evidence | Status |
| --- | --- | --- | --- | --- |
| CL-01 | P0 | `now()` returned a float formed from whole Unix seconds even though its contract promises fractional seconds. | Convert the full Jiff duration to seconds. Fixed-value Rust tests cover positive and negative fractional timestamps. | Fixed |
| CL-02 | P0 | The millisecond, microsecond, and nanosecond timers each initialized their own monotonic origin. Their readings could not be compared after unit conversion. | Initialize one process-local origin for all three names and keep each unit and precision. A CLI test brackets cross-unit samples with the nanosecond timer in both runtimes. | Fixed |
| CL-03 | P2 | Duration formatting chose units using signed comparisons, so every negative input was formatted in nanoseconds. | Apply thresholds to absolute magnitude and retain the original signed value in the rendering. Test all four units through both runtimes. | Fixed |
| CL-04 | P1 | The synchronous sleep handler allowed non-finite or out-of-range floats to reach a saturating integer cast. | Reject values that cannot represent finite non-negative milliseconds before invoking the host delay. Verify non-finite values, the numeric bound, and a valid zero delay without waiting on invalid inputs. | Fixed |

The first of the three monotonic timer calls establishes the common origin.
After that point their values are comparable by unit conversion. Programs
using `now()` see wall-clock fractions at the precision supplied by the
system clock and representable by a float. The changed native results are
clock readings, signed duration strings, and synchronous delay errors.

## Scope and remaining work

| Phases | Coverage |
| --- | --- |
| 0–1 | Checked the exact Git revision, prior hardening coverage, public clock docs, dispatch paths, dependencies, existing fixtures, and baseline output. |
| 2–4 | Removed duplicate timer origins and kept one lazy process-local epoch. The work adds no growing state. No latency or memory claims were measured. |
| 5–6 | The changed natives produce scalar values and concise errors. Model context, schemas, tool registration, retries, and handoff volume are outside the execution path. |
| 7–10 | Checked clock gating, numeric conversion, unit compatibility, native arguments, and deterministic signed formatting. |
| 11–13 | Reused Jiff and standard-library timing facilities. Added native and CLI regressions with no additional dependency or timing-throughput gate. |
| 14–16 | Updated standard-library contracts and release notes. Replaced inconsistent timer initialization and kept the supported entrypoints. |
| 17–18 | Implemented and verified the findings above. |

The invalid-delay change concerns the synchronous native. Async scheduling
and platform timer resolution were outside this pass. No cross-repository
changes or open findings resulted from the scoped audit.

## Verification

- `cargo test --locked --offline --no-default-features --features runtime-network,runtime-jit --lib --test clock_builtin_contracts --test cli_contracts --test cli_json_contracts --test diagnostics_golden --test lean_runner_contract -j 3`
  passed 1,452 tests on Intel macOS. The library suite passed 1,379 tests,
  including both new clock tests. Nine tests were marked ignored. The build
  used the local OpenSSL installation, debug info disabled, and a separate
  Cargo target directory.
- `kujo run tests/test_stdlib_datetime.kujo` and `kujo run --interpreter tests/test_stdlib_datetime.kujo`
  matched the checked-in output byte for byte before and after the changes.
- The paired local clock probe observed fractional wall-clock seconds and a
  common timer origin with the patched binary. Its negative duration changed
  from `-1250000000ns` to `-1.25s`.
- `cargo fmt --all --check`, `git diff --check`,
  `cargo audit --no-fetch --deny warnings`,
  `bash .github/scripts/check-release-state.sh`, and
  `bash scripts/release_candidate_gate.sh --roadmap-only` passed.

The full default-feature and cross-platform release matrix was outside this
verification scope.
