# Dense literal counts and repository search

The follow-up profiles real repository searches and reduces ignore-rule compilation.
[Repository search and ignore-rule profiling](repository-ignore-profile.md)

## What changed

The release comparison uses `adefddc5611dff2c79107d67e5e6ecc0faefb1d6` as the baseline and
`c8cc09114fce69c7f59248cf891005a6785a0ea0` as the candidate. Both build the same Kujo search engine
for `kujo grep` and the optional standalone `rg`.

| Priority | Finding | Change |
| --- | --- | --- |
| P1 | Linux dense literal counting rose from 7.40 to 8.10 ms in the preceding round. | Count eligible single-literal records directly in each decoded chunk. Each hit advances to the next record, so repeat occurrences count once. |
| P1 | Repository scans decoded inputs even when an entire small regular file was already plain bytes. | On Unix, attempt to read ordinary discovered files of 8–64 KiB into the worker buffer with positional I/O. The direct path requires EOF confirmation and checks for BOM and NUL bytes. |

The counter retains incomplete records across chunks and reports the same
byte counts and binary offsets as the general scan. Inverted matches,
match limits and alternate record terminators use the general counter.
The positional probe requires automatic encoding and an unrestricted
CLI byte budget. It leaves the sequential file offset available for the streaming
decoder when the probe sees a BOM, binary data, growth, a short read with
additional data, or an I/O error. The independent review compared 15
commands covering these boundaries, different encodings and offsets.

## Same-runner benchmarks

Times are wall-clock medians in milliseconds.

The Linux runner exposed 4 logical CPUs on an
AMD EPYC 7763 64-Core Processor. It pinned ripgrep 16.0.0 and the Blood bgrep
0.1.7 release archive. GNU grep 3.7 ran recursively where it could
reproduce the workload. The harness validated output, diagnostics, and
status, then ran two warmups and 11 interleaved warm trials with regular
file stdout. Blood matched the reference on 26 of 26
workloads. GNU grep emits zero-count files, so the recursive count rows omit it.

| Workload | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 3.14 | 3.14 | 1.89 | 1.88 | 2.37 | 1.37 | 0.94 |
| large-literal | 5.66 | 5.69 | 4.03 | 4.15 | 4.77 | 3.22 | 5.21 |
| large-no-match | 5.41 | 5.49 | 4.01 | 3.95 | 4.71 | 3.41 | 7.29 |
| large-literals | 5.60 | 5.62 | 4.01 | 4.04 | 5.75 | 3.66 | 8.84 |
| large-regex | 6.00 | 5.98 | 4.35 | 4.43 | 5.05 | 3.84 | 2.87 |
| common-count-lines | 11.04 | 10.22 | 10.50 | 8.75 | 20.73 | 7.53 | 10.60 |
| common-output | 41.30 | 39.09 | 38.32 | 37.79 | 48.06 | 28.61 | 41.35 |
| common-prefixed-output | 81.07 | 75.29 | 70.02 | 88.23 | 105.25 | 72.37 | 88.13 |
| standard-input | 5.73 | 5.70 | 4.07 | 4.20 | 4.77 | 3.61 | 5.28 |
| tree-one-thread | 5.14 | 5.19 | 3.92 | 3.90 | 6.09 | 2.91 | 2.56 |
| tree-four-threads | 6.23 | 6.29 | 4.49 | 4.81 | 6.21 | 2.60 | — |
| tree-sparse-one-thread | 13.26 | 12.98 | 12.05 | 12.10 | 12.96 | 9.78 | 9.82 |
| tree-sparse-four-threads | 9.16 | 8.42 | 7.17 | 8.14 | 8.10 | 5.12 | — |
| tree-sparse-line-count | 9.76 | 9.76 | 7.55 | 7.57 | 8.23 | 5.22 | — |
| tree-sparse-file-list | 4.21 | 4.22 | 3.06 | 3.09 | 5.37 | 2.56 | — |
| tree-dense-one-thread | 31.88 | 32.74 | 30.67 | 30.18 | 39.35 | 25.31 | 43.05 |
| tree-dense-four-threads | 44.93 | 31.93 | 42.37 | 27.20 | 38.56 | 25.69 | — |
| repo-fn-output | 12.78 | 12.82 | 11.25 | 11.24 | 11.92 | 4.21 | 12.92 |
| repo-fn-file-list | 11.08 | 11.10 | 9.69 | 9.71 | 11.07 | 2.94 | 2.94 |
| repo-fn-line-count | 11.52 | 11.39 | 10.25 | 10.03 | 11.45 | 3.45 | — |
| kujo-source-tree | 12.56 | 11.77 | 11.01 | 10.30 | 9.38 | 3.88 | — |
| tree-compressed-gzip | 6.28 | 6.23 | 4.94 | 4.76 | 19.74 | 3.82 | — |
| tree-compressed-zstd | 5.61 | 5.44 | 4.10 | 4.19 | 28.79 | 2.57 | — |
| fixed-pattern-file-1000 | 4.45 | 4.45 | 3.15 | 3.12 | 8.58 | 5.41 | 1.84 |
| fixed-pattern-file-10000 | 14.86 | 14.88 | 13.39 | 13.48 | 24.32 | 15.50 | 9.31 |
| source-tree-file-list | 5.14 | 5.09 | 3.86 | 3.79 | 4.35 | 3.41 | 3.35 |

