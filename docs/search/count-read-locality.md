# Count read locality and regular-file write measurements

[CI run 50307241397](https://github.com/kujolang/kujo/actions/runs/50307241397) compared
optimized `3d22caf4c622a6653caa924afcfe8455e85408e9` with `7d14f16c6f38569cc8b5341ec5035167569e439a` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 14/17 |
| Candidate Kujo rg | 23/26 | 26/26 | 14/17 |
| Prior kujo grep | 5/26 | 24/26 | 10/17 |
| Candidate kujo grep | 5/26 | 23/26 | 10/17 |

Kujo rg gained `tree-dense-four-threads` and lost `common-output`, `common-prefixed-output`, `tree-dense-one-thread` against Blood
on this runner. Blood led or tied on `common-output`, `common-prefixed-output`, `tree-dense-one-thread`.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 49.539 | 89.269 | 77.719 |
| tree-four-threads | 2.517 | 2.524 | 2.648 |
| tree-dense-one-thread | 21.088 | 27.884 | 26.612 |
| tree-dense-four-threads | 42.035 | 22.889 | 31.035 |
| startup | 1.334 | 1.341 | 1.387 |
| large-literal | 3.292 | 3.179 | 3.499 |
| large-no-match | 3.264 | 3.222 | 3.701 |
| large-regex | 3.646 | 3.505 | 3.883 |
| common-count-lines | 3.429 | 3.415 | 7.939 |
| repo-fn-output | 4.062 | 4.081 | 4.413 |
| repo-fn-file-list | 2.888 | 2.916 | 2.949 |
| tree-compressed-gzip | 2.801 | 2.831 | 3.859 |
| tree-compressed-zstd | 2.469 | 2.474 | 2.558 |
| tree-sparse-one-thread | 9.986 | 9.979 | 10.247 |

## Across both runners

[Runner A](count-read-locality.md) scored 23, 25 and 24 wins.
[Runner B](count-read-locality-repeat.md) scored 26, 24 and 24.
Standalone Kujo rg won 146 of 156 comparisons against Blood,
down from 152 for the paired baseline. Three workloads saved at least
50% in every pass. The built-in command is scored separately above.

Large-literal improved over the baseline in four passes and slowed in two.
On A, prefixed output took 89 ms in each pass versus 50–55 ms previously,
despite CPU medians within 1.4%. The isolated write replay on A measured
about 26 ms for both builds. It did not reproduce that gap. The results
do not establish a consistent overall speedup or identify the cause of
the elapsed-time regression. Keep this candidate out of release promotion.

Wins are out of six. Savings show the median of three percentages per runner.

| Workload | Prior wins | Candidate wins | A saved | B saved |
| --- | ---: | ---: | ---: | ---: |
| startup | 6 | 5 | 3.76% | 6.20% |
| large-literal | 6 | 5 | 6.10% | 4.09% |
| large-no-match | 6 | 6 | 11.05% | 14.24% |
| large-literals | 6 | 6 | 8.73% | 10.77% |
| large-regex | 6 | 6 | 9.75% | 8.79% |
| common-count-lines | 6 | 6 | 56.99% | 56.85% |
| common-output | 6 | 5 | 23.49% | 5.70% |
| common-prefixed-output | 6 | 3 | -15.31% | 5.67% |
| standard-input | 6 | 6 | 13.28% | 13.72% |
| tree-one-thread | 6 | 6 | 2.22% | 4.77% |
| tree-four-threads | 6 | 6 | 5.32% | 6.99% |
| tree-sparse-one-thread | 6 | 6 | 2.61% | 10.79% |
| tree-sparse-four-threads | 6 | 6 | 3.75% | 10.08% |
| tree-sparse-line-count | 6 | 6 | 3.88% | 10.78% |
| tree-sparse-file-list | 6 | 6 | 4.86% | 4.66% |
| tree-dense-one-thread | 6 | 3 | -4.78% | 1.01% |
| tree-dense-four-threads | 2 | 6 | 20.94% | 3.78% |
| repo-fn-output | 6 | 6 | 6.17% | 4.40% |
| repo-fn-file-list | 6 | 5 | 2.40% | 0.17% |
| repo-fn-line-count | 6 | 6 | 11.32% | 8.07% |
| kujo-source-tree | 6 | 6 | 5.36% | 4.58% |
| tree-compressed-gzip | 6 | 6 | 26.63% | 34.64% |
| tree-compressed-zstd | 6 | 6 | 3.72% | 4.91% |
| fixed-pattern-file-1000 | 6 | 6 | 70.25% | 64.45% |
| fixed-pattern-file-10000 | 6 | 6 | 79.25% | 76.23% |
| source-tree-file-list | 6 | 6 | 6.65% | 9.85% |

## Implementation and scope

The [prior build](automatic-tree-workers.md) is the paired baseline.
Unix auto-detected regular files of at least 1 MiB now use 128 KiB
instead of 256 KiB for matched-line count refills. The reader retains
its three-byte BOM probe, 64 KiB logical blocks and explicit EOF checks.
Output scans retain the previous window and numbered formatter.

Two earlier trials guided this choice. Increasing large reads to 512 KiB
slowed large-literal in all six paired passes ([first](https://github.com/kujolang/kujo/actions/runs/50296671521),
[repeat](https://github.com/kujolang/kujo/actions/runs/50296720155)).
A broader 128 KiB policy with a new numbered formatter improved large-literal
in all six but lost prefixed output to Blood in all six
([first](https://github.com/kujolang/kujo/actions/runs/50301796791),
[repeat](https://github.com/kujolang/kujo/actions/runs/50301835000)).
Those trials changed two variables each, so they cannot establish
the independent effect of either formatter.

### Elapsed time in write and writev

Each cell sums milliseconds across threads in one separate
`strace -f -c -w` replay, including blocking and tracing overhead.
These include all descriptors. The replay checks the output digest.
These times do not enter the score or isolate filesystem latency.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 25.507 | 25.59 | 25.362 |
| tree-dense-one-thread | 11.777 | 11.581 | 11.252 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 36.444 | 19.765 |
| regular | kujo-rg | 40.733 | 19.680 |
| regular | bgrep | 36.323 | 24.588 |
| tmpfs | prior-kujo-rg | 11.633 | 11.496 |
| tmpfs | kujo-rg | 11.676 | 11.536 |
| tmpfs | bgrep | 16.512 | 16.359 |
| discard | prior-kujo-rg | 4.309 | 4.196 |
| discard | kujo-rg | 4.259 | 4.142 |
| discard | bgrep | 8.345 | 8.229 |

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

### CPU and elapsed time on the scored workloads

CPU is the median of user plus system time per sample. Elapsed time includes waiting. Times are milliseconds.

| Workload | Pass | CPU prior | CPU now | CPU saved | Elapsed prior | Elapsed now | Elapsed saved |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| large-literal | 1 | 3.095 | 3.007 | 2.84% | 3.292 | 3.179 | 3.44% |
| large-literal | 2 | 3.022 | 2.962 | 1.99% | 3.171 | 3.126 | 1.40% |
| large-literal | 3 | 3.291 | 3.210 | 2.46% | 3.481 | 3.365 | 3.34% |
| common-prefixed-output | 1 | 45.389 | 45.620 | -0.51% | 49.539 | 89.269 | -80.20% |
| common-prefixed-output | 2 | 45.911 | 45.990 | -0.17% | 54.704 | 89.115 | -62.90% |
| common-prefixed-output | 3 | 46.158 | 46.789 | -1.37% | 51.504 | 89.188 | -73.17% |
| tree-dense-one-thread | 1 | 20.756 | 20.912 | -0.75% | 21.088 | 27.884 | -32.23% |
| tree-dense-one-thread | 2 | 20.671 | 20.612 | 0.29% | 21.182 | 21.221 | -0.19% |
| tree-dense-one-thread | 3 | 20.643 | 20.448 | 0.94% | 21.492 | 33.138 | -54.18% |

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.341 | 1.387 | 3.35% | 5.66% | 3.76% | 3.76% |
| large-literal | 3.179 | 3.499 | 9.16% | 4.80% | 6.10% | 6.10% |
| large-no-match | 3.222 | 3.701 | 12.94% | 10.91% | 11.05% | 11.05% |
| large-literals | 3.423 | 3.721 | 8.00% | 8.73% | 8.73% | 8.73% |
| large-regex | 3.505 | 3.883 | 9.75% | 10.16% | 9.36% | 9.75% |
| common-count-lines | 3.415 | 7.939 | 56.99% | 56.84% | 57.40% | 56.99% |
| common-output | 37.497 | 32.766 | -14.44% | 24.44% | 23.49% | 23.49% |
| common-prefixed-output | 89.269 | 77.719 | -14.86% | -27.39% | -15.31% | -15.31% |
| standard-input | 3.180 | 3.667 | 13.28% | 14.03% | 12.40% | 13.28% |
| tree-one-thread | 2.911 | 2.997 | 2.88% | 2.22% | 1.47% | 2.22% |
| tree-four-threads | 2.524 | 2.648 | 4.68% | 5.32% | 6.36% | 5.32% |
| tree-sparse-one-thread | 9.979 | 10.247 | 2.61% | 2.29% | 2.73% | 2.61% |
| tree-sparse-four-threads | 4.987 | 5.243 | 4.89% | 3.69% | 3.75% | 3.75% |
| tree-sparse-line-count | 5.081 | 5.286 | 3.88% | 3.71% | 4.34% | 3.88% |
| tree-sparse-file-list | 2.536 | 2.606 | 2.71% | 5.27% | 4.86% | 4.86% |
| tree-dense-one-thread | 27.884 | 26.612 | -4.78% | 18.76% | -8.36% | -4.78% |
| tree-dense-four-threads | 22.889 | 31.035 | 26.25% | 20.94% | 5.86% | 20.94% |
| repo-fn-output | 4.081 | 4.413 | 7.54% | 6.17% | 4.75% | 6.17% |
| repo-fn-file-list | 2.916 | 2.949 | 1.12% | 3.51% | 2.40% | 2.40% |
| repo-fn-line-count | 3.356 | 3.785 | 11.35% | 11.03% | 11.32% | 11.32% |
| kujo-source-tree | 3.716 | 3.926 | 5.36% | 5.39% | 4.77% | 5.36% |
| tree-compressed-gzip | 2.831 | 3.859 | 26.63% | 26.41% | 27.32% | 26.63% |
| tree-compressed-zstd | 2.474 | 2.558 | 3.26% | 4.44% | 3.72% | 3.72% |
| fixed-pattern-file-1000 | 1.670 | 5.615 | 70.25% | 70.27% | 69.73% | 70.25% |
| fixed-pattern-file-10000 | 3.287 | 15.798 | 79.20% | 79.32% | 79.25% | 79.25% |
| source-tree-file-list | 3.283 | 3.487 | 5.86% | 6.65% | 7.26% | 6.65% |

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-four-threads. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 72 / 5 | 72 / 5 | 4 / 70 |
| tree-four-threads | 4 / 201 | 4 / 201 | 4 / 198 |
| tree-dense-one-thread | 124 / 7 | 124 / 7 | 4 / 50 |
| tree-dense-four-threads | 124 / 7 | 124 / 7 | 4 / 50 |
| large-literal | 72 / 5 | 138 / 5 | 4 / 70 |
| large-no-match | 72 / 5 | 72 / 5 | 4 / 70 |
| large-regex | 72 / 11 | 138 / 11 | 4 / 70 |
| repo-fn-output | 391 / 17 | 391 / 17 | 4 / 205 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-gzip | 84 / 13 | 84 / 13 | 4 / 122 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |
| tree-sparse-one-thread | 4 / 2533 | 4 / 2533 | 4 / 2530 |

| Build | Repository payload | EOF | End seeks |
| --- | ---: | ---: | ---: |
| kujo-rg | 225 | 162 | 0 |
| bgrep | 194 | 4 | 0 |

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.



| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.341 | 1.387 | 3.35% | 1.03× | -0.50% | 0.951–1.030 |
| large-literal | 3.179 | 3.499 | 9.16% | 1.10× | 3.44% | 0.923–1.011 |
| large-no-match | 3.222 | 3.701 | 12.94% | 1.15× | 1.28% | 0.960–1.019 |
| large-literals | 3.423 | 3.721 | 8.00% | 1.09× | 1.43% | 0.960–0.998 |
| large-regex | 3.505 | 3.883 | 9.75% | 1.11× | 3.88% | 0.940–0.971 |
| common-count-lines | 3.415 | 7.939 | 56.99% | 2.32× | 0.41% | 0.976–1.009 |
| common-output | 37.497 | 32.766 | -14.44% | 0.87× | -52.62% | 0.853–1.838 |
| common-prefixed-output | 89.269 | 77.719 | -14.86% | 0.87× | -80.20% | 0.673–2.285 |
| standard-input | 3.180 | 3.667 | 13.28% | 1.15× | -0.36% | 0.989–1.023 |
| tree-one-thread | 2.911 | 2.997 | 2.88% | 1.03× | 0.51% | 0.980–1.015 |
| tree-four-threads | 2.524 | 2.648 | 4.68% | 1.05× | -0.27% | 0.967–1.032 |
| tree-sparse-one-thread | 9.979 | 10.247 | 2.61% | 1.03× | 0.07% | 0.980–1.026 |
| tree-sparse-four-threads | 4.987 | 5.243 | 4.89% | 1.05× | 0.09% | 0.992–1.005 |
| tree-sparse-line-count | 5.081 | 5.286 | 3.88% | 1.04× | -0.47% | 0.993–1.007 |
| tree-sparse-file-list | 2.536 | 2.606 | 2.71% | 1.03× | -0.79% | 0.992–1.023 |
| tree-dense-one-thread | 27.884 | 26.612 | -4.78% | 0.95× | -32.23% | 1.007–1.932 |
| tree-dense-four-threads | 22.889 | 31.035 | 26.25% | 1.36× | 45.55% | 0.511–1.935 |
| repo-fn-output | 4.081 | 4.413 | 7.54% | 1.08× | -0.45% | 0.973–1.021 |
| repo-fn-file-list | 2.916 | 2.949 | 1.12% | 1.01× | -0.96% | 0.985–1.025 |
| repo-fn-line-count | 3.356 | 3.785 | 11.35% | 1.13× | -0.71% | 0.994–1.031 |
| kujo-source-tree | 3.716 | 3.926 | 5.36% | 1.06× | 0.03% | 0.991–1.017 |
| tree-compressed-gzip | 2.831 | 3.859 | 26.63% | 1.36× | -1.09% | 0.970–1.022 |
| tree-compressed-zstd | 2.474 | 2.558 | 3.26% | 1.03× | -0.21% | 0.981–1.036 |
| fixed-pattern-file-1000 | 1.670 | 5.615 | 70.25% | 3.36× | 1.30% | 0.974–1.008 |
| fixed-pattern-file-10000 | 3.287 | 15.798 | 79.20% | 4.81× | -0.62% | 0.983–1.025 |
| source-tree-file-list | 3.283 | 3.487 | 5.86% | 1.06× | -0.47% | 0.989–1.033 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 2.923 | 2.907 | 2.976 | 0.978–1.006 |
| tree-four-threads | 2.566 | 2.501 | 2.700 | 0.947–0.998 |
| tree-one-thread | 3.196 | 2.992 | 3.090 | 0.920–0.947 |
| tree-sparse-one-thread | 11.441 | 9.966 | 10.291 | 0.853–0.908 |
| tree-sparse-four-threads | 5.365 | 4.957 | 5.231 | 0.916–0.931 |
| tree-sparse-line-count | 5.474 | 5.089 | 5.290 | 0.922–0.936 |
| kujo-source-tree | 3.959 | 3.748 | 3.978 | 0.931–0.965 |
| source-tree-file-list | 3.596 | 3.325 | 3.593 | 0.920–0.942 |
| tree-dense-four-threads | 25.240 | 39.018 | 26.643 | 0.516–1.921 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 81.014 | 43.898 |
| regular | kujo-rg | 91.591 | 43.882 |
| regular | bgrep | 90.253 | 55.880 |
| tmpfs | prior-kujo-rg | 25.480 | 25.284 |
| tmpfs | kujo-rg | 25.265 | 25.094 |
| tmpfs | bgrep | 36.509 | 36.289 |
| discard | prior-kujo-rg | 8.241 | 8.156 |
| discard | kujo-rg | 8.304 | 8.196 |
| discard | bgrep | 17.439 | 17.324 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.320 | 3.167 | 3.366 |
| large-no-match | 3.306 | 3.328 | 3.629 |
| large-regex | 3.785 | 3.643 | 4.035 |
| common-prefixed-output | 43.248 | 43.230 | 54.801 |
| tree-one-thread | 2.719 | 2.706 | 2.790 |
| tree-four-threads | 4.267 | 4.259 | 4.408 |
| tree-sparse-one-thread | 9.810 | 9.793 | 10.012 |
| tree-sparse-four-threads | 14.452 | 14.402 | 14.735 |
| tree-sparse-line-count | 14.680 | 14.726 | 14.868 |
| tree-dense-one-thread | 19.779 | 19.752 | 24.663 |
| tree-dense-four-threads | 27.864 | 27.685 | 24.464 |
| repo-fn-output | 8.136 | 8.162 | 8.021 |
| repo-fn-file-list | 4.407 | 4.409 | 4.794 |
| kujo-source-tree | 3.550 | 3.535 | 3.728 |
| tree-compressed-gzip | 4.512 | 4.522 | 3.594 |
| tree-compressed-zstd | 3.422 | 3.448 | 2.360 |
| source-tree-file-list | 3.122 | 3.115 | 3.330 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.334 | 1.341 | 2.619 | 2.552 | 1.387 | 2.470 | 0.946 |
| large-literal | 3.292 | 3.179 | 4.739 | 4.652 | 3.499 | 5.139 | 5.449 |
| large-no-match | 3.264 | 3.222 | 4.752 | 4.678 | 3.701 | 5.070 | 7.560 |
| large-literals | 3.473 | 3.423 | 4.900 | 4.828 | 3.721 | 5.822 | 8.947 |
| large-regex | 3.646 | 3.505 | 5.129 | 5.070 | 3.883 | 5.160 | 2.909 |
| common-count-lines | 3.429 | 3.415 | 4.948 | 4.851 | 7.939 | 22.594 | 10.974 |
| common-output | 24.568 | 37.497 | 31.437 | 25.995 | 32.766 | 53.165 | 59.131 |
| common-prefixed-output | 49.539 | 89.269 | 71.252 | 53.537 | 77.719 | 131.952 | 95.431 |
| standard-input | 3.169 | 3.180 | 4.670 | 4.700 | 3.667 | 4.948 | 5.387 |
| tree-one-thread | 2.925 | 2.911 | 4.200 | 4.193 | 2.997 | 6.301 | 2.661 |
| tree-four-threads | 2.517 | 2.524 | 3.865 | 3.843 | 2.648 | 6.382 | — |
| tree-sparse-one-thread | 9.986 | 9.979 | 11.314 | 11.293 | 10.247 | 13.308 | 10.384 |
| tree-sparse-four-threads | 4.991 | 4.987 | 6.319 | 6.310 | 5.243 | 8.940 | — |
| tree-sparse-line-count | 5.057 | 5.081 | 6.456 | 6.477 | 5.286 | 8.485 | — |
| tree-sparse-file-list | 2.516 | 2.536 | 3.823 | 3.876 | 2.606 | 4.537 | — |
| tree-dense-one-thread | 21.088 | 27.884 | 29.207 | 45.750 | 26.612 | 40.561 | 47.439 |
| tree-dense-four-threads | 42.035 | 22.889 | 42.074 | 41.835 | 31.035 | 44.710 | — |
| repo-fn-output | 4.062 | 4.081 | 5.568 | 5.586 | 4.413 | 12.015 | 13.526 |
| repo-fn-file-list | 2.888 | 2.916 | 4.288 | 4.295 | 2.949 | 11.018 | 2.950 |
| repo-fn-line-count | 3.332 | 3.356 | 4.905 | 4.921 | 3.785 | 11.683 | — |
| kujo-source-tree | 3.717 | 3.716 | 5.042 | 5.019 | 3.926 | 9.551 | — |
| tree-compressed-gzip | 2.801 | 2.831 | 4.162 | 4.119 | 3.859 | 20.026 | — |
| tree-compressed-zstd | 2.469 | 2.474 | 3.829 | 3.822 | 2.558 | 27.332 | — |
| fixed-pattern-file-1000 | 1.692 | 1.670 | 2.923 | 2.920 | 5.615 | 8.797 | 1.872 |
| fixed-pattern-file-10000 | 3.266 | 3.287 | 4.712 | 4.734 | 15.798 | 24.726 | 9.456 |
| source-tree-file-list | 3.268 | 3.283 | 4.497 | 4.494 | 3.487 | 4.460 | 3.451 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

The local macOS x64 harness passed 96 tests including split literals,
regexes, binary offsets, stale size hints, appended data and BOMs.
It uses Rust 1.96 with static PCRE2 and locked offline dependencies.
The general walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-18-gpt-6-qualify-adaptive-read-windows-and-numbered-record-carry-costs-against-blood-001`.

- [Raw standard CI benchmark](evidence/count-read-locality-linux.json)
- [Raw controls and traces](evidence/count-read-locality-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
