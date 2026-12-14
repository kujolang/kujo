# Short literal file listing

[CI run 49345042949](https://github.com/kujolang/kujo/actions/runs/49345042949)
compared optimized Kujo `c847a8f3fd743f4b355e17496da5fdb934d34c8f` with `0fcb99e6b53cd9f34d817106db9f3c23621632df` on one Linux x64 runner (AMD EPYC 7763 64-Core Processor).
The suite used the same 26 workloads, two warmups, 11 repetitions, and output
equivalence checks before timing. It compared Blood bgrep 0.1.7, ripgrep 16.0.0
at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 17/26 | 25/26 | 10/17 |
| Kujo rg | 15/26 | 26/26 | 10/17 |
| kujo grep | 3/26 | 23/26 | 10/17 |

Kujo rg gained `large-literal`, `tree-dense-four-threads` against Blood and lost `common-prefixed-output`, `tree-dense-one-thread`, `repo-fn-output`, `tree-compressed-zstd`.
Blood remains ahead or tied on `common-prefixed-output`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `tree-dense-one-thread`, `repo-fn-output`, `repo-fn-file-list`, `kujo-source-tree`, `tree-compressed-zstd`, `source-tree-file-list`. The geometric mean
wall-time ratio to Blood was 0.915 for prior Kujo rg
and 0.926 for the candidate across the 26 workloads.

The short matcher did not improve either repository file-listing median
on this runner. Both within-run intervals span parity. Kujo rg's score
against Blood moved from 17/26 to 15/26 in this comparison. The matcher
was reverted in `9a5b3dfd`, restoring the previously qualified search
runtime from `0fcb99e6`. The retained changes add profiling coverage to CI.

## Changes under test

The candidate keeps a narrower literal-existence change for filename
listing. For literals up to four bytes, it checks for NUL and searches
directly. Longer literals keep the combined first-byte/NUL prefilter.
The shared reader continues to check complete records, including
unterminated input and matches that span buffer boundaries.

The [earlier combined trial](parallel-output-batches.md) lost three wins
against Blood on a same-runner comparison. Its parallel output batching was
reverted before this run. Only the filename matcher differs from the
qualification baseline in the search runtime.

## Linux wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.369 | 1.359 | 2.684 | 1.404 | 2.490 | 0.960 |
| large-literal | 3.736 | 3.722 | 5.303 | 3.732 | 5.465 | 5.682 |
| large-no-match | 3.742 | 3.752 | 5.162 | 3.945 | 5.517 | 8.037 |
| large-literals | 3.926 | 3.829 | 5.395 | 4.086 | 6.214 | 9.236 |
| large-regex | 4.070 | 4.053 | 5.625 | 4.234 | 5.451 | 3.299 |
| common-count-lines | 7.163 | 7.171 | 8.961 | 8.306 | 24.320 | 11.429 |
| common-output | 29.567 | 30.605 | 31.655 | 32.234 | 51.009 | 50.907 |
| common-prefixed-output | 59.674 | 83.912 | 76.331 | 69.956 | 131.285 | 92.696 |
| standard-input | 4.118 | 4.035 | 5.749 | 4.430 | 5.882 | 6.099 |
| tree-one-thread | 3.279 | 3.296 | 4.696 | 3.060 | 6.405 | 2.662 |
| tree-four-threads | 2.657 | 2.655 | 4.163 | 2.719 | 6.444 | — |
| tree-sparse-one-thread | 11.494 | 11.493 | 13.105 | 10.211 | 13.446 | 10.359 |
| tree-sparse-four-threads | 5.484 | 5.540 | 6.881 | 5.254 | 9.215 | — |
| tree-sparse-line-count | 5.733 | 5.740 | 7.219 | 5.488 | 9.276 | — |
| tree-sparse-file-list | 2.662 | 2.602 | 4.029 | 2.674 | 4.665 | — |
| tree-dense-one-thread | 25.633 | 38.832 | 27.943 | 27.824 | 41.125 | 41.924 |
| tree-dense-four-threads | 41.926 | 27.079 | 31.162 | 27.168 | 39.614 | — |
| repo-fn-output | 4.311 | 4.346 | 5.837 | 4.320 | 12.193 | 13.407 |
| repo-fn-file-list | 3.057 | 3.104 | 4.507 | 3.005 | 11.280 | 3.011 |
| repo-fn-line-count | 3.416 | 3.425 | 4.921 | 3.730 | 11.670 | — |
| kujo-source-tree | 4.341 | 4.326 | 5.751 | 4.145 | 10.046 | — |
| tree-compressed-gzip | 3.493 | 3.412 | 4.861 | 4.059 | 20.418 | — |
| tree-compressed-zstd | 2.588 | 2.709 | 4.080 | 2.677 | 29.511 | — |
| fixed-pattern-file-1000 | 2.043 | 1.989 | 3.446 | 5.870 | 9.164 | 1.971 |
| fixed-pattern-file-10000 | 5.764 | 5.755 | 7.271 | 16.406 | 25.217 | 9.817 |
| source-tree-file-list | 3.620 | 3.658 | 5.117 | 3.569 | 4.611 | 3.449 |

## Real repository focus

| Workload | Prior wall ms | Candidate wall ms | Blood wall ms | Ratio 2.5th percentile | Ratio 97.5th percentile |
| --- | ---: | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 3.057 | 3.104 | 3.005 | 0.957 | 1.054 |
| source-tree-file-list | 3.620 | 3.658 | 3.569 | 0.952 | 1.030 |
| repo-fn-output | 4.311 | 4.346 | 4.320 | 0.982 | 1.062 |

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
| large-literal | 3.659 | 3.648 | 3.730 | 3.496 | 3.458 | 3.528 |
| tree-one-thread | 3.213 | 3.158 | 2.945 | 3.012 | 2.991 | 2.787 |
| tree-four-threads | 2.581 | 2.539 | 2.615 | 4.647 | 4.645 | 4.387 |
| tree-sparse-one-thread | 11.659 | 11.572 | 10.410 | 11.404 | 11.385 | 10.248 |
| tree-sparse-file-list | 2.475 | 2.460 | 2.602 | 4.433 | 4.431 | 4.325 |
| repo-fn-output | 4.287 | 4.325 | 4.331 | 8.658 | 8.739 | 8.163 |
| repo-fn-file-list | 2.970 | 2.979 | 3.013 | 5.076 | 5.138 | 4.866 |
| tree-compressed-zstd | 2.558 | 2.596 | 2.657 | 4.168 | 4.126 | 2.474 |
| source-tree-file-list | 3.622 | 3.640 | 3.571 | 3.455 | 3.449 | 3.382 |

[Raw wall time, process CPU and syscall profiles](evidence/short-literal-file-listing-loss-profiles.json)

## Selected Linux CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 3.548 | 3.514 | 3.556 |
| common-output | 28.862 | 29.366 | 31.148 |
| common-prefixed-output | 54.450 | 54.132 | 57.545 |
| repo-fn-output | 8.779 | 8.681 | 8.192 |
| tree-compressed-zstd | 4.182 | 4.239 | 2.496 |
| tree-one-thread | 3.106 | 3.111 | 2.870 |
| tree-sparse-one-thread | 11.333 | 11.338 | 10.041 |
| tree-sparse-four-threads | 16.326 | 16.407 | 14.856 |
| tree-sparse-line-count | 17.015 | 17.230 | 15.277 |
| tree-dense-one-thread | 24.730 | 24.798 | 26.208 |
| tree-dense-four-threads | 37.937 | 37.926 | 26.288 |
| repo-fn-file-list | 5.230 | 5.211 | 4.881 |
| kujo-source-tree | 4.160 | 4.146 | 3.968 |

## Peak resident memory medians in MiB

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| repo-fn-output | 5.12 | 5.25 | 6.00 |
| tree-dense-four-threads | 12.38 | 12.38 | 5.50 |
| repo-fn-file-list | 4.75 | 4.75 | 4.88 |

[Raw Linux samples, hardware, CPU time, and peak RSS](evidence/short-literal-file-listing-linux.json)

Reproduce with the locked release builds and the unchanged
[qualification workflow](../../.github/workflows/native-search-qualification.yml).

## Common-output controls

| Build | Minimum wall ms | Maximum wall ms |
| --- | ---: | ---: |
| Prior Kujo rg | 28.647 | 47.844 |
| Kujo rg | 28.513 | 45.520 |
| Blood | 30.311 | 47.269 |

## Prefixed-output controls in milliseconds

The main suite's prefixed-output wall median changed from
59.674 ms to 83.912 ms.
Its CPU median changed from 54.450 ms to
54.132 ms. A separate control on the same host compared three
stdout sinks after checking identical output.

| Stdout sink | Prior Kujo rg wall | Kujo rg wall | Blood wall |
| --- | ---: | ---: | ---: |
| discard | 14.328 | 14.280 | 18.072 |
| regular | 87.403 | 84.338 | 93.711 |
| tmpfs | 33.603 | 33.521 | 37.428 |

[Raw stdout sink measurements](evidence/short-literal-file-listing-stdout-control.json)

## Repository profiling controls in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 3.381 | 2.764 | 2.752 |
| filenames-single | 3.547 | 3.291 | 3.050 |
| filenames-no-ignore | 2.375 | 2.382 | 2.590 |
| output | 3.863 | 4.085 | 4.137 |
| output-single | 4.964 | 5.129 | 4.877 |
| output-no-ignore | 3.344 | 3.341 | 3.656 |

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

[Paired controls and syscall counts](evidence/short-literal-file-listing-repo-profile.json)

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | — | — | cancelled |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

Command and native API contracts passed on each completed platform job. GitHub could not allocate macos-arm64 hosted runner capacity for the isolated build. The combined trial, which included the identical matcher and passed its macOS ARM64 job, is recorded separately.
Shipcheck passed with 12/16 checks and
4 advisory warnings. The combined trial's scoped tests and
the isolated trial's hosted CLI, native API and differential tests are
reported separately.

The earlier [late-NUL boundary mismatch](evidence/numbered-output-and-ancestor-cache-binary-boundary.json)
remains a separate compatibility issue. This round still opens each input
and validates the opened descriptor as a regular file before reading it.
The syscall profiles distinguish that work from directory enumeration and
matcher CPU time.

RunLedger receipt
`2026-12-14-gpt-6-qualify-parallel-output-batches-001`.
