# Kujo text builtin hardening, December 13, 2026

The pass started at kujolang/kujo main
`b0eee91c8c95c06d9b398945164f07fcd75aa433`. The verified implementation is
`eee6f4374aef41bf78c8f9c756118ffe78b66384`. The VM and interpreter use the same native string handlers
for everyday text normalization, repetition, padding, and tokenization.

## Baseline and fixes

All 28 existing native string tests passed against the previous verified
build. Code inspection identified avoidable allocations and repeat scans
in the common paths below. The paired CPU measurements exercise the
original and updated code through the Kujo CLI.

| ID | Priority | Finding | Change and evidence |
| --- | --- | --- | --- |
| TXT-01 | P1 | Trimming clean text, repeating text once, joining a singleton string, and replacing text with the same text made new copies. | Return the existing string allocation when the result equals the original by construction. Test shared storage and assignment isolation. |
| TXT-02 | P1 | Padding rescanned the full text and copied it even when it already fit. Both sides implemented the same validation separately. | Use Kujo's cached Unicode-scalar count, share an already-wide string, and use one width-validation path for the aliases. |
| TXT-03 | P2 | Line and word splitting lacked precise standard library contracts. | Document Unicode word boundaries, LF and CRLF splitting, and lone CR handling. Exercise these and empty literal split fields through both execution modes. |
| TXT-04 | P2 | Repeating text zero times still scanned the source. Widths and repeat counts passed through casts that could narrow on 32-bit builds. | Skip the scan for an empty result, preserve the existing character limits, and use checked conversion before applying those limits. Existing invalid and oversized-input tests exercise the same limits. |
| TXT-05 | P2 | Negative fractional widths between -1 and 0 were accepted after truncation. | Check the sign before converting the width. Tests cover all four aliases and preserve positive fractional truncation. |

Changes apply to allocation, character-count work, and width validation
in the native string functions. The Rust convenience APIs remain callable.
Regressions cover both execution modes and verify that data derived from a
shared string can be updated independently.

## Measurements

Paired tests used the default VM on Intel macOS with the same unoptimized
Rust profile and identical input scripts. Each case had one warm-up per
binary, followed by five runs per binary in alternating order. CPU time
is the process user plus system time, including startup, workload setup,
and the final length or field-count reduction. Every pair returned the
same checksum. These measurements apply to the listed workloads.

| Workload | Baseline median CPU ms (range) | Updated median CPU ms (range) |
| --- | ---: | ---: |
| trim clean | 106.0 (96.0–114.5) | 73.6 (68.1–74.3) |
| trim changed short | 850.9 (754.5–887.0) | 904.8 (820.2–1038.6) |
| pad already wide | 125.9 (118.3–168.3) | 84.8 (80.5–121.3) |
| pad growth | 67.0 (64.5–72.9) | 67.2 (66.8–79.0) |
| repeat one | 129.1 (127.8–140.0) | 97.4 (89.2–104.1) |
| split fields | 262.0 (255.8–305.2) | 271.1 (255.2–323.7) |
| lines and words | 525.0 (495.9–608.4) | 531.9 (486.9–615.4) |
| singleton join | 104.2 (94.5–115.2) | 85.7 (73.2–92.4) |
| identity replace | 546.3 (482.2–624.9) | 66.4 (54.8–69.3) |

The five unchanged-output workloads used 18–88% less median CPU time.
Growing padding was within 1%. The short changed-trim median was 6%
higher, with overlapping sample ranges.

Each case builds one input before a loop and sums the length of each
result. The long-input cases repeatedly use the same string allocation.
Input sizes for the clean trim, already-wide padding, repeat once,
singleton join, and identity replacement cases were 163,840, 81,920,
94,208, 122,880, and 102,400 Unicode scalars, respectively.

The changed short-trim and growing-padding cases check operations that
still have to construct new output. Dense split, line, and word cases
serve as controls for the retained tokenization implementation.

An experimental one-pass token array builder skipped an intermediate
vector, but the observed median peak resident size rose from 104.0 to
117.0 MiB for 400,001 split fields, from 56.8 to 65.5 MiB for 200,000
lines, and from 104.1 to 117.9 MiB for 400,000 words. Each comparison
used three runs per build with macOS `/usr/bin/time -l`. The
experiment also raised the median CPU time of the dense split loop
from 419.5 to 465.7 ms. The published implementation keeps the
existing tokenization path. Peak memory was measured for that
experiment only.

## Scope

| Phases | Coverage |
| --- | --- |
| 0–1 | Checked the exact baseline, existing builtin audits, dispatch and arity contracts, and baseline tests and measurements. |
| 2–4 | Reviewed intermediate vectors, Unicode scans, owned output, and existing bounded string metadata. |
| 5–6 | Preserved text and collection content. Agent-facing prompts, schemas, registration, and request replay are outside these local builtin paths. |
| 7–10 | Checked width and repetition validation, Unicode boundaries, array ordering, and copy-on-write behavior. |
| 11–13 | Reused standard-library string operations and the runtime's existing metadata cache. Behavioral tests cover semantics and storage identity, with timings kept outside CI assertions. |
| 14–16 | Documented line and word semantics and consolidated padding logic while retaining public library entrypoints. |
| 17–18 | Implemented and verified the findings above on the selected macOS feature matrix. |

## Verification

- `cargo fmt --all --check` and `git diff --check`.
- Library, string transform, CLI text and JSON, diagnostics golden, and fused append suites
  (1456 passed, 9 ignored). Ran offline with Rust 1.96.0, system OpenSSL,
  `--no-default-features --features runtime-network,runtime-jit`, and
  `--lib --test string_transform_contracts --test cli_contracts --test cli_json_contracts --test diagnostics_golden --test fused_append_contracts`.
- VM and interpreter Unicode CLI contract, plus a CLI check for a negative
  fractional width. The previous VM printed the unchanged text for that width.
- Release-state check, release roadmap gate, and
  `cargo audit --no-fetch --deny warnings`.
- Verification used the Intel macOS target available on this host. The
  full default-feature matrix was skipped after disk space ran low during linking.
