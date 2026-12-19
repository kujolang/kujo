# Dense parallel search output

The next benchmark covers scanner buffers and large fixed-pattern lists.
[Literal repository search performance](literal-record-search.md)

## Scope and baseline

This pass covers the recursive CLI output scheduler in `kujolang/kujo`
on `codex/native-search`. The before build uses
`ae4c626de4e972bf3afe71a5e22b7a92f5551293` and the candidate uses
`b1352d0f35a70108701d3f77d13b06a1a8152266`. Both binaries use the same locked Rust
1.96.0 release profile and feature set. The Linux x86-64 runner exposed
4 logical CPUs on an AMD EPYC 9V74 80-Core Processor.

| Priority | Finding | Evidence | Action |
| --- | --- | --- | --- |
| P1 | The queue reserved four of nine spool allocations for files waiting on stdout at four workers. | At four workers the cap was 1,864,135 bytes per file. The dense corpus emitted 1,988,894 bytes per file, so all eight files spilled. | Allow a single queued plain result. Four workers now have 2,796,202 bytes each within the same 16 MiB logical spool budget. |

A complete file still travels through the queue as one result. Larger
files use the temporary-file fallback. A reviewer checked the bounded
worker, queue and writer
ownership, and receiver teardown on output errors. Vector capacity,
small batches and I/O buffers add to the logical spool budget in RSS.

## Same-runner performance

All 23 workloads returned equivalent results with checksum-pinned
Blood bgrep 0.1.7 and ripgrep 16.0.0. GNU grep 3.7 ran in recursive mode
where it could reproduce the workload. After two warmups the harness
interleaved 11 measured runs per tool with stdout directed to a regular
file. The table reports wall-clock medians in milliseconds. Use the raw
samples for variance, exact commands and peak RSS.

| Workload | Prior `kujo grep` | `kujo grep` | Prior Kujo `rg` | Kujo `rg` | ripgrep | bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 2.88 | 2.91 | 1.66 | 1.70 | 2.11 | 1.25 | 0.81 |
| large-literal | 6.01 | 6.15 | 4.73 | 4.58 | 4.46 | 3.15 | 5.14 |
| large-no-match | 5.72 | 5.75 | 4.26 | 4.20 | 4.20 | 3.17 | 6.77 |
| large-literals | 5.85 | 5.88 | 4.62 | 4.62 | 5.21 | 3.45 | 7.96 |
| large-regex | 6.13 | 6.25 | 4.59 | 4.66 | 4.46 | 3.62 | 2.87 |
| common-count-lines | 10.35 | 10.32 | 8.89 | 8.86 | 15.68 | 7.25 | 8.92 |
| common-output | 91.98 | 91.95 | 89.97 | 90.67 | 97.21 | 81.96 | 90.88 |
| common-prefixed-output | 174.18 | 177.36 | 175.78 | 175.83 | 199.59 | 162.02 | 189.95 |
| standard-input | 6.24 | 6.19 | 4.60 | 4.56 | 4.76 | 3.60 | 5.13 |
| tree-one-thread | 5.02 | 4.97 | 3.58 | 3.59 | 5.65 | 2.71 | 2.36 |
| tree-four-threads | 5.97 | 6.91 | 4.72 | 4.64 | 5.85 | 2.38 | — |
| tree-sparse-one-thread | 12.73 | 12.67 | 11.21 | 11.20 | 12.13 | 9.20 | 9.43 |
| tree-sparse-four-threads | 7.95 | 7.87 | 7.34 | 7.34 | 7.54 | 4.57 | — |
| tree-sparse-file-list | 3.83 | 3.80 | 2.64 | 2.66 | 4.03 | 2.23 | — |
| tree-dense-one-thread | 79.24 | 79.27 | 77.93 | 78.56 | 85.88 | 72.05 | 82.74 |
| tree-dense-four-threads | 79.68 | 75.81 | 79.26 | 74.95 | 74.74 | 74.00 | — |
| repo-fn-output | 11.25 | 11.44 | 9.86 | 10.06 | 9.96 | 3.52 | 11.62 |
| repo-fn-file-list | 9.65 | 9.80 | 8.27 | 8.39 | 9.47 | 2.56 | 2.63 |
| repo-fn-line-count | 10.32 | 10.45 | 9.09 | 9.02 | 9.71 | 2.97 | — |
| kujo-source-tree | 9.49 | 9.55 | 8.11 | 8.16 | 8.36 | 3.45 | — |
| tree-compressed-gzip | 5.79 | 5.78 | 4.21 | 4.17 | 17.48 | 3.45 | — |
| tree-compressed-zstd | 4.99 | 4.96 | 3.61 | 3.59 | 24.03 | 2.33 | — |
| source-tree-file-list | 5.13 | 5.08 | 3.79 | 3.86 | 3.99 | 3.14 | 3.12 |

Dense four-thread output used 4.9% less elapsed time
with `kujo grep` and 5.4% less elapsed time
with Kujo's standalone `rg`. The standalone posted lower medians than
ripgrep on 18/23 workloads, GNU rgrep on
9/15, and Blood bgrep on 0/23.
The built-in posted lower medians on 8/23,
5/15, and 0/23 respectively.
For dense output, the standalone median came within 1.3% of Blood.
The measurement ranges overlapped. On the source tree, Blood's
`fn ` search took 3.52 ms against
10.06 ms for Kujo's standalone.

| Dense four-thread peak RSS | Prior `kujo grep` | `kujo grep` | Prior Kujo `rg` | Kujo `rg` | ripgrep | bgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| tree-dense-four-threads | 17.75 | 21.11 | 12.62 | 15.02 | 14.25 | 5.50 |

## Verification

The qualification workflow completed 1,050 differential checks with
five capability skips and zero failures across Linux x64, Linux ARM64,
macOS x64, macOS ARM64 and Windows x64.
It ran the search CLI and API contract suites, compared both search
entry points to pinned ripgrep, and ran the release benchmark.
[Qualification run](https://github.com/kujolang/kujo/actions/runs/49031509463)

On Intel macOS the isolated release engine passed 210 differential
cases with one capability skip. The medium-output probe emitted the same
128,000 records and 15,911,152 bytes as pinned ripgrep. With `TMPDIR`
pointing to an absent directory, the prior binary exited 2 with no
output. The candidate emitted all records and exited 0. This directly
exercises whether the medium-sized files need temporary spools. ShipCheck
passed its gate with 12 checks passing and four warnings.

Use the pinned workflow to reproduce the builds. The harness is
`python3 scripts/native_search_verify.py benchmark`, with full arguments
and raw samples in the evidence file.
[Previous benchmark methodology](bgrep-head-to-head.md) · [Raw Linux evidence](evidence/dense-output-queue-linux.json) · [Linux CI artifact](https://github.com/kujolang/kujo/actions/runs/49031509463/artifacts/16642131578)
