# Read-ahead for large explicit counts

[CI run 49421398238](https://github.com/kujolang/kujo/actions/runs/49421398238) compared
`4d301d878ec3b72f0e4989cefc362b719cdb58e0` with `cdf711d8b36f5ba6936311a99ca99a8e8a384e47` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). The same 26 cases verified output
equivalence and used two warmups and 11 timed repetitions. The oracles
were pinned ripgrep 16.0.0 with PCRE2, Blood bgrep 0.1.7 and GNU rgrep on
17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 18/26 | 26/26 | 10/17 |
| New Kujo rg | 15/26 | 23/26 | 6/17 |
| Prior kujo grep | 3/26 | 24/26 | 10/17 |
| New kujo grep | 4/26 | 21/26 | 7/17 |

The large literal count used 74 positioned reads, down from 269. Its median wall time was 9.402 ms after and 3.591 ms before. Blood took 3.507 ms.

Blood led or tied on `large-literal`, `large-literals`, `large-regex`, `common-count-lines`, `common-prefixed-output`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `tree-dense-one-thread`, `kujo-source-tree`.

The wide-read trial lost three Blood wins on this runner. The default
reader was restored to the independently qualified sequential listing and
count implementation in `945ad7d0`.

## Read and compatibility boundaries

For eligible large explicit-file line counts, Kujo now fetches up to
256 KiB at a time while the scanner retains the original 64 KiB chunk
boundaries and the separate three-byte probe where applicable. The open
descriptor's size guides the read window. An actual zero-byte read still
determines EOF. If a large read fails, Kujo retries the regular 64 KiB
read at the same offset. Incomplete future chunks are reread when
requested so appended bytes can join them. Complete buffered chunks
reflect their earlier read time when a file is concurrently rewritten.
Matching-file listing retains its original first-read size even when its
thread-local buffer previously grew for a count. EOF batching stays
opt-in.

The append test simulates a stale size and verifies that a partial cached
tail is reread after an append. The listing test covers the enlarged
buffer, a separate append, and short, UTF-8 BOM and UTF-16 BOM inputs.

| Large literal count syscall trace | Prior Kujo rg | New Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| `pread64` | 269 | 74 | 4 |
| `pread64` and `read` | 274 | 79 | 74 |

## Median wall time of the verification replays in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 3.523 | 9.330 | 3.509 |
| tree-one-thread | 3.164 | 3.157 | 2.969 |
| tree-sparse-one-thread | 12.016 | 11.748 | 10.757 |
| tree-sparse-four-threads | 5.397 | 5.318 | 5.200 |
| tree-sparse-line-count | 5.547 | 5.565 | 5.298 |
| tree-dense-four-threads | 23.075 | 22.817 | 24.974 |
| repo-fn-output | 4.275 | 4.313 | 4.319 |
| repo-fn-file-list | 2.951 | 3.008 | 3.005 |
| source-tree-file-list | 3.626 | 3.617 | 3.546 |

## All workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.337 | 1.372 | 2.610 | 2.600 | 1.394 | 2.479 | 0.947 |
| large-literal | 3.591 | 9.402 | 5.078 | 10.898 | 3.507 | 5.206 | 5.584 |
| large-no-match | 3.381 | 3.362 | 4.787 | 4.851 | 3.698 | 5.051 | 7.621 |
| large-literals | 3.758 | 9.527 | 5.291 | 11.261 | 3.986 | 6.016 | 9.153 |
| large-regex | 3.995 | 9.753 | 5.481 | 11.269 | 4.166 | 5.580 | 3.154 |
| common-count-lines | 7.029 | 12.082 | 8.551 | 13.836 | 8.204 | 21.508 | 11.373 |
| common-output | 28.805 | 30.604 | 39.580 | 30.032 | 33.882 | 52.194 | 43.770 |
| common-prefixed-output | 52.717 | 90.334 | 91.762 | 71.519 | 70.508 | 129.202 | 101.967 |
| standard-input | 3.587 | 3.604 | 5.186 | 5.180 | 3.936 | 5.340 | 5.735 |
| tree-one-thread | 3.268 | 3.201 | 4.662 | 4.684 | 3.075 | 6.434 | 2.666 |
| tree-four-threads | 2.596 | 2.634 | 4.022 | 4.031 | 2.696 | 6.491 | — |
| tree-sparse-one-thread | 11.507 | 11.503 | 13.039 | 12.958 | 10.320 | 13.587 | 10.401 |
| tree-sparse-four-threads | 5.475 | 5.474 | 6.827 | 6.925 | 5.287 | 8.977 | — |
| tree-sparse-line-count | 5.563 | 5.574 | 7.008 | 6.947 | 5.324 | 8.958 | — |
| tree-sparse-file-list | 2.541 | 2.519 | 3.828 | 3.830 | 2.662 | 4.630 | — |
| tree-dense-one-thread | 25.628 | 41.943 | 28.733 | 27.358 | 31.037 | 44.972 | 40.147 |
| tree-dense-four-threads | 40.810 | 25.439 | 38.923 | 40.949 | 26.822 | 42.250 | — |
| repo-fn-output | 4.365 | 4.341 | 5.872 | 5.890 | 4.366 | 12.167 | 13.501 |
| repo-fn-file-list | 3.007 | 3.013 | 4.447 | 4.438 | 3.037 | 11.232 | 2.996 |
| repo-fn-line-count | 3.333 | 3.272 | 4.760 | 4.785 | 3.594 | 11.623 | — |
| kujo-source-tree | 4.045 | 4.035 | 5.474 | 5.408 | 3.987 | 9.644 | — |
| tree-compressed-gzip | 3.332 | 3.451 | 4.855 | 4.897 | 3.928 | 19.981 | — |
| tree-compressed-zstd | 2.597 | 2.610 | 4.071 | 4.075 | 2.649 | 28.518 | — |
| fixed-pattern-file-1000 | 1.959 | 1.936 | 3.317 | 3.329 | 5.789 | 8.923 | 1.886 |
| fixed-pattern-file-10000 | 5.758 | 5.830 | 7.234 | 7.216 | 16.154 | 24.723 | 9.939 |
| source-tree-file-list | 3.665 | 3.583 | 4.996 | 4.981 | 3.585 | 4.588 | 3.480 |

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | 232 | 1 | success |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

- [Raw 26-workload timings and host configuration](evidence/wide-count-read-ahead-linux.json)
- [Raw diagnostic timings and syscall traces](evidence/wide-count-read-ahead-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
