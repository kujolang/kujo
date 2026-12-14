# Buffered search read-ahead

[CI run 49354250337](https://github.com/kujolang/kujo/actions/runs/49354250337)
compared optimized Kujo `8536df04b2d03293396b62023c605fa6febff61c` with `583ac98aef8ff68c48660ce34fdde6f8acf92a21` on one Linux x64 runner (AMD EPYC 9V74 80-Core Processor).
The suite used the same 26 workloads, two warmups, 11 repetitions, and output
equivalence checks before timing. It compared Blood bgrep 0.1.7, ripgrep 16.0.0
at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 16/26 | 26/26 | 11/17 |
| Kujo rg | 8/26 | 22/26 | 8/17 |
| kujo grep | 2/26 | 19/26 | 6/17 |

Kujo rg gained none against Blood and lost `large-no-match`, `large-literals`, `large-regex`, `common-count-lines`, `common-output`, `common-prefixed-output`, `tree-dense-one-thread`, `repo-fn-line-count`.
Blood remains ahead or tied on `large-literal`, `large-no-match`, `large-literals`, `large-regex`, `common-count-lines`, `common-output`, `common-prefixed-output`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `tree-dense-one-thread`, `tree-dense-four-threads`, `repo-fn-output`, `repo-fn-file-list`, `repo-fn-line-count`, `kujo-source-tree`, `source-tree-file-list`. The geometric mean
wall-time ratio to Blood was 0.914 for prior Kujo rg
and 1.122 for the candidate across the 26 workloads.

The 256 KiB candidate reduced read syscalls but increased read system
time and wall time substantially. CI measured the large literal workload
at 4.161 ms prior and 10.109 ms candidate. The fixture's 269 positional
reads became 72, while traced positional-read time rose from 3.595 ms to
8.695 ms. The broad 256 KiB setting was rejected.

## Changes

Kujo divided full-file scans into 64 KiB reads and made a separate read
after the last data-bearing chunk to observe EOF. On the real repository,
multiple reads for large files and the EOF probe per file account for most
of the difference. Blood's trace used fewer data-bearing reads and did
not probe EOF for every file.

Plain output and unbounded line counts now read up to 256 KiB at a time
for larger Unix regular files. The scanner consumes the same 64 KiB
logical chunks, including the first BOM probe. Bulk requests contain
only whole logical chunks. A short or failed bulk request is replayed
at the original size before any bytes from that request become visible. Filename-only and other early-stop paths retain their existing read
sizes. The reusable buffer can grow to 256 KiB per worker, plus the
three probe bytes. The reader still checks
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
| Kujo rg | 190 | 159 | 15 | 370 |
| Blood | 190 | 4 | 11 | 205 |

The single-worker trace identifies the open repository paths and separates
positive reads from zero-byte reads. The "other" column counts successful reads on other path-annotated
descriptors. The final column repeats the default-worker aggregate used
to spot the original gap.
[Raw syscall traces and output hashes](evidence/buffered-search-read-ahead-repository-reads.json)

## Linux wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.455 | 1.497 | 2.843 | 1.523 | 2.664 | 1.019 |
| large-literal | 4.161 | 10.109 | 11.875 | 3.997 | 5.683 | 6.609 |
| large-no-match | 3.818 | 9.736 | 11.377 | 4.045 | 5.325 | 8.646 |
| large-literals | 4.148 | 10.057 | 12.005 | 4.334 | 6.567 | 10.156 |
| large-regex | 4.550 | 10.469 | 12.134 | 4.700 | 5.862 | 3.790 |
| common-count-lines | 7.362 | 13.513 | 15.471 | 9.085 | 20.215 | 11.254 |
| common-output | 28.700 | 35.146 | 37.532 | 31.918 | 52.325 | 42.770 |
| common-prefixed-output | 54.544 | 88.887 | 80.795 | 66.800 | 128.202 | 92.033 |
| standard-input | 3.779 | 3.829 | 5.636 | 4.253 | 5.599 | 6.280 |
| tree-one-thread | 3.530 | 3.526 | 5.054 | 3.266 | 6.929 | 2.884 |
| tree-four-threads | 2.780 | 2.772 | 4.306 | 2.837 | 6.724 | — |
| tree-sparse-one-thread | 12.716 | 12.637 | 14.294 | 11.426 | 15.044 | 11.620 |
| tree-sparse-four-threads | 5.759 | 5.773 | 7.249 | 5.550 | 8.679 | — |
| tree-sparse-line-count | 5.966 | 5.981 | 7.469 | 5.595 | 9.506 | — |
| tree-sparse-file-list | 2.638 | 2.613 | 4.047 | 2.723 | 4.667 | — |
| tree-dense-one-thread | 24.578 | 28.098 | 28.944 | 26.078 | 41.694 | 40.036 |
| tree-dense-four-threads | 45.161 | 40.025 | 27.039 | 26.270 | 47.996 | — |
| repo-fn-output | 4.430 | 4.991 | 6.609 | 4.323 | 12.346 | 14.936 |
| repo-fn-file-list | 3.165 | 3.156 | 4.783 | 3.140 | 11.872 | 3.291 |
| repo-fn-line-count | 3.467 | 4.164 | 5.789 | 3.712 | 12.230 | — |
| kujo-source-tree | 4.569 | 5.313 | 7.018 | 4.276 | 10.579 | — |
| tree-compressed-gzip | 3.446 | 3.431 | 4.801 | 4.206 | 21.049 | — |
| tree-compressed-zstd | 2.723 | 2.711 | 4.315 | 2.845 | 29.615 | — |
| fixed-pattern-file-1000 | 2.041 | 2.054 | 3.560 | 5.991 | 9.578 | 1.993 |
| fixed-pattern-file-10000 | 5.923 | 5.950 | 7.493 | 16.054 | 26.762 | 10.613 |
| source-tree-file-list | 3.982 | 3.923 | 5.536 | 3.898 | 5.051 | 3.848 |

## Real repository focus

| Workload | Prior wall ms | Candidate wall ms | Blood wall ms | Ratio 2.5th percentile | Ratio 97.5th percentile |
| --- | ---: | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 3.165 | 3.156 | 3.140 | 0.982 | 1.016 |
| source-tree-file-list | 3.982 | 3.923 | 3.898 | 0.973 | 0.999 |
| repo-fn-output | 4.430 | 4.991 | 4.323 | 1.107 | 1.138 |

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
| large-literal | 3.921 | 9.849 | 3.850 | 3.739 | 9.611 | 3.697 |
| tree-one-thread | 3.408 | 3.448 | 3.190 | 3.258 | 3.286 | 3.040 |
| tree-four-threads | 2.644 | 2.653 | 2.731 | 4.743 | 4.775 | 4.515 |
| tree-sparse-one-thread | 12.856 | 12.756 | 11.375 | 12.646 | 12.577 | 11.211 |
| tree-sparse-file-list | 2.575 | 2.580 | 2.688 | 4.536 | 4.533 | 4.332 |
| repo-fn-output | 4.264 | 4.894 | 4.211 | 8.641 | 10.626 | 7.861 |
| repo-fn-file-list | 3.075 | 3.029 | 3.014 | 5.185 | 5.210 | 4.905 |
| tree-compressed-zstd | 2.608 | 2.608 | 2.679 | 4.226 | 4.218 | 2.540 |
| source-tree-file-list | 3.927 | 3.845 | 3.820 | 3.756 | 3.681 | 3.642 |

[Raw wall time, process CPU and syscall profiles](evidence/buffered-search-read-ahead-loss-profiles.json)

## Selected Linux CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 3.962 | 9.946 | 3.846 |
| common-output | 28.421 | 34.858 | 31.432 |
| common-prefixed-output | 54.210 | 61.502 | 58.795 |
| repo-fn-output | 8.729 | 10.654 | 7.992 |
| tree-compressed-zstd | 4.416 | 4.394 | 2.676 |
| tree-one-thread | 3.361 | 3.366 | 3.129 |
| tree-sparse-one-thread | 12.549 | 12.461 | 11.272 |
| tree-sparse-four-threads | 17.188 | 17.200 | 15.480 |
| tree-sparse-line-count | 17.930 | 18.022 | 15.796 |
| tree-dense-one-thread | 24.312 | 26.504 | 25.807 |
| tree-dense-four-threads | 37.258 | 41.021 | 26.011 |
| repo-fn-file-list | 5.302 | 5.358 | 4.987 |
| kujo-source-tree | 4.411 | 5.168 | 4.135 |

## Peak resident memory medians in MiB

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| repo-fn-output | 5.25 | 6.00 | 6.00 |
| tree-dense-four-threads | 12.38 | 13.62 | 5.50 |
| repo-fn-file-list | 4.50 | 4.75 | 4.75 |

[Raw Linux samples, hardware, CPU time, and peak RSS](evidence/buffered-search-read-ahead-linux.json)

Reproduce with the locked release builds and the unchanged
[qualification workflow](../../.github/workflows/native-search-qualification.yml).

## Common-output controls

| Build | Minimum wall ms | Maximum wall ms |
| --- | ---: | ---: |
| Prior Kujo rg | 28.378 | 52.002 |
| Kujo rg | 34.953 | 43.715 |
| Blood | 31.004 | 55.965 |

## Prefixed-output controls in milliseconds

The main suite's prefixed-output wall median changed from
54.544 ms to 88.887 ms.
Its CPU median changed from 54.210 ms to
61.502 ms. A separate control on the same host compared three
stdout sinks after checking identical output.

| Stdout sink | Prior Kujo rg wall | Kujo rg wall | Blood wall |
| --- | ---: | ---: | ---: |
| discard | 14.480 | 20.834 | 18.521 |
| regular | 77.311 | 81.164 | 70.683 |
| tmpfs | 34.219 | 40.654 | 38.427 |

[Raw stdout sink measurements](evidence/buffered-search-read-ahead-stdout-control.json)

## Repository profiling controls in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 2.947 | 2.931 | 2.940 |
| filenames-single | 3.655 | 3.587 | 3.347 |
| filenames-no-ignore | 2.589 | 2.510 | 2.675 |
| output | 3.956 | 4.514 | 3.862 |
| output-single | 5.328 | 6.143 | 5.008 |
| output-no-ignore | 3.446 | 4.036 | 3.742 |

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

[Paired controls and syscall counts](evidence/buffered-search-read-ahead-repo-profile.json)

## Scoped Intel Mac comparison

A/B runs used 31 interleaved rounds after five warmups. The two release
binaries shared the repository's search modules and were each checked
against the pinned oracle before timing. Stdout went to a regular file.

| Workload | Prior wall ms | Candidate wall ms | Prior CPU ms | Candidate CPU ms |
| --- | ---: | ---: | ---: | ---: |
| large-literal | 16.262 | 17.055 | 13.050 | 13.667 |
| large-no-match | 16.169 | 15.997 | 12.750 | 12.958 |
| common-prefixed-output | 316.476 | 314.811 | 188.773 | 184.999 |
| repo-fn-output | 21.614 | 22.369 | 42.464 | 44.213 |
| repo-fn-file-list | 14.557 | 14.932 | 33.067 | 32.998 |
| repo-fn-line-count | 15.353 | 16.000 | 36.335 | 40.376 |

[Raw paired Mac samples](evidence/buffered-search-read-ahead-macos.json)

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
