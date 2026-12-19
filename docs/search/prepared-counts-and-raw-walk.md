# Prepared recursive counts and borrowed Linux traversal

[CI run 49428684024](https://github.com/kujolang/kujo/actions/runs/49428684024) compared
optimized `4961327a56d8d38dcb677b8e0438da9b6201b6b5` with `b6317af9fbcc130e83007f3290f5e65899d843bf` on one Linux x64 runner
(Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz). The 26 workloads used two warmups and 11
timed samples after comparing output, stderr, and status. Blood bgrep
0.1.7 and ripgrep 16.0.0 at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2 ran all 26 workloads.
GNU rgrep ran 17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 19/26 | 26/26 | 11/17 |
| New Kujo rg | 21/26 | 25/26 | 12/17 |
| Prior kujo grep | 6/26 | 23/26 | 10/17 |
| New kujo grep | 5/26 | 23/26 | 10/17 |

Blood still led or tied on `tree-sparse-one-thread`, `tree-dense-one-thread`, `tree-dense-four-threads`, `repo-fn-output`, `kujo-source-tree`.

The stock baseline also scored 17/26 versus Blood on
[an independent run](https://github.com/kujolang/kujo/actions/runs/49425878494).
Use the same-runner prior and new columns above for the change in this round.

## Prepared counts

Eligible recursive short-literal line counts prepare their scan options
once and use the shared scalar scanner. The scanner still validates the
opened descriptor, honors cancellation, probes for a BOM, and reads to
true EOF. The count formatter remains shared. The pinned oracle fixtures
cover counted UTF-16 text, zero-count output, implicit binary inputs, and
the explicit text override. Skipped binary files still complete input
cleanup and contribute to the files-searched statistic.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| tree-sparse-line-count | 3.320 | 3.195 | 3.255 |
| tree-sparse-one-thread | 5.103 | 5.068 | 4.872 |
| repo-fn-file-list | 2.179 | 2.129 | 2.147 |
| repo-fn-output | 3.244 | 3.180 | 3.164 |
| common-prefixed-output | 60.247 | 92.748 | 92.772 |

## Linux traversal experiment

The opt-in `KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=1` switch admits a bounded
serial walk with no ignore rules or selection filters. It borrows Linux
directory-entry names into a reusable pathname. The ordinary reader
still opens the full pathname and validates the resulting descriptor.
The same executable was timed with the switch off and on. The serial
sparse path is the eligible case in the unchanged 26-workload suite.
The parallel and ignore-aware cases use the ordinary walker.

| Build | Default ms | Borrowed directory entries ms |
| --- | ---: | ---: |
| Kujo rg | 4.756 | 4.445 |
| kujo grep | 5.750 | 5.430 |

The opt-in reduced the serial sparse Kujo rg median by 6.5%, from
4.756 to 4.445 ms. Blood took 4.573 ms in that separate comparison.
The raw walker remains opt-in while deeper traversal, directory changes
during enumeration, and error behavior are evaluated. Independent review
found no blocker in the default count path and recommended retaining that
experimental scope.

Paired bootstrap intervals below use 10,000 resamples of the 11 timing
rounds. Values are candidate median divided by the comparison median.

| Workload | Comparison | 2.5th percentile | 97.5th percentile |
| --- | --- | ---: | ---: |
| Sparse line count | Prior Kujo rg | 0.952 | 0.988 |
| Real repo matching-file list | Prior Kujo rg | 0.936 | 0.993 |
| Real repo match output | Blood | 0.954 | 1.015 |
| Serial sparse listing, opt-in | Same binary, default | 0.899 | 0.952 |
| Serial sparse listing, opt-in | Blood | 0.954 | 1.010 |

The parallel dense-output follow-up showed the largest remaining process
CPU gap, at 26.599 ms versus Blood's 17.209 ms. Wall time varied with the
sink. Kujo took 31.876 ms to a regular file, 10.495 ms to tmpfs, and
5.110 ms in discard trials. Blood took 33.481, 13.442, and 7.827 ms,
respectively. The 39.814 versus 26.193 ms qualification result remained
a loss. The real-repo match-output gap was 0.016 ms and the interval
spanned parity. The default reader still checks true EOF. The profile
shows where those reads occur and keeps their cost separate from formatting.

## Targeted process profiles

The profile drives the prior and current optimized executables and Blood
against verified equivalent output. CPU medians are in milliseconds.
The syscall counts come from separate traced runs.

| Workload | Prior Kujo CPU | New Kujo CPU | Blood CPU |
| --- | ---: | ---: | ---: |
| large-literal | 2.726 | 2.716 | 2.605 |
| common-prefixed-output | 33.551 | 34.542 | 39.788 |
| tree-one-thread | 1.666 | 1.626 | 1.593 |
| tree-sparse-one-thread | 4.916 | 4.761 | 4.632 |
| tree-sparse-four-threads | 8.809 | 8.839 | 8.584 |
| tree-sparse-line-count | 8.926 | 8.853 | 8.479 |
| tree-dense-four-threads | 26.261 | 26.599 | 17.209 |
| repo-fn-file-list | 3.538 | 3.432 | 3.340 |
| kujo-source-tree | 2.537 | 2.500 | 2.430 |
| source-tree-file-list | 2.236 | 2.244 | 2.322 |

| Workload | Syscall | Prior Kujo rg | New Kujo rg | Blood |
| --- | --- | ---: | ---: | ---: |
| tree-sparse-one-thread | openat | 1349 | 1349 | 1411 |
| tree-sparse-one-thread | fstat | 1280 | 1280 | 0 |
| tree-sparse-one-thread | newfstatat | 69 | 69 | 5 |
| tree-sparse-one-thread | read | 2533 | 2533 | 2530 |
| tree-sparse-one-thread | pread64 | 4 | 4 | 4 |
| tree-sparse-one-thread | getdents64 | 130 | 130 | 130 |
| tree-sparse-line-count | openat | 1349 | 1349 | 1348 |
| tree-sparse-line-count | fstat | 1280 | 1280 | 0 |
| tree-sparse-line-count | newfstatat | 69 | 69 | 1285 |
| tree-sparse-line-count | read | 5 | 2565 | 1282 |
| tree-sparse-line-count | pread64 | 2564 | 4 | 4 |
| tree-sparse-line-count | getdents64 | 130 | 130 | 130 |
| repo-fn-file-list | openat | 188 | 188 | 194 |
| repo-fn-file-list | fstat | 161 | 161 | 0 |
| repo-fn-file-list | newfstatat | 18 | 18 | 8 |
| repo-fn-file-list | read | 183 | 183 | 173 |
| repo-fn-file-list | pread64 | 4 | 4 | 4 |
| repo-fn-file-list | getdents64 | 28 | 28 | 28 |
| source-tree-file-list | openat | 178 | 178 | 190 |
| source-tree-file-list | fstat | 160 | 160 | 0 |
| source-tree-file-list | newfstatat | 18 | 18 | 5 |
| source-tree-file-list | read | 371 | 371 | 368 |
| source-tree-file-list | pread64 | 4 | 4 | 4 |
| source-tree-file-list | getdents64 | 28 | 28 | 28 |

The serial real-repository match-output trace separates payload reads from
zero-byte EOF reads. Both tools produced the same records.

| Build phase | Tool | Payload reads | EOF reads | End seeks |
| --- | --- | ---: | ---: | ---: |
| prior | kujo-rg | 222 | 161 | 0 |
| prior | bgrep | 192 | 4 | 0 |
| current | kujo-rg | 222 | 161 | 0 |
| current | bgrep | 192 | 4 | 0 |

A separate dense prefixed-output replay timed the same checked output on
each destination. Values are median wall milliseconds.

| Destination | Prior Kujo rg | New Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| regular | 88.672 | 95.695 | 90.335 |
| tmpfs | 24.040 | 24.755 | 29.825 |
| discard | 12.675 | 13.459 | 18.087 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.953 | 0.948 | 1.826 | 1.818 | 0.978 | 1.908 | 0.645 |
| large-literal | 3.072 | 3.062 | 4.174 | 4.256 | 3.104 | 4.076 | 5.544 |
| large-no-match | 3.520 | 3.362 | 4.401 | 4.474 | 3.762 | 4.500 | 8.412 |
| large-literals | 3.790 | 3.547 | 4.786 | 4.950 | 3.866 | 5.929 | 9.195 |
| large-regex | 3.892 | 3.770 | 5.124 | 4.956 | 4.022 | 4.770 | 3.047 |
| common-count-lines | 6.467 | 6.521 | 7.657 | 7.563 | 9.116 | 18.364 | 10.896 |
| common-output | 20.701 | 36.823 | 38.417 | 29.874 | 40.050 | 53.719 | 55.959 |
| common-prefixed-output | 60.247 | 92.748 | 90.662 | 69.899 | 92.772 | 124.556 | 100.220 |
| standard-input | 3.088 | 2.979 | 4.333 | 4.341 | 3.598 | 4.787 | 5.716 |
| tree-one-thread | 1.940 | 1.880 | 3.177 | 3.048 | 1.888 | 3.843 | 1.521 |
| tree-four-threads | 1.886 | 1.814 | 2.989 | 2.916 | 1.944 | 5.041 | — |
| tree-sparse-one-thread | 5.103 | 5.068 | 6.359 | 6.236 | 4.872 | 6.718 | 4.435 |
| tree-sparse-four-threads | 3.369 | 3.298 | 4.526 | 4.398 | 3.451 | 6.606 | — |
| tree-sparse-line-count | 3.320 | 3.195 | 4.290 | 4.216 | 3.255 | 6.028 | — |
| tree-sparse-file-list | 1.903 | 1.822 | 2.811 | 2.948 | 1.992 | 3.842 | — |
| tree-dense-one-thread | 27.066 | 44.607 | 20.696 | 33.575 | 31.483 | 43.076 | 57.504 |
| tree-dense-four-threads | 41.540 | 39.814 | 45.324 | 45.986 | 26.193 | 50.978 | — |
| repo-fn-output | 3.244 | 3.180 | 4.204 | 4.238 | 3.164 | 9.656 | 12.956 |
| repo-fn-file-list | 2.179 | 2.129 | 3.242 | 3.204 | 2.147 | 8.747 | 1.994 |
| repo-fn-line-count | 2.448 | 2.370 | 3.519 | 3.444 | 2.600 | 9.077 | — |
| kujo-source-tree | 2.837 | 2.739 | 3.901 | 3.839 | 2.724 | 7.644 | — |
| tree-compressed-gzip | 2.439 | 2.369 | 3.498 | 3.624 | 3.120 | 14.277 | — |
| tree-compressed-zstd | 1.836 | 1.793 | 2.972 | 2.902 | 1.934 | 19.559 | — |
| fixed-pattern-file-1000 | 1.396 | 1.338 | 2.447 | 2.344 | 4.183 | 6.803 | 1.360 |
| fixed-pattern-file-10000 | 4.353 | 4.254 | 5.345 | 5.412 | 12.018 | 19.604 | 8.011 |
| source-tree-file-list | 2.380 | 2.325 | 3.459 | 3.480 | 2.400 | 3.168 | 2.391 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 236 | 0 | 0 | success |
| linux-x64 | 236 | 0 | 0 | success |
| macos-arm64 | 234 | 0 | 1 | success |
| macos-x64 | 234 | 0 | 1 | success |
| windows-x64 | 230 | 0 | 3 | success |

The raw-walk differential run passed 236 cases with
0 capability skips. Shipcheck passed 16 checks.
RunLedger receipt `2026-12-15-gpt-6-qualify-prepared-literal-counts-and-borrowed-linux-traversal-001`.

- [Raw standard benchmark timing and memory data](evidence/prepared-counts-and-raw-walk-linux.json)
- [Raw same-binary experiment and output-checked profiles](evidence/prepared-counts-and-raw-walk-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
