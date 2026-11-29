# Kujo JSON and token performance hardening

## Repository and scope

This pass began on clean `main` at `c9ad53c5e241c29dbdd2f71e53b3da4dc958dc35` and verified source and tests at `2e2ebf84fd44447ff83790391f50b9698a7c7169`. Kujo's VM and interpreter share native JSON encoding and the AI token estimation and context-fitting helpers. This pass focused on those production paths, using locked Rust dependencies and the runtime's actual value representations.

## Findings

| ID | Priority | Evidence | Change | Status |
| --- | --- | --- | --- | --- |
| PERF-01 | P1 | JSON preflight sorted string and integer hash maps before the serializer ordered the keys again. The 1,000-row fixture issued 4,013 allocation calls. | Validate hash maps in place and sort before emitting JSON. On invalid input, revisit values in the historical conversion order to select the same diagnostic. Carry borrowed errors until that selection. Hoist array depth checks out of primitive-element validation. | Fixed in `5fded0e9` |
| PERF-02 | P1 | The estimator counted Unicode scalars before checking for ASCII and decoded non-ASCII characters individually for weighting. | Use the byte length for ASCII and count UTF-8 lead bytes for the extra Unicode weight. Preserve the scalar limit and integer results. | Fixed in `2e2ebf84` |
| PERF-03 | P1 | Context fitting rebuilt a dictionary for every preserved message, even when it already held exactly the expected fields. | Share compact canonical maps through the existing copy-on-write representation. Normalize fixed, overallocated, and extra-field maps as before. | Fixed in `2e2ebf84` |

## Paired measurements

Intel macOS 26.6.2, Core i7-9750H, Rust 1.96.0, and system OpenSSL 3.6.3. The baseline and candidate each used the same locked network-only development build with debug information and incremental compilation disabled. The Kujo library and probe used optimization level 3. Dependencies used the development profile. Each workload ran one warm-up pair and seven timed pairs in alternating binary order. The probe measures elapsed time across repeated native calls, excluding fixture construction and its initial output check. Every pair produced matching digests.

| Workload | Baseline median ms (range) | Candidate median ms (range) | Median change |
| --- | ---: | ---: | ---: |
| 250 serializations of 1,000 nested JSON rows | 338.7 (328.6–358.7) | 245.7 (236.0–261.5) | -27.5% |
| 400 serializations of a 4,096-key string map | 1164.2 (1138.1–1180.6) | 664.5 (659.7–672.4) | -42.9% |
| 250 serializations of a 4,096-key integer map | 431.1 (426.6–477.9) | 423.7 (419.6–429.7) | -1.7% |
| 500 serializations of an 8,192-item scalar array | 504.9 (502.1–515.1) | 479.2 (475.8–492.2) | -5.1% |
| 600 estimates of 1.26 MB ASCII text | 89.3 (85.9–93.9) | 28.7 (26.6–30.0) | -67.8% |
| 400 estimates of mixed UTF-8 text | 777.1 (758.2–808.5) | 449.4 (430.6–471.3) | -42.2% |
| 400,000 estimates of short ASCII text | 329.4 (326.1–332.0) | 321.2 (311.6–324.1) | -2.5% |
| 220 fits preserving all 2,048 canonical messages | 1214.6 (1125.5–1268.4) | 159.3 (153.4–232.8) | -86.9% |
| 350 fits trimming the 2,048-message transcript | 252.9 (239.2–269.1) | 160.3 (154.1–176.7) | -36.6% |

The allocation probe for 1,000 JSON rows went from **4,013 to 2,012 allocation calls** and from 550,144 to 406,080 requested bytes. Both produced 85,926 output bytes. The count repeats exactly in all three samples per revision. The budget test now rejects the extra ordering pass and leaves room for output-buffer growth.

