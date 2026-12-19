# Fresh and reused regular-file output

[CI run 50332616610](https://github.com/kujolang/kujo/actions/runs/50332616610) compared
optimized `0675e97e7c2d4a90dc695e5301f76c1333acb355` with `315042b86ab5146e36ee2e6ff607d2abfadd2335` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 14/17 |
| Candidate Kujo rg | 23/26 | 25/26 | 14/17 |
| Prior kujo grep | 7/26 | 21/26 | 10/17 |
| Candidate kujo grep | 7/26 | 21/26 | 10/17 |

Kujo rg gained none and lost `common-prefixed-output`, `kujo-source-tree` against Blood
on this runner. Blood led or tied on `common-prefixed-output`, `repo-fn-file-list`, `kujo-source-tree`.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 150.229 | 229.729 | 180.476 |
| tree-four-threads | 2.155 | 2.213 | 2.271 |
| tree-dense-one-thread | 64.287 | 65.718 | 68.811 |
| tree-dense-four-threads | 65.625 | 66.828 | 67.443 |
| startup | 1.139 | 1.158 | 1.199 |
| large-literal | 3.586 | 3.659 | 3.668 |
| large-no-match | 3.278 | 3.443 | 3.657 |
| large-regex | 3.724 | 3.858 | 3.933 |
| common-count-lines | 3.923 | 3.832 | 7.506 |
| repo-fn-output | 3.660 | 3.826 | 3.958 |
| repo-fn-file-list | 2.723 | 2.856 | 2.711 |
| tree-compressed-gzip | 2.478 | 2.504 | 3.355 |
| tree-compressed-zstd | 2.172 | 2.301 | 2.336 |
| tree-sparse-one-thread | 8.894 | 9.006 | 9.255 |

## Final qualification

The three standard suites scored 23, 23 and 24 against Blood.
The earlier build scored 25, 25 and 26. The [Linux job](https://github.com/kujolang/kujo/actions/runs/50332616610/job/155263997197)
reported identical SHA-256 hashes for the two standalone binaries
(`a184f4ad0ef187f9f260cc17b39eaf196dd286c395ed8bdbe7e1247c2e013265`).
See the [prior launch experiment](output-launch-control.md).
The current evidence does not support a consistent sweep.

The [supplemental run](evidence/fresh-output-control-supplement.json)
scored 22/26. It used the same 26 workloads and tools after the three
standard passes. With `--fresh-output` the harness unlinks its own
previous output before starting each timer. The new file is created and
written inside the measurement. The percentages compare the three-pass
median saving with a single independent control. They cannot isolate
truncation from all scheduling or run-order effects. Neither results nor
timings from the control enter the standard scores.

| Workload | Standard saved | Fresh saved |
| --- | ---: | ---: |
| startup | 2.37% | 3.39% |
| large-literal | -0.05% | -0.13% |
| large-no-match | 5.85% | 6.52% |
| large-literals | 3.77% | 7.06% |
| large-regex | 1.90% | 4.05% |
| common-count-lines | 48.04% | 50.66% |
| common-output | 4.84% | 23.62% |
| common-prefixed-output | 5.51% | 24.29% |
| standard-input | 7.99% | 6.55% |
| tree-one-thread | 1.11% | -0.15% |
| tree-four-threads | 2.52% | 3.80% |
| tree-sparse-one-thread | 2.58% | -0.50% |
| tree-sparse-four-threads | 1.83% | 1.78% |
| tree-sparse-line-count | 1.10% | 1.66% |
| tree-sparse-file-list | 3.59% | 2.43% |
| tree-dense-one-thread | 5.18% | 21.99% |
| tree-dense-four-threads | 3.82% | 15.28% |
| repo-fn-output | 3.33% | 2.47% |
| repo-fn-file-list | -0.99% | -1.43% |
| repo-fn-line-count | 5.97% | 6.48% |
| kujo-source-tree | 0.06% | 1.06% |
| tree-compressed-gzip | 25.36% | 28.07% |
| tree-compressed-zstd | 1.48% | 1.53% |
| fixed-pattern-file-1000 | 66.29% | 69.11% |
| fixed-pattern-file-10000 | 77.37% | 78.12% |
| source-tree-file-list | 6.36% | 4.87% |

## Implementation and scope

This run keeps the production scanner from [the paired baseline](count-read-locality.md).
Only a scanner regression test differs under src. Both builds use the same
doubling algorithm. Differences between them indicate measurement
variability and cannot establish an implementation speedup.

The rejected exact-prefix scanner won 148 of 156 comparisons against
Blood across [two](record-prefix.md) [runners](record-prefix-repeat.md).
The paired prior scanner won 155. It beat Blood in five complete sweeps
and lost once on compressed Zstandard search. All output workloads
on both runners favored the retained scanner over Blood in every pass.
The following scores are a new qualification of the retained code.

### Time through process launch

Every end-to-end score includes the time through return from posix_spawn,
including opening and truncating the output file. That interval can include
scheduling delay. It is not a direct measure of truncation alone. All
columns are independent sample medians. Times are in milliseconds.

| Pass | Workload | Tool | Wall | Through spawn | After spawn | CPU | Voluntary switches |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | common-output | before_kujo_rg | 75.959 | 58.031 | 18.321 | 21.635 | 4.000 |
| 1 | common-output | kujo_rg | 75.551 | 57.118 | 18.142 | 21.502 | 4.000 |
| 1 | common-output | bgrep | 81.168 | 58.109 | 23.057 | 26.320 | 4.000 |
| 1 | common-prefixed-output | before_kujo_rg | 150.229 | 31.198 | 118.658 | 39.804 | 5.000 |
| 1 | common-prefixed-output | kujo_rg | 229.729 | 31.491 | 119.744 | 40.328 | 5.000 |
| 1 | common-prefixed-output | bgrep | 180.476 | 31.439 | 129.052 | 48.617 | 5.000 |
| 1 | tree-dense-one-thread | before_kujo_rg | 64.287 | 48.695 | 15.437 | 18.535 | 4.000 |
| 1 | tree-dense-one-thread | kujo_rg | 65.718 | 50.423 | 15.698 | 18.800 | 4.000 |
| 1 | tree-dense-one-thread | bgrep | 68.811 | 50.295 | 18.729 | 21.879 | 4.000 |
| 1 | tree-dense-four-threads | before_kujo_rg | 65.625 | 49.289 | 16.380 | 25.993 | 29.000 |
| 1 | tree-dense-four-threads | kujo_rg | 66.828 | 50.810 | 16.631 | 26.561 | 29.000 |
| 1 | tree-dense-four-threads | bgrep | 67.443 | 48.928 | 18.516 | 21.860 | 4.000 |
| 2 | common-output | before_kujo_rg | 74.184 | 56.346 | 17.954 | 21.247 | 4.000 |
| 2 | common-output | kujo_rg | 78.493 | 60.258 | 18.127 | 21.631 | 4.000 |
| 2 | common-output | bgrep | 79.995 | 57.375 | 22.619 | 25.976 | 4.000 |
| 2 | common-prefixed-output | before_kujo_rg | 140.699 | 21.827 | 118.985 | 39.445 | 4.000 |
| 2 | common-prefixed-output | kujo_rg | 150.223 | 31.376 | 118.963 | 39.960 | 4.000 |
| 2 | common-prefixed-output | bgrep | 159.761 | 31.192 | 128.236 | 48.107 | 4.000 |
| 2 | tree-dense-one-thread | before_kujo_rg | 62.459 | 47.461 | 14.648 | 17.603 | 4.000 |
| 2 | tree-dense-one-thread | kujo_rg | 58.716 | 44.045 | 14.800 | 17.760 | 4.000 |
| 2 | tree-dense-one-thread | bgrep | 61.921 | 43.552 | 18.401 | 21.439 | 4.000 |
| 2 | tree-dense-four-threads | before_kujo_rg | 59.946 | 44.084 | 16.001 | 25.215 | 28.000 |
| 2 | tree-dense-four-threads | kujo_rg | 61.475 | 45.139 | 16.072 | 25.879 | 29.000 |
| 2 | tree-dense-four-threads | bgrep | 63.919 | 45.533 | 18.386 | 21.591 | 4.000 |
| 3 | common-output | before_kujo_rg | 76.472 | 58.582 | 17.916 | 21.131 | 4.000 |
| 3 | common-output | kujo_rg | 77.037 | 58.642 | 18.021 | 21.281 | 4.000 |
| 3 | common-output | bgrep | 80.953 | 58.454 | 22.713 | 26.044 | 4.000 |
| 3 | common-prefixed-output | before_kujo_rg | 150.422 | 31.042 | 119.278 | 39.300 | 4.000 |
| 3 | common-prefixed-output | kujo_rg | 150.712 | 31.356 | 120.258 | 39.553 | 4.000 |
| 3 | common-prefixed-output | bgrep | 159.496 | 31.044 | 128.749 | 47.581 | 4.000 |
| 3 | tree-dense-one-thread | before_kujo_rg | 62.267 | 47.870 | 14.410 | 17.336 | 4.000 |
| 3 | tree-dense-one-thread | kujo_rg | 58.042 | 43.406 | 14.627 | 17.572 | 4.000 |
| 3 | tree-dense-one-thread | bgrep | 64.149 | 46.078 | 18.162 | 21.207 | 4.000 |
| 3 | tree-dense-four-threads | before_kujo_rg | 59.982 | 44.245 | 16.058 | 25.512 | 28.000 |
| 3 | tree-dense-four-threads | kujo_rg | 59.847 | 43.551 | 16.223 | 25.718 | 29.000 |
| 3 | tree-dense-four-threads | bgrep | 62.762 | 44.336 | 18.471 | 21.658 | 4.000 |

### Independent fresh-file control

The ordinary focused replay opens an existing output file with truncation.
The second replay removes the previous destination before each timed
invocation. All three executables still open, create and write the same
regular file path. The control verifies record digests on the first
warmup, checks the size and status each time and uses 11 samples after
two warmups. Its measurements are separate from the 26 scores.
Scheduling, phase and filesystem effects can also vary between replays.

| Workload | Tool | Reused wall ms | Reused CPU ms | Fresh wall ms | Fresh CPU ms |
| --- | --- | ---: | ---: | ---: | ---: |
| common-prefixed-output | prior-kujo-rg | 142.911 | 37.044 | 25.737 | 25.517 |
| common-prefixed-output | kujo-rg | 136.957 | 36.865 | 25.906 | 25.663 |
| common-prefixed-output | bgrep | 143.655 | 45.126 | 34.919 | 34.676 |
| tree-dense-one-thread | prior-kujo-rg | 63.101 | 16.582 | 12.290 | 12.106 |
| tree-dense-one-thread | kujo-rg | 63.297 | 16.660 | 12.443 | 12.246 |
| tree-dense-one-thread | bgrep | 64.242 | 20.332 | 16.096 | 15.901 |
| tree-dense-four-threads | prior-kujo-rg | 59.015 | 24.578 | 12.903 | 18.659 |
| tree-dense-four-threads | kujo-rg | 62.381 | 24.940 | 13.102 | 18.778 |
| tree-dense-four-threads | bgrep | 62.410 | 20.917 | 15.623 | 15.466 |

### Elapsed time in write and writev

Each cell sums milliseconds across threads in one separate
`strace -f -c -w` replay, including blocking and tracing overhead.
These include all descriptors. The replay checks the output digest.
These times do not enter the score or isolate filesystem latency.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 21.137 | 20.875 | 19.905 |
| tree-dense-one-thread | 9.566 | 9.086 | 8.857 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 60.234 | 17.041 |
| regular | kujo-rg | 60.314 | 17.125 |
| regular | bgrep | 63.895 | 20.540 |
| tmpfs | prior-kujo-rg | 10.236 | 10.093 |
| tmpfs | kujo-rg | 10.389 | 10.217 |
| tmpfs | bgrep | 14.107 | 13.978 |
| discard | prior-kujo-rg | 3.576 | 3.496 |
| discard | kujo-rg | 3.639 | 3.565 |
| discard | bgrep | 6.678 | 6.571 |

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
| large-literal | 1 | 3.388 | 3.449 | -1.80% | 3.586 | 3.659 | -2.03% |
| large-literal | 2 | 3.251 | 3.265 | -0.43% | 3.458 | 3.502 | -1.26% |
| large-literal | 3 | 3.578 | 3.592 | -0.39% | 3.790 | 3.811 | -0.53% |
| common-prefixed-output | 1 | 39.804 | 40.328 | -1.32% | 150.229 | 229.729 | -52.92% |
| common-prefixed-output | 2 | 39.445 | 39.960 | -1.31% | 140.699 | 150.223 | -6.77% |
| common-prefixed-output | 3 | 39.300 | 39.553 | -0.64% | 150.422 | 150.712 | -0.19% |
| tree-dense-one-thread | 1 | 18.535 | 18.800 | -1.43% | 64.287 | 65.718 | -2.23% |
| tree-dense-one-thread | 2 | 17.603 | 17.760 | -0.89% | 62.459 | 58.716 | 5.99% |
| tree-dense-one-thread | 3 | 17.336 | 17.572 | -1.36% | 62.267 | 58.042 | 6.78% |

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.158 | 1.199 | 3.39% | 1.05% | 2.37% | 2.37% |
| large-literal | 3.659 | 3.668 | 0.24% | -0.20% | -0.05% | -0.05% |
| large-no-match | 3.443 | 3.657 | 5.85% | 7.18% | 5.11% | 5.85% |
| large-literals | 3.762 | 3.910 | 3.77% | 4.95% | 1.68% | 3.77% |
| large-regex | 3.858 | 3.933 | 1.90% | 6.29% | 1.34% | 1.90% |
| common-count-lines | 3.832 | 7.506 | 48.95% | 45.30% | 48.04% | 48.04% |
| common-output | 75.551 | 81.168 | 6.92% | 1.88% | 4.84% | 4.84% |
| common-prefixed-output | 229.729 | 180.476 | -27.29% | 5.97% | 5.51% | 5.51% |
| standard-input | 3.612 | 3.926 | 7.99% | 2.65% | 9.34% | 7.99% |
| tree-one-thread | 2.661 | 2.668 | 0.24% | 1.11% | 2.21% | 1.11% |
| tree-four-threads | 2.213 | 2.271 | 2.52% | 2.01% | 4.23% | 2.52% |
| tree-sparse-one-thread | 9.006 | 9.255 | 2.70% | 0.50% | 2.58% | 2.58% |
| tree-sparse-four-threads | 4.409 | 4.491 | 1.83% | 1.78% | 2.26% | 1.83% |
| tree-sparse-line-count | 4.418 | 4.472 | 1.21% | 0.57% | 1.10% | 1.10% |
| tree-sparse-file-list | 2.214 | 2.277 | 2.78% | 3.59% | 3.91% | 3.59% |
| tree-dense-one-thread | 65.718 | 68.811 | 4.50% | 5.18% | 9.52% | 5.18% |
| tree-dense-four-threads | 66.828 | 67.443 | 0.91% | 3.82% | 4.64% | 3.82% |
| repo-fn-output | 3.826 | 3.958 | 3.33% | 5.48% | 2.11% | 3.33% |
| repo-fn-file-list | 2.856 | 2.711 | -5.33% | -0.99% | -0.77% | -0.99% |
| repo-fn-line-count | 2.961 | 3.149 | 5.97% | 7.98% | 4.41% | 5.97% |
| kujo-source-tree | 3.711 | 3.669 | -1.16% | 0.81% | 0.06% | 0.06% |
| tree-compressed-gzip | 2.504 | 3.355 | 25.36% | 22.76% | 26.83% | 25.36% |
| tree-compressed-zstd | 2.301 | 2.336 | 1.48% | -0.88% | 2.91% | 1.48% |
| fixed-pattern-file-1000 | 1.568 | 4.816 | 67.43% | 65.66% | 66.29% | 66.29% |
| fixed-pattern-file-10000 | 2.890 | 12.769 | 77.37% | 77.00% | 77.39% | 77.37% |
| source-tree-file-list | 3.059 | 3.168 | 3.42% | 6.75% | 6.36% | 6.36% |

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
| large-literal | 138 / 5 | 138 / 5 | 4 / 70 |
| large-no-match | 72 / 5 | 72 / 5 | 4 / 70 |
| large-regex | 138 / 11 | 138 / 11 | 4 / 70 |
| repo-fn-output | 391 / 18 | 391 / 18 | 4 / 205 |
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
| startup | 1.158 | 1.199 | 3.39% | 1.04× | -1.73% | 0.989–1.044 |
| large-literal | 3.659 | 3.668 | 0.24% | 1.00× | -2.03% | 0.989–1.031 |
| large-no-match | 3.443 | 3.657 | 5.85% | 1.06× | -5.05% | 1.007–1.082 |
| large-literals | 3.762 | 3.910 | 3.77% | 1.04× | -0.51% | 0.955–1.038 |
| large-regex | 3.858 | 3.933 | 1.90% | 1.02× | -3.61% | 0.949–1.094 |
| common-count-lines | 3.832 | 7.506 | 48.95% | 1.96× | 2.32% | 0.968–1.016 |
| common-output | 75.551 | 81.168 | 6.92% | 1.07× | 0.54% | 0.895–1.034 |
| common-prefixed-output | 229.729 | 180.476 | -27.29% | 0.79× | -52.92% | 0.937–2.260 |
| standard-input | 3.612 | 3.926 | 7.99% | 1.09× | -1.51% | 0.991–1.048 |
| tree-one-thread | 2.661 | 2.668 | 0.24% | 1.00× | -1.17% | 0.989–1.058 |
| tree-four-threads | 2.213 | 2.271 | 2.52% | 1.03× | -2.73% | 1.004–1.033 |
| tree-sparse-one-thread | 9.006 | 9.255 | 2.70% | 1.03× | -1.25% | 0.985–1.065 |
| tree-sparse-four-threads | 4.409 | 4.491 | 1.83% | 1.02× | -3.40% | 1.012–1.041 |
| tree-sparse-line-count | 4.418 | 4.472 | 1.21% | 1.01× | -0.57% | 0.990–1.030 |
| tree-sparse-file-list | 2.214 | 2.277 | 2.78% | 1.03× | -1.26% | 0.970–1.048 |
| tree-dense-one-thread | 65.718 | 68.811 | 4.50% | 1.05× | -2.23% | 0.943–1.049 |
| tree-dense-four-threads | 66.828 | 67.443 | 0.91% | 1.01× | -1.83% | 0.992–1.389 |
| repo-fn-output | 3.826 | 3.958 | 3.33% | 1.03× | -4.53% | 1.005–1.061 |
| repo-fn-file-list | 2.856 | 2.711 | -5.33% | 0.95× | -4.89% | 1.010–1.192 |
| repo-fn-line-count | 2.961 | 3.149 | 5.97% | 1.06× | -3.93% | 0.998–1.077 |
| kujo-source-tree | 3.711 | 3.669 | -1.16% | 0.99× | -5.42% | 1.001–1.083 |
| tree-compressed-gzip | 2.504 | 3.355 | 25.36% | 1.34× | -1.04% | 0.948–1.048 |
| tree-compressed-zstd | 2.301 | 2.336 | 1.48% | 1.01× | -5.95% | 1.020–1.094 |
| fixed-pattern-file-1000 | 1.568 | 4.816 | 67.43% | 3.07× | -1.99% | 0.995–1.043 |
| fixed-pattern-file-10000 | 2.890 | 12.769 | 77.37% | 4.42× | -3.71% | 0.981–1.067 |
| source-tree-file-list | 3.059 | 3.168 | 3.42% | 1.04× | -1.72% | 0.920–1.036 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 2.636 | 2.494 | 2.582 | 0.898–1.002 |
| tree-four-threads | 2.205 | 2.124 | 2.233 | 0.939–0.987 |
| tree-one-thread | 2.745 | 2.527 | 2.570 | 0.915–0.951 |
| tree-sparse-one-thread | 10.247 | 9.061 | 9.089 | 0.866–0.898 |
| tree-sparse-four-threads | 4.585 | 4.243 | 4.400 | 0.907–0.950 |
| tree-sparse-line-count | 4.577 | 4.332 | 4.400 | 0.765–0.975 |
| kujo-source-tree | 3.611 | 3.438 | 3.452 | 0.916–0.978 |
| source-tree-file-list | 3.274 | 2.996 | 3.209 | 0.905–0.953 |
| tree-dense-four-threads | 59.732 | 60.475 | 67.849 | 0.941–1.116 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 140.187 | 37.139 |
| regular | kujo-rg | 137.041 | 37.719 |
| regular | bgrep | 147.051 | 45.459 |
| tmpfs | prior-kujo-rg | 22.026 | 21.833 |
| tmpfs | kujo-rg | 22.179 | 21.949 |
| tmpfs | bgrep | 31.038 | 30.835 |
| discard | prior-kujo-rg | 7.619 | 7.496 |
| discard | kujo-rg | 7.792 | 7.651 |
| discard | bgrep | 15.241 | 15.085 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.574 | 3.652 | 3.728 |
| large-no-match | 3.392 | 3.460 | 3.681 |
| large-regex | 3.614 | 3.746 | 3.904 |
| common-prefixed-output | 37.044 | 36.865 | 45.126 |
| tree-one-thread | 2.356 | 2.368 | 2.410 |
| tree-four-threads | 3.512 | 3.504 | 3.558 |
| tree-sparse-one-thread | 8.701 | 8.775 | 8.721 |
| tree-sparse-four-threads | 12.169 | 12.227 | 12.186 |
| tree-sparse-line-count | 12.317 | 12.382 | 12.277 |
| tree-dense-one-thread | 16.582 | 16.660 | 20.332 |
| tree-dense-four-threads | 24.578 | 24.940 | 20.917 |
| repo-fn-output | 6.408 | 6.513 | 6.283 |
| repo-fn-file-list | 3.717 | 3.702 | 3.886 |
| kujo-source-tree | 3.310 | 3.271 | 3.381 |
| tree-compressed-gzip | 3.784 | 3.814 | 3.121 |
| tree-compressed-zstd | 2.922 | 2.976 | 2.070 |
| source-tree-file-list | 2.847 | 2.839 | 3.036 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.139 | 1.158 | 2.310 | 2.298 | 1.199 | 2.166 | 0.794 |
| large-literal | 3.586 | 3.659 | 5.040 | 5.074 | 3.668 | 4.986 | 5.671 |
| large-no-match | 3.278 | 3.443 | 4.706 | 4.850 | 3.657 | 4.693 | 7.261 |
| large-literals | 3.743 | 3.762 | 5.248 | 5.243 | 3.910 | 5.598 | 8.408 |
| large-regex | 3.724 | 3.858 | 5.331 | 5.293 | 3.933 | 4.875 | 3.337 |
| common-count-lines | 3.923 | 3.832 | 5.335 | 5.275 | 7.506 | 16.130 | 9.458 |
| common-output | 75.959 | 75.551 | 79.510 | 77.625 | 81.168 | 96.345 | 89.815 |
| common-prefixed-output | 150.229 | 229.729 | 150.170 | 150.309 | 180.476 | 226.862 | 240.503 |
| standard-input | 3.558 | 3.612 | 5.001 | 5.043 | 3.926 | 5.079 | 5.511 |
| tree-one-thread | 2.631 | 2.661 | 3.908 | 3.959 | 2.668 | 5.663 | 2.393 |
| tree-four-threads | 2.155 | 2.213 | 3.428 | 3.482 | 2.271 | 5.796 | — |
| tree-sparse-one-thread | 8.894 | 9.006 | 10.215 | 10.214 | 9.255 | 12.100 | 9.308 |
| tree-sparse-four-threads | 4.264 | 4.409 | 5.632 | 5.677 | 4.491 | 8.240 | — |
| tree-sparse-line-count | 4.393 | 4.418 | 5.710 | 5.722 | 4.472 | 8.124 | — |
| tree-sparse-file-list | 2.186 | 2.214 | 3.421 | 3.468 | 2.277 | 4.273 | — |
| tree-dense-one-thread | 64.287 | 65.718 | 65.315 | 62.466 | 68.811 | 80.936 | 77.727 |
| tree-dense-four-threads | 65.625 | 66.828 | 66.981 | 65.774 | 67.443 | 68.960 | — |
| repo-fn-output | 3.660 | 3.826 | 5.282 | 5.370 | 3.958 | 10.505 | 12.290 |
| repo-fn-file-list | 2.723 | 2.856 | 4.240 | 4.328 | 2.711 | 10.067 | 2.874 |
| repo-fn-line-count | 2.849 | 2.961 | 4.301 | 4.396 | 3.149 | 10.054 | — |
| kujo-source-tree | 3.521 | 3.711 | 4.996 | 5.036 | 3.669 | 8.906 | — |
| tree-compressed-gzip | 2.478 | 2.504 | 3.768 | 3.790 | 3.355 | 17.140 | — |
| tree-compressed-zstd | 2.172 | 2.301 | 3.643 | 3.581 | 2.336 | 23.975 | — |
| fixed-pattern-file-1000 | 1.538 | 1.568 | 2.774 | 2.883 | 4.816 | 7.602 | 1.660 |
| fixed-pattern-file-10000 | 2.786 | 2.890 | 4.141 | 4.137 | 12.769 | 19.736 | 8.461 |
| source-tree-file-list | 3.007 | 3.059 | 4.367 | 4.391 | 3.168 | 4.161 | 3.190 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

The local macOS x64 harness passed 97 tests including repeated-record mismatch boundaries, split literals,
regexes, binary offsets, stale size hints, appended data and BOMs.
It uses Rust 1.96 with static PCRE2 and locked offline dependencies.
The general walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-18-gpt-6-qualify-repeated-record-scanning-and-separate-spawn-latency-on-dense-output-001`.

- [Raw standard CI benchmark](evidence/fresh-output-control-linux.json)
- [Raw controls and traces](evidence/fresh-output-control-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
