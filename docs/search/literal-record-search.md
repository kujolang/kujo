# Literal repository search performance

The follow-up measures direct line counting and positional file reads.
[Dense literal counts and repository search](dense-count-repository.md)

## What changed

The release comparison uses `fac3554b5b3bbe61ae71f4a78aace1e2df70f122` as the baseline and
`d68d8feafc951f775ce05c6ef5ca63dd4f72740b` as the candidate. Both build the same Kujo search engine
for `kujo grep` and the optional standalone `rg`.

| Priority | Finding | Change |
| --- | --- | --- |
| P1 | Every scanned file allocated a 64 KiB scan buffer and an 8 KiB transcoding buffer. | Each CLI worker now borrows one initialized pair across files. Each input still starts a fresh decoder with the same logical chunk sizes. |
| P1 | Matching modes that omit line numbers still counted newlines in skipped records. | Maintain byte offsets and match counts, and count line numbers only for consumers that use them. Context still tracks line gaps. |
| P2 | Ordinary literals constructed and parsed a regex AST, and the scanner checked records again after an exact prefilter hit. | Compile eligible literals directly and reuse exact hits. Regex prefixes still require full matching. |

The independent review checked record boundaries, smart case, byte offsets,
decoder state, and buffer borrowing. The isolated Intel macOS build also
compared the borrowed reader against the owned reader across plain text,
binary input and encoding switches.

## Same-runner benchmarks

Times are wall-clock medians in milliseconds.

The Linux runner exposed 4 logical CPUs on an
INTEL(R) XEON(R) PLATINUM 8573C. It pinned ripgrep 16.0.0 and the Blood bgrep
0.1.7 release archive. GNU grep 3.7 ran recursively where it could
reproduce the workload. The harness validated output, diagnostics, and
status, then ran two warmups and 11 interleaved warm trials with regular
file stdout. Blood matched the reference on 26 of 26
workloads. GNU grep skips sparse count because it emits zero-count files.

| Workload | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.92 | 1.92 | 1.13 | 1.15 | 1.58 | 0.81 | 0.56 |
| large-literal | 4.59 | 4.18 | 3.77 | 3.28 | 3.33 | 2.42 | 4.99 |
| large-no-match | 4.38 | 3.85 | 3.51 | 3.06 | 3.09 | 2.66 | 7.11 |
| large-literals | 4.36 | 3.86 | 3.57 | 3.04 | 4.36 | 2.98 | 7.37 |
| large-regex | 4.77 | 4.35 | 3.88 | 3.42 | 3.43 | 3.01 | 2.18 |
| common-count-lines | 8.49 | 8.54 | 7.40 | 8.10 | 14.26 | 7.51 | 8.29 |
| common-output | 84.55 | 84.53 | 83.27 | 83.53 | 88.22 | 78.20 | 82.78 |
| common-prefixed-output | 167.96 | 166.01 | 167.98 | 166.96 | 180.36 | 156.85 | 178.95 |
| standard-input | 4.48 | 3.98 | 3.75 | 3.22 | 3.65 | 2.98 | 4.97 |
| tree-one-thread | 2.85 | 2.90 | 2.11 | 2.18 | 3.10 | 1.59 | 1.44 |
| tree-four-threads | 4.12 | 3.61 | 2.86 | 2.85 | 4.41 | 1.71 | — |
| tree-sparse-one-thread | 5.40 | 5.41 | 4.70 | 4.66 | 5.22 | 3.91 | 3.73 |
| tree-sparse-four-threads | 5.29 | 5.73 | 4.38 | 4.50 | 5.85 | 2.92 | — |
| tree-sparse-line-count | 7.06 | 5.81 | 5.44 | 4.67 | 5.95 | 2.90 | — |
| tree-sparse-file-list | 2.45 | 2.46 | 1.76 | 1.73 | 3.49 | 1.81 | — |
| tree-dense-one-thread | 74.18 | 74.17 | 73.33 | 73.20 | 78.70 | 68.56 | 78.30 |
| tree-dense-four-threads | 71.76 | 71.75 | 70.46 | 70.71 | 71.09 | 68.43 | — |
| repo-fn-output | 10.44 | 10.15 | 9.56 | 9.12 | 9.26 | 3.50 | 12.42 |
| repo-fn-file-list | 8.33 | 8.23 | 7.47 | 7.38 | 8.14 | 2.03 | 1.88 |
| repo-fn-line-count | 9.14 | 8.84 | 8.13 | 7.86 | 8.48 | 2.45 | — |
| kujo-source-tree | 7.14 | 6.80 | 6.28 | 5.90 | 6.39 | 2.39 | — |
| tree-compressed-gzip | 4.36 | 4.40 | 3.41 | 3.45 | 13.21 | 3.09 | — |
| tree-compressed-zstd | 3.83 | 3.72 | 2.86 | 2.78 | 17.65 | 1.75 | — |
| fixed-pattern-file-1000 | 5.50 | 3.15 | 4.63 | 2.30 | 5.82 | 3.38 | 1.28 |
| fixed-pattern-file-10000 | 37.57 | 12.03 | 37.14 | 10.99 | 17.80 | 10.00 | 7.07 |
| source-tree-file-list | 3.47 | 3.06 | 2.70 | 2.32 | 2.71 | 2.17 | 2.19 |

