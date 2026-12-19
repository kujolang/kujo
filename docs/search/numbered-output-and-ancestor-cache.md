# Numbered output and single-root walks

[CI run 49297656005](https://github.com/kujolang/kujo/actions/runs/49297656005)
compared optimized Kujo `59e333caba4c56d5304212c274068439fcfd14c3` with `4ba2268226b2f359057fc63ab21d019ecebdc494` on one Linux x64 runner (AMD EPYC 9V74 80-Core Processor).
The suite used the same 26 workloads, two warmups, 11 repetitions, and output
equivalence checks before timing. It compared Blood bgrep 0.1.7, ripgrep 16.0.0
at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 17/26 | 26/26 | 11/17 |
| Kujo rg | 18/26 | 26/26 | 11/17 |
| kujo grep | 3/26 | 22/26 | 10/17 |

Kujo rg gained `tree-dense-four-threads`, `repo-fn-output` against Blood and lost `common-prefixed-output`.
Blood remains ahead or tied on `common-prefixed-output`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `repo-fn-file-list`, `kujo-source-tree`, `source-tree-file-list`.

## Changes

- Plain numbered output dispatches only selected records and takes the
  match count from the scanner. A regression test covers selected line
  numbers and custom separators across an oversized CRLF record.
- Ordinary Unix file-only literal searches use the concrete positional reader.
  BOMs, short probes and unsupported encodings retain decoding. File
  descriptors still require regular-file validation.
- Serial and parallel single-root walks build the same ancestor matcher
  chain without the multi-root cache. Independent review checked shared
  caching for multi-root walks and incremental matchers.

The inline-leaf scheduling prototype was dropped because it can serialize
large files in a nested directory.

## Linux wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.460 | 1.470 | 2.774 | 1.537 | 2.626 | 1.016 |
| large-literal | 3.571 | 3.448 | 5.445 | 3.605 | 5.289 | 6.067 |
| large-no-match | 3.288 | 3.291 | 4.862 | 3.636 | 5.077 | 8.252 |
| large-literals | 3.818 | 3.739 | 5.487 | 3.918 | 6.272 | 9.799 |
| large-regex | 3.868 | 3.904 | 5.613 | 4.042 | 5.385 | 3.170 |
| common-count-lines | 7.070 | 7.091 | 8.920 | 8.606 | 19.765 | 10.805 |
| common-output | 29.751 | 28.808 | 30.936 | 31.303 | 57.826 | 43.739 |
| common-prefixed-output | 58.397 | 85.098 | 71.672 | 67.780 | 132.653 | 92.175 |
| standard-input | 3.545 | 3.504 | 5.228 | 4.056 | 5.275 | 6.035 |
| tree-one-thread | 3.524 | 3.530 | 5.062 | 3.277 | 6.935 | 2.912 |
| tree-four-threads | 2.762 | 2.709 | 4.236 | 2.767 | 6.641 | — |
| tree-sparse-one-thread | 12.812 | 12.776 | 14.517 | 11.448 | 15.096 | 11.691 |
| tree-sparse-four-threads | 5.742 | 5.738 | 7.261 | 5.537 | 8.887 | — |
| tree-sparse-line-count | 5.885 | 5.887 | 7.401 | 5.551 | 9.449 | — |
| tree-sparse-file-list | 2.625 | 2.587 | 3.993 | 2.723 | 4.605 | — |
| tree-dense-one-thread | 24.995 | 24.334 | 28.752 | 26.211 | 60.123 | 41.194 |
| tree-dense-four-threads | 41.472 | 24.349 | 42.905 | 26.558 | 43.929 | — |
| repo-fn-output | 4.405 | 4.330 | 6.021 | 4.352 | 12.594 | 14.978 |
| repo-fn-file-list | 3.138 | 3.130 | 4.655 | 3.073 | 11.771 | 3.293 |
| repo-fn-line-count | 3.474 | 3.452 | 5.124 | 3.652 | 12.418 | — |
| kujo-source-tree | 4.466 | 4.440 | 6.078 | 4.275 | 10.443 | — |
| tree-compressed-gzip | 3.298 | 3.469 | 5.065 | 4.243 | 21.258 | — |
| tree-compressed-zstd | 2.723 | 2.767 | 4.342 | 2.844 | 29.398 | — |
| fixed-pattern-file-1000 | 2.102 | 2.081 | 3.622 | 6.113 | 9.965 | 2.071 |
| fixed-pattern-file-10000 | 5.922 | 5.895 | 7.495 | 15.950 | 26.664 | 10.610 |
| source-tree-file-list | 3.853 | 3.880 | 5.375 | 3.848 | 4.877 | 3.844 |

## Selected Linux CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| tree-one-thread | 3.382 | 3.389 | 3.133 |
| tree-sparse-one-thread | 12.637 | 12.610 | 11.237 |
| tree-dense-one-thread | 24.533 | 24.069 | 25.946 |
| tree-dense-four-threads | 37.206 | 36.916 | 26.256 |
| repo-fn-file-list | 5.298 | 5.318 | 4.965 |
| kujo-source-tree | 4.306 | 4.290 | 4.122 |

The four-worker dense tree gained a wall-clock win on this runner. Its
candidate and baseline wall ranges overlapped, and CPU time fell by
0.290 ms.
Kujo still used more CPU than Blood for that workload. Repository match
output edged ahead in the main suite and tied in the separate profiling run.

[Raw Linux samples, hardware, CPU time, and peak RSS](evidence/numbered-output-and-ancestor-cache-linux.json)

Reproduce with the locked release builds and the unchanged
[qualification workflow](../../.github/workflows/native-search-qualification.yml).

## Prefixed-output controls in milliseconds

The main suite's prefixed-output wall median increased from
58.397 ms to 85.098 ms.
Its CPU median changed from 54.355 ms to
55.296 ms. Main-suite wall-clock ranges overlapped. A separate control on the same host compared three
stdout sinks after checking identical output.

| Stdout sink | Prior Kujo rg wall | Kujo rg wall | Blood wall |
| --- | ---: | ---: | ---: |
| discard | 14.807 | 14.347 | 18.258 |
| regular | 53.495 | 53.413 | 91.936 |
| tmpfs | 34.470 | 34.412 | 38.156 |

[Raw stdout sink measurements](evidence/numbered-output-and-ancestor-cache-stdout-control.json)

## Repository profiling controls in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 2.934 | 2.917 | 2.906 |
| filenames-single | 3.614 | 3.558 | 3.331 |
| filenames-no-ignore | 2.476 | 2.493 | 2.699 |
| output | 3.873 | 3.804 | 3.804 |
| output-single | 5.230 | 5.225 | 4.981 |
| output-no-ignore | 3.463 | 3.455 | 3.721 |

The profile reran result-equivalent real repository cases after the main
benchmark. The raw syscall summaries record the descriptor validation cost
for matching-file listings. Timing under tracing is excluded from the medians.
[Paired controls and syscall counts](evidence/numbered-output-and-ancestor-cache-repo-profile.json)

## Scoped Intel Mac controls in milliseconds

The scoped release binary exercised the same search modules. Each row used
five warmups and 31 interleaved pairs on the same host, verified equivalent
exit status and records, and redirected stdout to the named sink. The
regular-file trials were sensitive to storage and background activity.

| Workload and sink | Prior wall | Prior CPU | Candidate wall | Candidate CPU |
| --- | ---: | ---: | ---: | ---: |
| dense-serial:discard | 15.452 | 13.702 | 15.149 | 13.498 |
| dense-serial:file | 41.110 | 28.626 | 41.863 | 29.646 |
| dense-parallel:discard | 37.758 | 72.155 | 39.881 | 75.190 |
| dense-parallel:file | 70.562 | 86.581 | 67.748 | 85.812 |
| mixed:discard | 16.667 | 14.741 | 16.422 | 14.607 |
| mixed:file | 37.290 | 26.103 | 38.362 | 26.369 |
| sparse:discard | 35.581 | 34.125 | 35.526 | 33.969 |
| repo-list:discard | 7.925 | 17.727 | 7.937 | 17.684 |
| repo-type-count:discard | 13.641 | 11.990 | 13.533 | 11.813 |

[Raw paired Mac samples](evidence/numbered-output-and-ancestor-cache-macos.json)

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 233 | 0 | success |
| linux-x64 | 233 | 0 | success |
| macos-arm64 | 231 | 1 | success |
| macos-x64 | 231 | 1 | success |
| windows-x64 | 227 | 3 | success |

Command and native API contracts passed on all five platform jobs.
The scoped Intel Mac suite passed 64 tests, the vendored ignore suite
passed 233 unit, integration and documentation tests, and 189 extra
pinned-oracle comparisons passed. Shipcheck's Kujo gate passed with 12/16
checks and 4 advisory warnings. The warnings concern discovering
lint and format commands, a Kennel manifest, and a Kujo entry point.

Additional binary boundary testing reproduced a pre-existing difference at
NUL offsets 65,536–65,538. Pinned ripgrep prints an earlier complete recursive
match and exits 0. Both Kujo revisions suppress the match and exit 1.
At offsets 65,539–65,540 both print the match, and Kujo omits ripgrep's
binary warning. The [boundary evidence](evidence/numbered-output-and-ancestor-cache-binary-boundary.json)
preserves exact stdout, stderr, and exit status.

RunLedger receipt
`2026-12-14-gpt-6-qualify-numbered-output-and-single-root-file-search-001`.
