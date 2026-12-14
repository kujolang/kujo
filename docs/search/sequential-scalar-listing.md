# Sequential scalar file listing

[CI run 49416232667](https://github.com/kujolang/kujo/actions/runs/49416232667) compared
optimized `945ad7d0ccb3b463603a7c7b72175ff95b0abaab` with scalar baseline `cdf711d8b36f5ba6936311a99ca99a8e8a384e47` on one Linux x64
runner (AMD EPYC 7763 64-Core Processor). All 26 cases verified equivalent
output, with two warmups and 11 timed samples. The references were Blood
bgrep 0.1.7, ripgrep 16.0.0 at `669cb4c755db20b26c3af3d923c042ae224c7496`
with PCRE2, and GNU rgrep on 17 comparable cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 19/26 | 26/26 | 10/17 |
| New Kujo rg | 19/26 | 26/26 | 10/17 |
| Prior kujo grep | 5/26 | 23/26 | 10/17 |
| New kujo grep | 5/26 | 23/26 | 10/17 |

- `tree-sparse-one-thread` ran in 11.836 ms before and 11.440 ms after (Blood 10.267 ms).
- `source-tree-file-list` ran in 3.957 ms before and 3.893 ms after (Blood 3.907 ms).
- `repo-fn-file-list` ran in 3.267 ms before and 3.331 ms after (Blood 3.339 ms).
- `large-literal` ran in 3.838 ms before and 3.837 ms after (Blood 3.729 ms).

Blood still led or tied on `large-literal`, `common-prefixed-output`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `kujo-source-tree`.

## Reader and count changes

The Unix single-literal matching-file path reads sequentially from a
fresh, validated regular-file descriptor. It retains the original first
probe boundary and waits for an actual zero-byte read. A BOM or short prefix
returns to the decoder at byte zero, replaying the prefix on nonseekable
inputs. The fallback still checks cancellation. The new test verifies that
append bytes arrive after the first short read and that short, UTF-8 BOM,
and UTF-16 BOM inputs decode correctly. EOF batching remains opt-in.

When the existing count prefilter proves a complete-record chunk has no
required literal byte, counting can advance without processing that chunk
again. Fixed-width literal comparison also applies to repeated hits in the
line-count scanner.

Paired bootstrap intervals use 10,000 resamples of the 11 timing rounds
and compare the candidate median divided by the baseline median.

| Workload | Ratio 2.5th percentile | Ratio 97.5th percentile |
| --- | ---: | ---: |
| tree-sparse-one-thread | 0.846 | 0.994 |
| source-tree-file-list | 0.907 | 1.038 |
| repo-fn-file-list | 0.965 | 1.046 |
| large-literal | 0.953 | 1.045 |

## Eight prior scalar losses and dense control

Wall and process CPU medians below come from output-checked replays.
Syscall counts come from separate traces.

| Workload | Prior wall ms | New wall ms | Blood wall ms | Prior CPU ms | New CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| large-literal | 4.536 | 4.540 | 4.441 | 4.344 | 4.333 | 4.250 |
| tree-one-thread | 3.258 | 3.178 | 3.021 | 3.084 | 3.006 | 2.852 |
| tree-sparse-one-thread | 11.653 | 11.604 | 10.588 | 11.444 | 11.325 | 10.372 |
| tree-sparse-four-threads | 5.502 | 5.538 | 5.364 | 16.147 | 16.235 | 14.890 |
| tree-sparse-line-count | 5.607 | 5.573 | 5.415 | 16.748 | 16.720 | 15.148 |
| tree-dense-four-threads | 25.140 | 24.892 | 27.028 | 36.388 | 36.519 | 25.822 |
| repo-fn-output | 4.433 | 4.485 | 4.596 | 8.870 | 8.913 | 8.449 |
| repo-fn-file-list | 3.122 | 3.151 | 3.108 | 5.261 | 5.374 | 5.027 |
| source-tree-file-list | 3.860 | 3.786 | 3.704 | 3.673 | 3.598 | 3.564 |

| Workload | Syscall | Prior Kujo rg | New Kujo rg | Blood |
| --- | --- | ---: | ---: | ---: |
| tree-sparse-one-thread | openat | 1349 | 1349 | 1411 |
| tree-sparse-one-thread | pread64 | 2532 | 4 | 4 |
| tree-sparse-one-thread | read | 5 | 2533 | 2530 |
| tree-sparse-one-thread | fstat | 1280 | 1280 | 0 |
| tree-sparse-one-thread | getdents64 | 130 | 130 | 130 |
| source-tree-file-list | openat | 177 | 177 | 189 |
| source-tree-file-list | pread64 | 368 | 4 | 4 |
| source-tree-file-list | read | 5 | 369 | 366 |
| source-tree-file-list | fstat | 159 | 159 | 0 |
| source-tree-file-list | getdents64 | 28 | 28 | 28 |
| repo-fn-file-list | openat | 187 | 187 | 193 |
| repo-fn-file-list | pread64 | 169 | 4 | 4 |
| repo-fn-file-list | read | 17 | 182 | 172 |
| repo-fn-file-list | fstat | 160 | 160 | 0 |
| repo-fn-file-list | getdents64 | 28 | 28 | 28 |
| large-literal | openat | 5 | 5 | 4 |
| large-literal | pread64 | 269 | 269 | 4 |
| large-literal | read | 5 | 5 | 70 |
| large-literal | fstat | 1 | 1 | 0 |
| large-literal | getdents64 | 0 | 0 | 0 |

## Linux descriptor-relative control

A separate Linux x86-64 VM control opened 1,280 files on tmpfs, validated
each opened descriptor with `fstat`, and checked all 1,248 true EOF probes
and all 32 matches. It ran 59 randomized interleaved trials per mode after
five warmups. The directory-relative variant used the enumeration's live
directory descriptor. The control measured pathname and read mechanics
without Kujo output formatting or ignore matching.

| Mode | Wall median ms | CPU median ms |
| --- | ---: | ---: |
| pathname-pread | 15.998 | 15.849 |
| pathname-read | 16.442 | 16.354 |
| dirfd-pread | 15.708 | 15.282 |
| dirfd-read | 14.092 | 14.086 |

Sequential reads with full pathnames did not beat positioned reads in
this control. The combination of sequential reads and directory-relative
opening had the lowest median. The engine still opens the original
pathname. Reusing the enumeration descriptor requires defining which file
is searched when a parent directory is renamed or replaced during a walk.

Reproduce on Linux after compiling
[the control](../../scripts/native_search_path_probe.c):

```sh
build=$(mktemp -d)
work=$(mktemp -d /dev/shm/kujo-path.XXXXXX)
cc -O2 -Wall -Wextra -Werror scripts/native_search_path_probe.c -o "$build/probe"
python3 scripts/native_search_path_probe.py "$build/probe" "$work"
```

## All workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.378 | 1.390 | 2.762 | 2.731 | 1.432 | 2.588 | 0.956 |
| large-literal | 3.838 | 3.837 | 5.354 | 5.324 | 3.729 | 5.596 | 5.866 |
| large-no-match | 3.727 | 3.579 | 5.113 | 5.165 | 4.005 | 5.414 | 7.862 |
| large-literals | 4.070 | 3.858 | 5.596 | 5.582 | 4.147 | 6.300 | 9.376 |
| large-regex | 4.066 | 4.145 | 5.769 | 5.735 | 4.277 | 5.642 | 3.291 |
| common-count-lines | 7.267 | 6.556 | 9.083 | 8.020 | 8.496 | 22.066 | 11.588 |
| common-output | 29.553 | 29.918 | 31.520 | 31.560 | 32.777 | 51.272 | 49.262 |
| common-prefixed-output | 59.887 | 89.151 | 65.322 | 87.802 | 69.763 | 131.015 | 103.911 |
| standard-input | 3.674 | 3.672 | 5.342 | 5.255 | 4.042 | 5.368 | 5.773 |
| tree-one-thread | 3.245 | 3.227 | 4.685 | 4.685 | 3.031 | 6.458 | 2.676 |
| tree-four-threads | 2.668 | 2.669 | 4.128 | 4.121 | 2.746 | 6.290 | — |
| tree-sparse-one-thread | 11.836 | 11.440 | 13.061 | 13.119 | 10.267 | 13.638 | 10.583 |
| tree-sparse-four-threads | 5.432 | 5.429 | 6.893 | 6.915 | 5.226 | 9.071 | — |
| tree-sparse-line-count | 5.544 | 5.550 | 7.028 | 7.003 | 5.289 | 9.045 | — |
| tree-sparse-file-list | 2.623 | 2.597 | 4.019 | 4.114 | 2.730 | 4.681 | — |
| tree-dense-one-thread | 26.181 | 26.395 | 29.630 | 29.044 | 28.467 | 45.162 | 41.621 |
| tree-dense-four-threads | 27.324 | 37.089 | 29.427 | 28.505 | 40.586 | 40.299 | — |
| repo-fn-output | 4.497 | 4.573 | 6.296 | 6.285 | 4.721 | 12.515 | 13.789 |
| repo-fn-file-list | 3.267 | 3.331 | 4.963 | 4.954 | 3.339 | 11.769 | 3.235 |
| repo-fn-line-count | 3.600 | 3.568 | 5.198 | 5.216 | 3.870 | 12.057 | — |
| kujo-source-tree | 4.734 | 4.758 | 6.392 | 6.394 | 4.645 | 10.625 | — |
| tree-compressed-gzip | 3.508 | 3.559 | 5.211 | 5.528 | 4.117 | 20.657 | — |
| tree-compressed-zstd | 2.737 | 2.762 | 4.382 | 4.350 | 2.798 | 30.600 | — |
| fixed-pattern-file-1000 | 1.990 | 2.036 | 3.554 | 3.591 | 5.927 | 9.367 | 1.963 |
| fixed-pattern-file-10000 | 5.876 | 5.915 | 7.502 | 7.511 | 16.779 | 25.788 | 10.420 |
| source-tree-file-list | 3.957 | 3.893 | 5.627 | 5.546 | 3.907 | 4.979 | 3.707 |

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | 232 | 1 | success |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

Shipcheck passed 16/16 checks.
RunLedger receipt `2026-12-14-gpt-6-qualify-sequential-scalar-listing-and-the-eight-blood-gaps-001`.

- [Raw 26-workload timings and configuration](evidence/sequential-scalar-listing-linux.json)
- [Raw controlled replays and traces](evidence/sequential-scalar-listing-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