Selected changes in wall-clock medians

- `common-count-lines` went from 10.50 ms to 8.75 ms for Kujo `rg`.
- `repo-fn-output` went from 11.25 ms to 11.24 ms for Kujo `rg`.
- `repo-fn-line-count` went from 10.25 ms to 10.03 ms for Kujo `rg`.
- `repo-fn-file-list` went from 9.69 ms to 9.71 ms for Kujo `rg`.
- `tree-sparse-line-count` went from 7.55 ms to 7.57 ms for Kujo `rg`.
- `large-literal` went from 4.03 ms to 4.15 ms for Kujo `rg`.
- `tree-dense-four-threads` went from 42.37 ms to 27.20 ms for Kujo `rg`.
- `fixed-pattern-file-1000` went from 3.15 ms to 3.12 ms for Kujo `rg`.
- `fixed-pattern-file-10000` went from 13.39 ms to 13.48 ms for Kujo `rg`.

Kujo `rg` recorded lower medians than ripgrep on 24/26,
GNU rgrep on 8/17, and Blood bgrep on 2/26.
The built-in recorded lower medians on 13/26,
7/17, and 2/26 respectively.

Dense line counting cut the standalone median by 16.7% and the built-in
median by 7.5%. The repository `fn ` count improved by 2.1% in the
standalone. The single-thread Rust `TODO` count improved from 11.01 to
10.30 ms, or 6.4%. Blood still led the repository workloads. The standard
repository output and filename workloads moved by less than 0.2%.

The dense parallel output and explicit prefixed output samples had wide,
overlapping ranges. The dense parallel median fell from 42.37 to 27.20 ms
and the explicit prefixed output median rose from 70.02 to 88.23 ms.
A focused Intel macOS prefixed-output trial returned the same output and
measured 207.18 ms before and 205.74 ms after. The overlapping ranges leave the cause of the Linux movement uncertain.

| Peak RSS (MiB) | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| common-count-lines | 10.38 | 10.25 | 5.12 | 5.12 | 22.62 | 4.75 |
| repo-fn-output | 12.50 | 12.38 | 7.00 | 7.00 | 8.00 | 6.00 |
| repo-fn-line-count | 12.12 | 11.88 | 6.75 | 6.75 | 7.88 | 5.88 |
| tree-sparse-line-count | 10.00 | 9.88 | 4.75 | 4.75 | 6.25 | 4.75 |
| tree-dense-four-threads | 20.01 | 20.25 | 15.76 | 15.40 | 14.25 | 5.50 |

## Verification

The hosted matrix passed 1,055 differential checks across Linux x64 and
ARM64, macOS x64 and ARM64, and Windows x64, with five capability skips
and zero failures. The isolated Intel macOS
engine passed 51 unit tests and 211 differential cases with one capability
skip. ShipCheck passed 12 checks and reported
four warnings.
[CI run](https://github.com/kujolang/kujo/actions/runs/49059316900)

Run `python3 scripts/native_search_verify.py benchmark` with the release
builds and exact arguments recorded in the raw evidence to reproduce the
comparison.
[Raw Linux evidence](evidence/dense-count-repository-linux.json) · [CI artifact](https://github.com/kujolang/kujo/actions/runs/49059316900/artifacts/16653368379) · [Previous comparison](literal-record-search.md)