Selected changes in wall-clock medians

- `repo-fn-output` went from 9.56 ms to 9.12 ms for Kujo `rg`.
- `repo-fn-line-count` went from 8.13 ms to 7.86 ms for Kujo `rg`.
- `repo-fn-file-list` went from 7.47 ms to 7.38 ms for Kujo `rg`.
- `tree-sparse-line-count` went from 5.44 ms to 4.67 ms for Kujo `rg`.
- `large-literal` went from 3.77 ms to 3.28 ms for Kujo `rg`.
- `tree-dense-four-threads` went from 70.46 ms to 70.71 ms for Kujo `rg`.
- `fixed-pattern-file-1000` went from 4.63 ms to 2.30 ms for Kujo `rg`.
- `fixed-pattern-file-10000` went from 37.14 ms to 10.99 ms for Kujo `rg`.

Kujo `rg` recorded lower medians than ripgrep on 26/26,
GNU rgrep on 8/17, and Blood bgrep on 2/26.
The built-in recorded lower medians on 14/26,
7/17, and 1/26 respectively.

Kujo `rg` used 70% less elapsed time and 19.74 MiB less peak RSS for
10,000 fixed patterns than its own baseline. Its 2.30 ms median for
1,000 patterns beat Blood's 3.38 ms. Sparse file enumeration also edged
Blood's median, at 1.73 ms versus 1.81 ms. Blood still took 3.50 ms for
repository match output against Kujo's 9.12 ms.

Single-thread dense line counting took 8.10 ms for Kujo `rg`, up from
7.40 ms. The measured wall-time ranges were 7.92–8.49 ms and
7.30–7.71 ms. In the isolated Intel macOS diagnostic run, the candidate
median was 29.43 ms versus the prior 31.37 ms.

| Peak RSS (MiB) | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| repo-fn-output | 12.38 | 12.25 | 6.88 | 6.88 | 8.00 | 6.00 |
| repo-fn-line-count | 12.12 | 12.00 | 6.62 | 6.75 | 7.75 | 5.88 |
| tree-sparse-line-count | 10.38 | 9.75 | 5.00 | 4.75 | 6.38 | 4.75 |
| tree-dense-four-threads | 20.38 | 19.15 | 14.81 | 14.75 | 14.25 | 5.50 |
| fixed-pattern-file-10000 | 32.38 | 12.80 | 27.93 | 8.19 | 12.28 | 14.88 |

## Intel macOS pattern startup

The isolated release build used the same two-line input for each pattern
file. It verified the exact selected output before measuring 16 interleaved
trials after three warmups. Standard output went to the null device during
timing. These wall-clock medians include process startup.

| Fixed patterns | Prior engine (ms) | Candidate engine (ms) | ripgrep (ms) |
| ---: | ---: | ---: | ---: |
| 1 | 10.49 | 11.92 | 11.85 |
| 100 | 13.11 | 11.84 | 21.71 |
| 1000 | 24.34 | 13.36 | 28.63 |
| 10000 | 154.37 | 38.29 | 67.86 |

[Wall and CPU samples](evidence/literal-pattern-lists-intel-macos.json)

## Verification

The hosted matrix passed 1,055 differential checks across Linux x64 and
ARM64, macOS x64 and ARM64, and Windows x64, with five capability skips
and zero failures. The isolated Intel macOS
engine passed 49 unit tests and 211 differential cases with one capability
skip. ShipCheck passed 12 checks and reported
four warnings.
[CI run](https://github.com/kujolang/kujo/actions/runs/49055681158)

Run `python3 scripts/native_search_verify.py benchmark` with the release
builds and exact arguments recorded in the raw evidence to reproduce the
comparison.
[Raw Linux evidence](evidence/literal-record-search-linux.json) · [CI artifact](https://github.com/kujolang/kujo/actions/runs/49055681158/artifacts/16652506375) · [Previous comparison](dense-output-queue.md)
