# Count read locality and regular-file write measurements

[CI run 50307281680](https://github.com/kujolang/kujo/actions/runs/50307281680) compared
optimized `3d22caf4c622a6653caa924afcfe8455e85408e9` with `7d14f16c6f38569cc8b5341ec5035167569e439a` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 12/17 |
| Candidate Kujo rg | 26/26 | 26/26 | 12/17 |
| Prior kujo grep | 7/26 | 24/26 | 10/17 |
| Candidate kujo grep | 6/26 | 24/26 | 10/17 |

Kujo rg gained `tree-dense-four-threads` and lost none against Blood
on this runner. Blood led or tied on none.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 129.360 | 129.757 | 136.379 |
| tree-four-threads | 1.280 | 1.334 | 1.489 |
| tree-dense-one-thread | 55.535 | 58.611 | 59.209 |
| tree-dense-four-threads | 58.936 | 56.322 | 58.533 |
| startup | 0.557 | 0.594 | 0.640 |
| large-literal | 2.451 | 2.545 | 2.653 |
| large-no-match | 2.132 | 2.154 | 2.512 |
| large-regex | 2.462 | 2.549 | 2.794 |
| common-count-lines | 2.470 | 2.668 | 5.975 |
| repo-fn-output | 2.199 | 2.271 | 2.451 |
| repo-fn-file-list | 1.402 | 1.498 | 1.501 |
| tree-compressed-gzip | 1.509 | 1.556 | 2.380 |
| tree-compressed-zstd | 1.242 | 1.278 | 1.331 |
| tree-sparse-one-thread | 2.540 | 2.566 | 2.896 |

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
| common-prefixed-output | 8.289 | 7.78 | 7.236 |
| tree-dense-one-thread | 3.596 | 3.778 | 3.11 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 49.739 | 5.869 |
| regular | kujo-rg | 50.034 | 5.949 |
| regular | bgrep | 52.311 | 8.345 |
| tmpfs | prior-kujo-rg | 3.795 | 3.753 |
| tmpfs | kujo-rg | 3.810 | 3.756 |
| tmpfs | bgrep | 6.213 | 6.184 |
| discard | prior-kujo-rg | 1.722 | 1.686 |
| discard | kujo-rg | 1.738 | 1.713 |
| discard | bgrep | 3.749 | 3.714 |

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
| large-literal | 1 | 2.250 | 2.256 | -0.27% | 2.451 | 2.545 | -3.83% |
| large-literal | 2 | 2.308 | 2.292 | 0.69% | 2.500 | 2.489 | 0.45% |
| large-literal | 3 | 1.387 | 1.437 | -3.60% | 1.566 | 1.617 | -3.23% |
| common-prefixed-output | 1 | 17.681 | 17.657 | 0.14% | 129.360 | 129.757 | -0.31% |
| common-prefixed-output | 2 | 17.250 | 17.408 | -0.92% | 129.427 | 129.605 | -0.14% |
| common-prefixed-output | 3 | 16.901 | 16.692 | 1.24% | 129.450 | 129.415 | 0.03% |
| tree-dense-one-thread | 1 | 7.519 | 7.519 | 0.00% | 55.535 | 58.611 | -5.54% |
| tree-dense-one-thread | 2 | 6.491 | 6.517 | -0.40% | 51.656 | 58.667 | -13.57% |
| tree-dense-one-thread | 3 | 6.951 | 7.024 | -1.05% | 52.104 | 57.917 | -11.16% |

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.594 | 0.640 | 7.08% | -5.44% | 6.20% | 6.20% |
| large-literal | 2.545 | 2.653 | 4.09% | 6.85% | -1.07% | 4.09% |
| large-no-match | 2.154 | 2.512 | 14.24% | 10.70% | 16.78% | 14.24% |
| large-literals | 2.364 | 2.649 | 10.77% | 5.93% | 15.64% | 10.77% |
| large-regex | 2.549 | 2.794 | 8.79% | 11.05% | 8.06% | 8.79% |
| common-count-lines | 2.668 | 5.975 | 55.34% | 56.85% | 64.88% | 56.85% |
| common-output | 65.704 | 69.679 | 5.70% | 4.18% | 6.82% | 5.70% |
| common-prefixed-output | 129.757 | 136.379 | 4.86% | 5.67% | 6.95% | 5.67% |
| standard-input | 2.453 | 2.843 | 13.72% | 13.80% | 11.49% | 13.72% |
| tree-one-thread | 1.183 | 1.272 | 7.00% | 2.89% | 4.77% | 4.77% |
| tree-four-threads | 1.334 | 1.489 | 10.42% | 6.59% | 6.99% | 6.99% |
| tree-sparse-one-thread | 2.566 | 2.896 | 11.40% | 10.79% | 10.68% | 10.79% |
| tree-sparse-four-threads | 1.659 | 1.800 | 7.83% | 10.08% | 12.22% | 10.08% |
| tree-sparse-line-count | 1.697 | 1.902 | 10.78% | 11.61% | 9.78% | 10.78% |
| tree-sparse-file-list | 1.248 | 1.293 | 3.46% | 7.29% | 4.66% | 4.66% |
| tree-dense-one-thread | 58.611 | 59.209 | 1.01% | -2.38% | 2.94% | 1.01% |
| tree-dense-four-threads | 56.322 | 58.533 | 3.78% | 3.39% | 3.91% | 3.78% |
| repo-fn-output | 2.271 | 2.451 | 7.34% | 4.15% | 4.40% | 4.40% |
| repo-fn-file-list | 1.498 | 1.501 | 0.17% | 0.29% | -0.30% | 0.17% |
| repo-fn-line-count | 1.623 | 1.751 | 7.33% | 9.48% | 8.07% | 8.07% |
| kujo-source-tree | 1.675 | 1.755 | 4.58% | 4.12% | 4.79% | 4.58% |
| tree-compressed-gzip | 1.556 | 2.380 | 34.64% | 35.63% | 28.88% | 34.64% |
| tree-compressed-zstd | 1.278 | 1.331 | 3.96% | 4.91% | 6.15% | 4.91% |
| fixed-pattern-file-1000 | 0.876 | 2.463 | 64.45% | 65.46% | 63.97% | 64.45% |
| fixed-pattern-file-10000 | 1.746 | 7.400 | 76.40% | 76.07% | 76.23% | 76.23% |
| source-tree-file-list | 1.579 | 1.752 | 9.85% | 8.89% | 10.30% | 9.85% |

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
| repo-fn-output | 391 / 18 | 391 / 17 | 4 / 205 |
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
| startup | 0.594 | 0.640 | 7.08% | 1.08× | -6.76% | 0.980–1.199 |
| large-literal | 2.545 | 2.653 | 4.09% | 1.04× | -3.83% | 0.970–1.233 |
| large-no-match | 2.154 | 2.512 | 14.24% | 1.17× | -1.06% | 0.949–1.124 |
| large-literals | 2.364 | 2.649 | 10.77% | 1.12× | 1.52% | 0.944–1.037 |
| large-regex | 2.549 | 2.794 | 8.79% | 1.10× | -3.52% | 0.969–1.225 |
| common-count-lines | 2.668 | 5.975 | 55.34% | 2.24× | -8.03% | 0.944–1.173 |
| common-output | 65.704 | 69.679 | 5.70% | 1.06× | -0.19% | 0.953–1.030 |
| common-prefixed-output | 129.757 | 136.379 | 4.86% | 1.05× | -0.31% | 1.000–1.024 |
| standard-input | 2.453 | 2.843 | 13.72% | 1.16× | -0.72% | 0.969–1.053 |
| tree-one-thread | 1.183 | 1.272 | 7.00% | 1.08× | -1.96% | 0.942–1.057 |
| tree-four-threads | 1.334 | 1.489 | 10.42% | 1.12× | -4.20% | 0.980–1.077 |
| tree-sparse-one-thread | 2.566 | 2.896 | 11.40% | 1.13× | -1.00% | 0.982–1.037 |
| tree-sparse-four-threads | 1.659 | 1.800 | 7.83% | 1.08× | -2.98% | 0.981–1.073 |
| tree-sparse-line-count | 1.697 | 1.902 | 10.78% | 1.12× | -4.33% | 0.968–1.071 |
| tree-sparse-file-list | 1.248 | 1.293 | 3.46% | 1.04× | -2.48% | 0.976–1.041 |
| tree-dense-one-thread | 58.611 | 59.209 | 1.01% | 1.01× | -5.54% | 1.018–1.113 |
| tree-dense-four-threads | 56.322 | 58.533 | 3.78% | 1.04× | 4.43% | 0.945–1.043 |
| repo-fn-output | 2.271 | 2.451 | 7.34% | 1.08× | -3.29% | 0.680–1.088 |
| repo-fn-file-list | 1.498 | 1.501 | 0.17% | 1.00× | -6.85% | 0.992–1.116 |
| repo-fn-line-count | 1.623 | 1.751 | 7.33% | 1.08× | -4.56% | 0.977–1.084 |
| kujo-source-tree | 1.675 | 1.755 | 4.58% | 1.05× | -2.52% | 0.987–1.074 |
| tree-compressed-gzip | 1.556 | 2.380 | 34.64% | 1.53× | -3.08% | 0.948–1.091 |
| tree-compressed-zstd | 1.278 | 1.331 | 3.96% | 1.04× | -2.96% | 0.935–1.126 |
| fixed-pattern-file-1000 | 0.876 | 2.463 | 64.45% | 2.81× | -0.88% | 0.919–1.077 |
| fixed-pattern-file-10000 | 1.746 | 7.400 | 76.40% | 4.24× | 0.22% | 0.915–1.091 |
| source-tree-file-list | 1.579 | 1.752 | 9.85% | 1.11× | -3.51% | 0.976–1.090 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 1.209 | 1.221 | 1.262 | 0.967–1.078 |
| tree-four-threads | 0.963 | 0.922 | 1.009 | 0.919–1.007 |
| tree-one-thread | 1.316 | 0.991 | 1.026 | 0.416–1.150 |
| tree-sparse-one-thread | 2.679 | 2.275 | 2.581 | 0.837–0.870 |
| tree-sparse-four-threads | 1.584 | 1.446 | 1.629 | 0.892–0.926 |
| tree-sparse-line-count | 1.652 | 1.515 | 1.714 | 0.874–0.934 |
| kujo-source-tree | 1.503 | 1.423 | 1.479 | 0.891–0.996 |
| source-tree-file-list | 1.292 | 1.203 | 1.361 | 0.897–0.997 |
| tree-dense-four-threads | 57.982 | 58.372 | 58.227 | 0.968–1.052 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 119.441 | 15.623 |
| regular | kujo-rg | 119.479 | 16.104 |
| regular | bgrep | 120.563 | 21.621 |
| tmpfs | prior-kujo-rg | 8.772 | 8.706 |
| tmpfs | kujo-rg | 8.879 | 8.815 |
| tmpfs | bgrep | 14.856 | 14.760 |
| discard | prior-kujo-rg | 3.568 | 3.530 |
| discard | kujo-rg | 3.606 | 3.574 |
| discard | bgrep | 8.574 | 8.532 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.356 | 1.372 | 1.419 |
| large-no-match | 1.271 | 1.298 | 1.490 |
| large-regex | 1.618 | 1.634 | 1.774 |
| common-prefixed-output | 14.134 | 14.076 | 19.840 |
| tree-one-thread | 0.772 | 0.773 | 0.844 |
| tree-four-threads | 1.282 | 1.299 | 1.453 |
| tree-sparse-one-thread | 2.070 | 2.093 | 2.364 |
| tree-sparse-four-threads | 3.351 | 3.360 | 3.796 |
| tree-sparse-line-count | 3.389 | 3.403 | 3.880 |
| tree-dense-one-thread | 6.012 | 6.135 | 8.506 |
| tree-dense-four-threads | 9.619 | 9.860 | 8.827 |
| repo-fn-output | 2.889 | 2.846 | 2.871 |
| repo-fn-file-list | 1.446 | 1.438 | 1.623 |
| kujo-source-tree | 1.186 | 1.181 | 1.245 |
| tree-compressed-gzip | 1.851 | 1.849 | 1.634 |
| tree-compressed-zstd | 1.313 | 1.315 | 0.909 |
| source-tree-file-list | 0.955 | 0.957 | 1.083 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.557 | 0.594 | 1.260 | 1.238 | 0.640 | 1.296 | 0.390 |
| large-literal | 2.451 | 2.545 | 3.464 | 3.424 | 2.653 | 3.800 | 4.317 |
| large-no-match | 2.132 | 2.154 | 3.077 | 3.004 | 2.512 | 3.180 | 5.527 |
| large-literals | 2.400 | 2.364 | 3.355 | 3.347 | 2.649 | 3.918 | 5.312 |
| large-regex | 2.462 | 2.549 | 3.550 | 3.606 | 2.794 | 3.348 | 2.124 |
| common-count-lines | 2.470 | 2.668 | 3.539 | 3.390 | 5.975 | 12.219 | 7.014 |
| common-output | 65.580 | 65.704 | 65.781 | 66.452 | 69.679 | 78.518 | 71.826 |
| common-prefixed-output | 129.360 | 129.757 | 129.471 | 129.789 | 136.379 | 159.448 | 149.533 |
| standard-input | 2.435 | 2.453 | 3.377 | 3.325 | 2.843 | 3.777 | 4.242 |
| tree-one-thread | 1.160 | 1.183 | 1.840 | 1.884 | 1.272 | 2.421 | 1.053 |
| tree-four-threads | 1.280 | 1.334 | 2.106 | 2.123 | 1.489 | 3.147 | — |
| tree-sparse-one-thread | 2.540 | 2.566 | 3.320 | 3.246 | 2.896 | 3.789 | 2.533 |
| tree-sparse-four-threads | 1.611 | 1.659 | 2.228 | 2.189 | 1.800 | 4.541 | — |
| tree-sparse-line-count | 1.626 | 1.697 | 2.489 | 2.372 | 1.902 | 4.644 | — |
| tree-sparse-file-list | 1.218 | 1.248 | 1.918 | 1.894 | 1.293 | 2.955 | — |
| tree-dense-one-thread | 55.535 | 58.611 | 57.131 | 59.429 | 59.209 | 67.549 | 65.398 |
| tree-dense-four-threads | 58.936 | 56.322 | 59.094 | 58.927 | 58.533 | 62.398 | — |
| repo-fn-output | 2.199 | 2.271 | 3.076 | 3.207 | 2.451 | 7.185 | 9.117 |
| repo-fn-file-list | 1.402 | 1.498 | 2.275 | 2.262 | 1.501 | 6.379 | 1.285 |
| repo-fn-line-count | 1.552 | 1.623 | 2.386 | 2.323 | 1.751 | 6.541 | — |
| kujo-source-tree | 1.634 | 1.675 | 2.495 | 2.373 | 1.755 | 5.102 | — |
| tree-compressed-gzip | 1.509 | 1.556 | 2.274 | 2.258 | 2.380 | 9.755 | — |
| tree-compressed-zstd | 1.242 | 1.278 | 2.049 | 2.002 | 1.331 | 11.619 | — |
| fixed-pattern-file-1000 | 0.868 | 0.876 | 1.523 | 1.539 | 2.463 | 4.425 | 0.895 |
| fixed-pattern-file-10000 | 1.750 | 1.746 | 2.544 | 2.566 | 7.400 | 11.956 | 5.159 |
| source-tree-file-list | 1.526 | 1.579 | 2.452 | 2.379 | 1.752 | 2.251 | 1.629 |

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

- [Raw standard CI benchmark](evidence/count-read-locality-repeat-linux.json)
- [Raw controls and traces](evidence/count-read-locality-repeat-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
