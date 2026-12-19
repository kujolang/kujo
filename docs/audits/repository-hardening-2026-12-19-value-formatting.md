# Kujo runtime value formatting hardening, December 19, 2026

The pass started at kujolang/kujo main `adc351a786c23d2b51e8a35adc3ff343bdb1e8e8`. The verified implementation is `699db8c6f7e4eb473cf38ce8dbce98067485164e`. It covers the runtime display formatter used by `to_string`, `print`, `eprint`, and interpreter interpolation. The shared renderer uses Rust's formatting API and Kujo's existing integer formatter.

## Findings

| ID | Priority | Evidence and impact | Implemented action |
| --- | --- | --- | --- |
| VF-01 | P1 | Nested arrays and dictionaries allocated text for each child, collected those strings, then joined and copied them. Some dictionary branches also hashed sorted keys again to recover their values. | Append children and separators to the final text buffer. Sort borrowed dictionary entries using the existing key order. |
| VF-02 | P1 | Print arguments were rendered separately and joined. Interpreter interpolation copied temporary rendered strings into its result. | Append directly into the line or interpolation buffer. Preserve evaluation order and publish a print line after every argument succeeds. |
| VF-03 | P2 | Passing a string to `to_string` copied its bytes. | Share the immutable string allocation. Copy-on-write preserves independent updates. |

The shared formatter retains Unicode text, plain display syntax, secret redaction, and existing formatting of numbers and containers. The parity test covers string and integer dictionary keys, nested arrays, struct fields, negative zero, the signed integer boundary, argument spacing, interpolation, and error handling before output. The CLI JSON formats and effect controls use their existing paths.

## Measurements

Five alternating pairs after one warm-up per executable. CPU time is process user plus system time, including startup and workload setup. Both binaries used the same unoptimized Rust profile with network and JIT features on Intel macOS. The default VM ran every workload except interpreter interpolation. Each pair produced byte-identical stdout as verified by its digest.

| Workload | Baseline CPU median ms (range) | Candidate CPU median ms (range) |
| --- | ---: | ---: |
| array | 1300.3 (1282.2–1325.0) | 783.7 (733.1–792.2) |
| records | 3555.5 (3491.1–3579.5) | 1191.4 (1149.5–1240.8) |
| interpolation | 3261.3 (2983.8–3445.5) | 1115.4 (1073.0–1140.6) |
| existing text | 83.9 (79.2–90.8) | 70.1 (66.0–71.7) |
| small scalar | 435.5 (426.3–438.5) | 444.2 (422.9–463.6) |
| print arguments | 1093.9 (1055.2–1124.5) | 420.3 (410.5–441.6) |

Array conversion used 40% less median CPU time. Nested record
conversion and interpreter interpolation used 66% less. Multi-argument
printing used 62% less, and repeated conversion of existing text used
16% less. The small-integer control had a 2% higher median with
overlapping sample ranges.

- Array conversion rendered 18,000 integers 65 times.
- Record conversion and interpreter interpolation rendered 2,300 nested records 50 and 45 times, respectively.
- Existing text converted the same 131,072-scalar string 250 times.
- Scalar conversion formatted a small integer 5,000 times.
- Multi-argument printing emitted 14 lines containing a nested-record array and two scalar arguments.

This pass measured CPU time. Ownership and traversal show which temporary string allocations are avoided. Peak RSS and release-build performance were outside the benchmark scope.

## Checklist coverage and verification

| Phases | Evidence |
| --- | --- |
| 0–1 | Inspected published main, earlier hardening reports, VM and interpreter dispatch, existing tests, and source-matched CPU baseline. |
| 2–4 | Traced display allocation, dictionary lookups, output buffering, and string ownership. |
| 5–6 | Preserved complete display text, diagnostics, and existing secret redaction. Prompts, tool schemas, retries, and replay are outside the formatting paths. |
| 7–10 | Checked failure precedence, key ordering, signed numeric output, redaction, and copy-on-write behavior through normal runtime entry points. |
| 11–13 | Reused existing dependencies and added a deterministic parity regression. Timing measurements run outside CI assertions. |
| 14–16 | Documented existing display behavior. Kept debug formatting, serialization, and product integration paths available. |
| 17–18 | Implemented and verified the changes with the checks below. |

- Baseline passed 63 tests from `native_representation_parity` and `cli_contracts`.
- Candidate passed 1615 tests with 9 ignored. Command:
  `cargo test --locked --offline --no-default-features --features runtime-network,runtime-jit --lib --test native_representation_parity --test cli_contracts --test cli_json_contracts --test diagnostics_golden -j 2`.
- Both builds used system OpenSSL, Rust 1.96.0, disabled incremental compilation, and zero debug info for development and test profiles.
- The stdout formatting and stderr printing probes matched byte for byte on both builds and both runtime engines.
- `cargo fmt --all --check`, `git diff --check`,
  `bash .github/scripts/check-release-state.sh`,
  `bash scripts/release_candidate_gate.sh --roadmap-only`,
  `cargo audit --no-fetch --deny warnings`, and strict inventory generation passed.
  Regenerated two non-executable line references in the source inventory.
- Full default-feature and cross-platform test matrices were outside this pass.


No cross-repository follow-ups arose from this pass.
