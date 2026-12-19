# Kujo JSON and JSONL runtime hardening, December 13, 2026

- Repository and branch: kujolang/kujo, main.
- Baseline: `72a4b941575df8a2fff602cd76be35adfdeac2ac`. Verified implementation: `b9a40f667147db8209782c788946c0ca0f69a689`.
- Scope: JSON input depth checks and JSONL chunk assembly shared by the VM and interpreter. The parser and JSON DOM come from the existing Serde JSON dependency. Previous passes covered JSON encoding, schema validation, and external JSONL sorting.

## Baseline and findings

The source-matched baseline passed all 9 original native JSON tests and
all 11 tests after adding the two compatibility cases. The baseline CLI
binary was retained from the previous verified main build. Its final
commit changed only audit documentation. The baseline and candidate
used identical inputs and checksum rules.

| ID | Priority | Evidence and impact | Implemented action |
| --- | --- | --- | --- |
| JD-01 | P1 | The depth walk accumulated every sibling on a heap worklist, even scalar elements. A wide array therefore needed temporary space proportional to its width. | Check the depth of a container's children once, then descend into containers only. Traversal keeps bounded stack frames proportional to depth, capped by the existing limit of 64. |
| JD-02 | P1 | The JSONL wrapper built an envelope with `json!`; the macro serialized the vector by reference and rebuilt each decoded row before conversion to runtime values. | Move the parsed row vector into the JSON envelope. Preserve the record-level and envelope depth checks, row and byte limits, offsets, and EOF detection. |

## Measurements

Process CPU time (user plus system) and maximum resident set size
came from seven alternating pairs after one warm-up per executable.
Both used the same unoptimized Rust profile and default VM on Intel
macOS. Runs include startup, input loading where applicable, and
checksum calculation. Every pair agreed on stdout.

| Workload | Baseline CPU ms | Candidate CPU ms | Baseline peak RSS MiB | Candidate peak RSS MiB |
| --- | ---: | ---: | ---: | ---: |
| numbers | 386.0 (345.9–439.1) | 400.2 (366.6–454.2) | 23.4 (22.5–25.2) | 26.0 (22.4–32.4) |
| records | 1645.6 (1472.0–1778.8) | 1581.1 (1466.1–1938.9) | 52.7 (48.6–55.2) | 50.9 (45.9–54.9) |
| jsonl chunk | 2071.6 (2004.0–2171.4) | 1565.5 (1486.2–1698.6) | 136.7 (134.7–137.4) | 97.8 (96.5–98.4) |
| small json | 407.2 (367.6–430.6) | 405.5 (384.4–421.2) | 10.7 (10.7–10.8) | 10.6 (10.6–10.7) |

The JSONL chunk used 24% less median CPU and 28% less median peak
RSS. The plain JSON CPU ranges overlapped. The number array median
CPU was 4% higher and its median peak RSS rose from 23.4 to 26.0 MiB
in the whole-process measurements.

An allocator-counting Rust probe measured the exact depth validators
on prebuilt arrays of nulls. At 60,001 elements, temporary
allocation and reallocation requests fell from 16 (2.0 MiB total
requested) to zero. At one million elements, they fell from 20
(32.0 MiB total requested) to zero. These counts cover allocation requests from the depth walk alone.

The number-array workload parsed 60,001 numbers seven times. The
record-array workload parsed 6,001 rows six times. The chunk workload
loaded 24,000 JSONL rows totaling 2,232,000 bytes and checked row count,
byte offset, and EOF. The small-object control parsed a two-field object
3,000 times. All data was generated locally. RSS measures the process
high-water mark and may include allocations outside the changed code.

## Coverage and compatibility

| Phases | Evidence |
| --- | --- |
| 0–1 | Checked main, previous audit scope, VM and interpreter dispatch, baseline tests, and local CPU/RSS baselines. |
| 2–4 | Traced heap worklist growth and row cloning through the parser and JSONL envelope. |
| 5–6 | Preserved result content and diagnostics for consumers, including agents. These builtins do not build prompts, register tools, retry, or replay requests. |
| 7–10 | Exercised depth boundaries, syntax-error priority, duplicate keys, offsets, and EOF. JSONL file and byte validation runs at the same boundaries. |
| 11–13 | Reused Serde JSON and stable behavior tests. Timing samples remain outside CI assertions. |
| 14–16 | Documented the root depth and last-value behavior. Kept the existing parser and shared its depth limit across callers. |
| 17–18 | Implemented both findings and reran runtime tests, CLI contracts, and paired measurements. |

Existing APIs, errors, formats, schemas, configuration, and environment
variables retain their contracts. The bounded JSONL reader still uses
the regular-file checks and filesystem-read capability. There are no
cross-repository dependencies or follow-ups from this pass.

## Verification

- Baseline `tests/native_json.rs` linked to the prior verified library with
  `rustc --edition=2021 --test -C debuginfo=0` and the preserved CLI.
  All 9 original tests and all 11 extended tests passed.
- Candidate `cargo test --locked --offline --no-default-features --features runtime-network,runtime-jit --test native_json --test json_serialization_contracts --test native_representation_parity --test cli_json_contracts -j 1`.
  53 passed, 0 ignored.
- The full Rust library suite compiled, but the linker ran out of disk space before tests could run (`--lib -j 1`).
- `kujo test --runtime vm` and `kujo test --runtime dual` each passed 138
  fixtures with 11 skipped and the same 12 failures on both builds. The
  network/JIT-only build lacks the database, image, and archive features
  required by those fixtures.
- `cargo fmt --all --check`, `git diff --check`,
  `bash .github/scripts/check-release-state.sh`,
  `bash scripts/release_candidate_gate.sh --roadmap-only`, and
  `cargo audit --no-fetch --deny warnings` passed.
- Baseline and paired workloads were driven locally through `kujo run`
  and `/usr/bin/time -l`. An optimized
  `rustc --edition=2021 -C opt-level=2 -C debuginfo=0` harness
  measured allocator requests from the extracted baseline and candidate validators.
- The test matrix targeted Intel macOS with system OpenSSL.
  Disk space limited testing to the network and JIT feature matrix.
  Cross-platform verification was outside the pass.
