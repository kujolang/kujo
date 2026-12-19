# Recursive Linux read-ahead

[CI run 49359727763](https://github.com/kujolang/kujo/actions/runs/49359727763)
compared optimized Kujo `631224ddd1e5153abe87e2459c2d264f26ecaa37` with `583ac98aef8ff68c48660ce34fdde6f8acf92a21` on one Linux x64 runner (AMD EPYC 9V74 80-Core Processor).
The suite used the same 26 workloads, two warmups, 11 repetitions, and output
equivalence checks before timing. It compared Blood bgrep 0.1.7, ripgrep 16.0.0
at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 18/26 | 26/26 | 11/17 |
| Kujo rg | 18/26 | 26/26 | 11/17 |
| kujo grep | 3/26 | 20/26 | 10/17 |

Kujo rg gained `large-literal` against Blood and lost `tree-dense-four-threads`.
Blood remains ahead or tied on `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `tree-dense-four-threads`, `repo-fn-output`, `kujo-source-tree`, `source-tree-file-list`. The geometric mean
wall-time ratio to Blood was 0.910 for prior Kujo rg
and 0.901 for the candidate across the 26 workloads.

The 128 KiB trial was also rejected for promotion. Its main suite
repository-output median changed from 4.574 to 4.505 ms, with a paired
interval spanning parity. In the repeated repository profile the median
rose from 3.862 to 4.370 ms and process CPU rose from 7.037 to 8.171 ms.
The candidate reduced calls but did not establish a speedup. The branch
restores the previous reader and keeps the profiling coverage.

## Changes under test

Kujo divided full-file scans into 64 KiB reads and made a separate read
after the last data-bearing chunk to observe EOF. On the real repository,
multiple reads for large files and the EOF probe per file account for most
of the difference. Blood's trace used fewer data-bearing reads and did
not probe EOF for every file.

The initial [256 KiB trial](buffered-search-read-ahead.md) reduced syscall
counts but made reads slower. This follow-up requests at most 128 KiB
for unnumbered, file-prefixed recursive Linux output. Explicit paths,
counts, and numbered output retain the 64 KiB physical requests. The
scanner's 64 KiB logical chunks and first BOM probe still have the
same boundaries. Short or failed bulk requests replay at the original
size before delivering those bytes. The reader still checks
for EOF on the descriptor, including after a short read, so it can find
data appended before that check. Size from the validated descriptor
selects a buffer size. It never determines EOF.

Independent review found that a short or failing larger syscall could
move a logical boundary in the first draft. The final implementation
replays at the previous request size and checks cancellation before
releasing each cached logical chunk. Regression tests cover the BOM
split, binary markers at boundaries, append visibility, and short and
failed bulk reads. Concurrent overwrites can be observed earlier within
a prefetched window.

| Build | Repository payload reads, one worker | Repository EOF reads, one worker | Other successful reads, one worker | All read/pread calls, default workers |
| --- | ---: | ---: | ---: | ---: |
| Prior Kujo rg | 220 | 159 | 15 | 401 |
| Kujo rg | 201 | 159 | 15 | 381 |
| Blood | 190 | 4 | 11 | 205 |

The single-worker trace identifies the open repository paths and separates
positive reads from zero-byte reads. The "other" column counts successful reads on other path-annotated
descriptors. The final column repeats the default-worker aggregate used
to spot the original gap.
[Raw syscall traces and output hashes](evidence/recursive-read-ahead-repository-reads.json)

## Linux wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.128 | 1.140 | 2.206 | 1.186 | 2.066 | 0.791 |
| large-literal | 3.523 | 3.385 | 4.925 | 3.491 | 4.676 | 5.344 |
| large-no-match | 3.412 | 3.159 | 4.801 | 3.412 | 4.514 | 7.115 |
| large-literals | 3.719 | 3.623 | 5.286 | 3.962 | 5.412 | 8.466 |
| large-regex | 4.018 | 3.944 | 5.505 | 4.202 | 5.397 | 3.343 |
| common-count-lines | 7.310 | 6.770 | 8.516 | 8.329 | 17.039 | 10.203 |
| common-output | 78.601 | 80.000 | 79.818 | 80.873 | 95.897 | 91.238 |
| common-prefixed-output | 159.895 | 158.028 | 161.777 | 160.091 | 196.302 | 188.421 |
| standard-input | 4.354 | 4.320 | 5.878 | 4.673 | 5.865 | 6.198 |
| tree-one-thread | 3.268 | 3.169 | 4.786 | 3.025 | 6.159 | 2.645 |
| tree-four-threads | 2.395 | 2.387 | 3.820 | 2.502 | 6.031 | — |
| tree-sparse-one-thread | 11.173 | 11.127 | 12.736 | 10.018 | 13.113 | 10.083 |
| tree-sparse-four-threads | 4.908 | 4.925 | 6.410 | 4.823 | 8.342 | — |
| tree-sparse-line-count | 5.230 | 5.203 | 6.760 | 4.989 | 8.101 | — |
| tree-sparse-file-list | 2.400 | 2.389 | 3.899 | 2.565 | 4.415 | — |
| tree-dense-one-thread | 70.140 | 70.446 | 72.939 | 71.794 | 85.611 | 84.025 |
| tree-dense-four-threads | 70.613 | 72.006 | 72.466 | 71.866 | 74.401 | — |
| repo-fn-output | 4.574 | 4.505 | 5.866 | 4.071 | 11.027 | 12.145 |
| repo-fn-file-list | 2.595 | 2.619 | 3.998 | 2.641 | 9.646 | 2.744 |
| repo-fn-line-count | 2.889 | 2.891 | 4.344 | 3.057 | 9.810 | — |
| kujo-source-tree | 3.763 | 3.670 | 5.083 | 3.574 | 8.635 | — |
| tree-compressed-gzip | 2.868 | 2.893 | 4.197 | 3.462 | 17.414 | — |
| tree-compressed-zstd | 2.282 | 2.309 | 3.707 | 2.387 | 23.989 | — |
| fixed-pattern-file-1000 | 1.765 | 1.759 | 3.005 | 4.977 | 7.733 | 1.674 |
| fixed-pattern-file-10000 | 4.739 | 4.780 | 6.092 | 13.010 | 20.530 | 8.637 |
| source-tree-file-list | 3.213 | 3.152 | 4.484 | 3.126 | 4.055 | 3.102 |

## Real repository focus

| Workload | Prior wall ms | Candidate wall ms | Blood wall ms | Ratio 2.5th percentile | Ratio 97.5th percentile |
| --- | ---: | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 2.595 | 2.619 | 2.641 | 0.989 | 1.030 |
| source-tree-file-list | 3.213 | 3.152 | 3.126 | 0.966 | 0.998 |
| repo-fn-output | 4.574 | 4.505 | 4.071 | 0.801 | 1.295 |

The ratio is candidate wall time divided by prior wall time. The interval
resamples the 11 paired timing rounds on this runner 10,000 times. It
describes repeatability within the run.

## Profiles of the nine previous losses

These follow-up controls replayed the nine original workloads against both
Kujo revisions and Blood, using the benchmark fixture builder and sanitized
environment. They checked identical output first. Times are medians over
11 untraced samples on the CI host. The attached syscall summaries come
from separate `strace -f -c` runs.

| Workload | Prior wall ms | Candidate wall ms | Blood wall ms | Prior CPU ms | Candidate CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| large-literal | 3.413 | 3.390 | 3.391 | 3.178 | 3.168 | 3.175 |
| tree-one-thread | 2.802 | 2.791 | 2.613 | 2.584 | 2.584 | 2.423 |
| tree-four-threads | 2.236 | 2.228 | 2.253 | 3.787 | 3.783 | 3.607 |
| tree-sparse-one-thread | 10.261 | 10.355 | 9.397 | 10.032 | 10.083 | 9.166 |
| tree-sparse-file-list | 2.144 | 2.141 | 2.249 | 3.579 | 3.583 | 3.444 |
| repo-fn-output | 3.862 | 4.370 | 3.909 | 7.037 | 8.171 | 6.608 |
| repo-fn-file-list | 2.654 | 2.661 | 2.610 | 4.341 | 4.266 | 4.031 |
| tree-compressed-zstd | 2.139 | 2.111 | 2.189 | 3.327 | 3.268 | 1.992 |
| source-tree-file-list | 3.146 | 3.131 | 3.063 | 2.929 | 2.902 | 2.862 |

[Raw wall time, process CPU and syscall profiles](evidence/recursive-read-ahead-loss-profiles.json)

## Selected Linux CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 3.301 | 3.192 | 3.267 |
| common-output | 24.059 | 23.981 | 26.303 |
| common-prefixed-output | 43.747 | 44.119 | 47.546 |
| repo-fn-output | 6.940 | 8.298 | 6.538 |
| tree-compressed-zstd | 3.481 | 3.530 | 2.172 |
| tree-one-thread | 2.949 | 2.938 | 2.798 |
| tree-sparse-one-thread | 10.891 | 10.823 | 9.681 |
| tree-sparse-four-threads | 13.997 | 14.189 | 12.769 |
| tree-sparse-line-count | 14.856 | 14.882 | 13.139 |
| tree-dense-one-thread | 20.358 | 20.497 | 22.086 |
| tree-dense-four-threads | 30.593 | 30.686 | 21.746 |
| repo-fn-file-list | 4.261 | 4.266 | 3.997 |
| kujo-source-tree | 3.530 | 3.460 | 3.366 |

## Peak resident memory medians in MiB

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| repo-fn-output | 5.12 | 5.62 | 6.00 |
| tree-dense-four-threads | 12.38 | 12.38 | 5.50 |
| repo-fn-file-list | 4.75 | 4.75 | 4.88 |

[Raw Linux samples, hardware, CPU time, and peak RSS](evidence/recursive-read-ahead-linux.json)

Reproduce with the locked release builds and the unchanged
[qualification workflow](../../.github/workflows/native-search-qualification.yml).

## Common-output controls

| Build | Minimum wall ms | Maximum wall ms |
| --- | ---: | ---: |
| Prior Kujo rg | 76.570 | 82.550 |
| Kujo rg | 78.154 | 82.641 |
| Blood | 79.174 | 83.286 |

## Prefixed-output controls in milliseconds

The main suite's prefixed-output wall median changed from
159.895 ms to 158.028 ms.
Its CPU median changed from 43.747 ms to
44.119 ms. A separate control on the same host compared three
stdout sinks after checking identical output.

| Stdout sink | Prior Kujo rg wall | Kujo rg wall | Blood wall |
| --- | ---: | ---: | ---: |
| discard | 11.257 | 11.770 | 15.143 |
| regular | 149.973 | 150.347 | 153.926 |
| tmpfs | 26.955 | 27.351 | 31.082 |

[Raw stdout sink measurements](evidence/recursive-read-ahead-stdout-control.json)

## Repository profiling controls in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 2.650 | 2.330 | 2.337 |
| filenames-single | 2.882 | 2.816 | 2.620 |
| filenames-no-ignore | 2.092 | 2.021 | 2.156 |
| output | 3.220 | 3.520 | 3.071 |
| output-single | 4.117 | 4.250 | 4.039 |
| output-no-ignore | 2.779 | 3.205 | 2.942 |

The profile reran result-equivalent real repository cases after the main
benchmark. The raw syscall summaries record the descriptor validation cost
for matching-file listings. Timing under tracing is excluded from the medians.
| Syscall in the single-thread filename trace | Kujo rg | Blood |
| --- | ---: | ---: |
| openat | 182 | 204 |
| fstat | 159 | 0 |
| newfstatat | 18 | 8 |
| pread64 | 168 | 4 |
| read | 11 | 171 |
| getdents64 | 28 | 28 |

These counts describe observed kernel calls in this profile. The number of
directory reads is comparable. Kujo validates each opened input descriptor
before running the scanner, which accounts for its additional metadata calls.

[Paired controls and syscall counts](evidence/recursive-read-ahead-repo-profile.json)

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | 232 | 1 | success |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

Command and native API contracts passed on all five platform jobs.
Shipcheck passed with 12/16 checks and
4 advisory warnings. The scoped Mac build passed 66 unit tests and 232 pinned-oracle cases with 1 capability skips.

The earlier [late-NUL boundary mismatch](evidence/numbered-output-and-ancestor-cache-binary-boundary.json)
remains a separate compatibility issue. This round still opens each input
and validates the opened descriptor as a regular file before reading it.
The syscall profiles distinguish that work from directory enumeration and
matcher CPU time.

RunLedger receipt
`2026-12-14-gpt-6-qualify-larger-physical-search-reads-001`.