The initial JSON change raised scalar-array elapsed time by 2.3% in the first paired set and 5.0% in a 15-pair repeat. Sharing the element depth check and skipping recursive calls for primitive elements produced the final array result above. The integer-map timing ranges overlap. Peak memory and the release LTO profile were outside this measurement.

Evidence includes the [linked Rust probe](evidence/kujo-json-token-performance.rs), [pair runner](evidence/kujo-json-token-performance.py), and [raw final samples](evidence/kujo-json-token-performance.jsonl).

## Compatibility and audit coverage

Ordered output, first-error diagnostics, nesting and scalar limits, redaction, message selection, and normalized fields are preserved. The existing CLI and Rust interfaces, schemas, capability boundaries, dependencies, and runtime configuration carry forward. The new code performs local computation and uses existing ownership rules. No cross-repository update is required.

| Phases | Evidence |
| --- | --- |
| 0–1 | Reviewed the latest LangArena comparison, prior hardening, runtime dispatch, existing JSON allocation and token contracts, and locked Cargo features. Built the baseline and ran its focused contracts before editing implementation. |
| 2–4 | Traced key sorts, scalar scans, dictionary allocation, and copy-on-write capacity. Kept measurements focused on native functions with matching outputs. |
| 5–6 | Checked the token estimator and message normalization contract. Model inputs and results retain the same byte and token counts for the measured cases. Tool registration, retries, replay, and handoff traffic were outside the changed paths. |
| 7–9 | Exercised deterministic string and integer map diagnostics, depth boundaries, Unicode inputs and text limits, and message retention. Existing secret serialization and I/O/capability handling stay in their original paths. |
| 10–11 | Reviewed the public JSON and AI helpers and the lockfile. The changed code uses the existing collections and dependencies. |
| 12–13 | Added regressions for first invalid values, the depth boundary, and normalized fields. The allocation ratchet fails on the baseline. Timing comparisons are diagnostic rather than CI thresholds. |
| 14–16 | Updated the AI runtime contract and changelog. Removed repeated work from the selected native paths. Runtime-wide refactors and general dead-code removal were outside scope. |
| 17–18 | Verified the retained revisions after refining the array control, then linked and ran the focused suites against the measured candidate. |

## Verification

- `cargo fmt --check`, `git diff --check`, `bash .github/scripts/check-release-state.sh`, and `bash .github/scripts/check-contract-version-sync.sh` passed. Standalone `rustfmt --edition 2021 --check` also passed for the probe.
- `cargo check --locked --offline -j 2 --no-default-features --features runtime-network --bin kujo` passed on the baseline and candidate with system OpenSSL, incremental compilation disabled, and debug information disabled.
- Standalone `rustc --edition=2021 --test` linked against the candidate library. The JSON allocation and diagnostic contracts, token integration contracts, VM/interpreter parity, allocation probe, and token unit tests passed all 141 executed checks. The array and error diagnostic assertions also passed on the baseline. The tightened allocation test failed as intended on the baseline with 4,013 allocations.
- Published v1.10.0 passed the pre-edit `kujo test --runtime vm` and `kujo test --runtime dual` baseline smokes, 150 runnable fixtures per mode. Candidate verification used the focused network-only build. The full default-feature release suite was outside the local matrix.

Build each revision in its pinned checkout using the same environment. Set `audit_probe_source` to the absolute path of the linked Rust probe above, and link it against each library before moving to the next revision.

```bash
OPENSSL_NO_VENDOR=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 \
  CARGO_TARGET_DIR="$audit_build" cargo rustc --locked --offline -j 2 \
  --no-default-features --features runtime-network --lib -- -C opt-level=3
rustc --edition=2021 -C opt-level=3 -L "dependency=$audit_build/debug/deps" \
  -L "native=$(pkg-config --variable=libdir openssl)" \
  --extern "kujo=$audit_build/debug/libkujo.rlib" \
  "$audit_probe_source" -o "$audit_probe"
python3 docs/audits/evidence/kujo-json-token-performance.py "$baseline_probe" "$candidate_probe"
```
