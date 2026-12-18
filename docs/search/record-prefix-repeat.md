# Repeated record scans and output timing

[CI run 50319694077](https://github.com/kujolang/kujo/actions/runs/50319694077) compared
optimized `cad979da02d60b3e8686b4d8ee1ee0b980471b1c` with `315042b86ab5146e36ee2e6ff607d2abfadd2335` on one Linux x64 runner
(INTEL(R) XEON(R) PLATINUM 8573C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 13/17 |
| Candidate Kujo rg | 25/26 | 26/26 | 13/17 |
| Prior kujo grep | 8/26 | 24/26 | 10/17 |
| Candidate kujo grep | 7/26 | 24/26 | 10/17 |

Kujo rg gained none and lost `repo-fn-file-list` against Blood
on this runner. Blood led or tied on `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 169.506 | 160.013 | 171.694 |
| tree-four-threads | 2.032 | 2.062 | 2.111 |
| tree-dense-one-thread | 64.878 | 68.871 | 72.981 |
| tree-dense-four-threads | 68.911 | 68.573 | 70.983 |
| startup | 0.875 | 0.917 | 0.926 |
| large-literal | 2.770 | 2.760 | 3.116 |
| large-no-match | 2.515 | 2.538 | 3.345 |
| large-regex | 3.108 | 3.140 | 3.926 |
| common-count-lines | 3.101 | 3.481 | 9.299 |
| repo-fn-output | 3.545 | 3.608 | 3.758 |
| repo-fn-file-list | 2.354 | 2.445 | 2.441 |
| tree-compressed-gzip | 2.302 | 2.387 | 3.520 |
| tree-compressed-zstd | 2.065 | 2.137 | 2.155 |
| tree-sparse-one-thread | 4.610 | 4.574 | 4.934 |

## Decision

Rejected after six passes across [A](record-prefix.md) and [B](record-prefix-repeat.md).
The candidate won 148 of 156 comparisons against Blood. The prior build
won 155. The independent fresh-file replay also favored the prior scanner
on all three output workloads on both runners. The subsequent
[identical executable check](output-launch-control.md) shows why
the elapsed differences alone cannot support a causal claim.

## Implementation and scope

The [previous build](count-read-locality.md) doubled the verified prefix
and stopped at the first failed extension. A long repeated run ending just
before the next doubling could require several passes through the scanner.
The candidate checks four rows, compares the remaining complete bytes
against the same input shifted by one row and narrows any mismatch to
the first differing record. Partial trailing rows stay with the scanner.
This changes neither the output buffer size nor the EOF policy.

### Time through process launch

Every end-to-end score includes the time through return from posix_spawn,
including opening and truncating the output file. That interval can include
scheduling delay. It is not a direct measure of truncation alone. All
columns are independent sample medians. Times are in milliseconds.

| Pass | Workload | Tool | Wall | Through spawn | After spawn | CPU | Voluntary switches |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | common-output | before_kujo_rg | 70.166 | 56.353 | 13.676 | 16.526 | 4.000 |
| 1 | common-output | kujo_rg | 68.885 | 55.149 | 13.650 | 16.542 | 4.000 |
| 1 | common-output | bgrep | 76.346 | 55.604 | 20.671 | 23.452 | 4.000 |
| 1 | common-prefixed-output | before_kujo_rg | 169.506 | 110.264 | 58.125 | 30.053 | 8.000 |
| 1 | common-prefixed-output | kujo_rg | 160.013 | 110.076 | 57.955 | 29.909 | 8.000 |
| 1 | common-prefixed-output | bgrep | 171.694 | 109.984 | 62.092 | 40.317 | 7.000 |
| 1 | tree-dense-one-thread | before_kujo_rg | 64.878 | 53.754 | 11.224 | 13.621 | 4.000 |
| 1 | tree-dense-one-thread | kujo_rg | 68.871 | 57.369 | 11.496 | 13.811 | 4.000 |
| 1 | tree-dense-one-thread | bgrep | 72.981 | 57.504 | 15.552 | 18.007 | 4.000 |
| 1 | tree-dense-four-threads | before_kujo_rg | 68.911 | 55.590 | 13.067 | 22.178 | 29.000 |
| 1 | tree-dense-four-threads | kujo_rg | 68.573 | 55.560 | 13.171 | 21.998 | 32.000 |
| 1 | tree-dense-four-threads | bgrep | 70.983 | 55.339 | 15.479 | 18.068 | 4.000 |
| 2 | common-output | before_kujo_rg | 69.618 | 56.151 | 13.517 | 16.059 | 4.000 |
| 2 | common-output | kujo_rg | 68.930 | 55.306 | 13.579 | 16.138 | 4.000 |
| 2 | common-output | bgrep | 76.637 | 56.240 | 20.694 | 23.190 | 4.000 |
| 2 | common-prefixed-output | before_kujo_rg | 159.923 | 100.506 | 59.461 | 30.152 | 8.000 |
| 2 | common-prefixed-output | kujo_rg | 160.170 | 100.579 | 59.558 | 30.341 | 8.000 |
| 2 | common-prefixed-output | bgrep | 173.199 | 100.933 | 71.999 | 40.499 | 7.000 |
| 2 | tree-dense-one-thread | before_kujo_rg | 65.135 | 53.933 | 11.195 | 13.773 | 4.000 |
| 2 | tree-dense-one-thread | kujo_rg | 68.800 | 57.431 | 11.293 | 13.828 | 4.000 |
| 2 | tree-dense-one-thread | bgrep | 72.573 | 57.044 | 15.470 | 18.068 | 4.000 |
| 2 | tree-dense-four-threads | before_kujo_rg | 68.237 | 55.128 | 12.986 | 21.889 | 30.000 |
| 2 | tree-dense-four-threads | kujo_rg | 68.796 | 55.770 | 13.035 | 21.996 | 31.000 |
| 2 | tree-dense-four-threads | bgrep | 70.867 | 55.489 | 15.471 | 18.186 | 4.000 |
| 3 | common-output | before_kujo_rg | 69.894 | 56.231 | 13.572 | 16.644 | 4.000 |
| 3 | common-output | kujo_rg | 68.918 | 55.260 | 13.649 | 16.543 | 4.000 |
| 3 | common-output | bgrep | 76.039 | 55.214 | 20.671 | 23.674 | 4.000 |
| 3 | common-prefixed-output | before_kujo_rg | 159.863 | 102.198 | 57.708 | 29.994 | 7.000 |
| 3 | common-prefixed-output | kujo_rg | 160.165 | 110.214 | 57.738 | 30.305 | 7.000 |
| 3 | common-prefixed-output | bgrep | 172.894 | 100.816 | 71.767 | 40.462 | 8.000 |
| 3 | tree-dense-one-thread | before_kujo_rg | 64.921 | 53.761 | 11.156 | 13.660 | 4.000 |
| 3 | tree-dense-one-thread | kujo_rg | 68.927 | 57.419 | 11.446 | 14.090 | 4.000 |
| 3 | tree-dense-one-thread | bgrep | 72.821 | 57.296 | 15.474 | 18.127 | 4.000 |
| 3 | tree-dense-four-threads | before_kujo_rg | 68.395 | 55.668 | 12.970 | 22.172 | 29.000 |
| 3 | tree-dense-four-threads | kujo_rg | 68.579 | 55.692 | 13.212 | 22.349 | 30.000 |
| 3 | tree-dense-four-threads | bgrep | 70.812 | 55.481 | 15.390 | 18.103 | 4.000 |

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
| common-prefixed-output | prior-kujo-rg | 150.619 | 27.827 | 19.129 | 18.979 |
| common-prefixed-output | kujo-rg | 150.156 | 27.838 | 19.053 | 18.887 |
| common-prefixed-output | bgrep | 160.403 | 38.045 | 29.448 | 29.188 |
| tree-dense-one-thread | prior-kujo-rg | 56.899 | 12.711 | 8.549 | 8.468 |
| tree-dense-one-thread | kujo-rg | 59.798 | 12.906 | 8.704 | 8.593 |
| tree-dense-one-thread | bgrep | 64.280 | 17.078 | 12.984 | 12.893 |
| tree-dense-four-threads | prior-kujo-rg | 57.853 | 20.465 | 9.421 | 14.077 |
| tree-dense-four-threads | kujo-rg | 59.097 | 20.683 | 9.506 | 14.358 |
| tree-dense-four-threads | bgrep | 62.435 | 17.211 | 12.721 | 12.606 |

### Elapsed time in write and writev

Each cell sums milliseconds across threads in one separate
`strace -f -c -w` replay, including blocking and tracing overhead.
These include all descriptors. The replay checks the output digest.
These times do not enter the score or isolate filesystem latency.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 17.076 | 16.572 | 15.788 |
| tree-dense-one-thread | 6.944 | 6.884 | 6.479 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 57.822 | 12.647 |
| regular | kujo-rg | 60.040 | 12.868 |
| regular | bgrep | 64.255 | 17.027 |
| tmpfs | prior-kujo-rg | 6.654 | 6.594 |
| tmpfs | kujo-rg | 6.804 | 6.737 |
| tmpfs | bgrep | 10.837 | 10.734 |
| discard | prior-kujo-rg | 3.005 | 2.920 |
| discard | kujo-rg | 3.076 | 3.007 |
| discard | bgrep | 6.510 | 6.437 |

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
| large-literal | 1 | 2.486 | 2.503 | -0.68% | 2.770 | 2.760 | 0.37% |
| large-literal | 2 | 2.521 | 2.541 | -0.79% | 2.762 | 2.753 | 0.32% |
| large-literal | 3 | 2.443 | 2.528 | -3.48% | 2.682 | 2.755 | -2.71% |
| common-prefixed-output | 1 | 30.053 | 29.909 | 0.48% | 169.506 | 160.013 | 5.60% |
| common-prefixed-output | 2 | 30.152 | 30.341 | -0.63% | 159.923 | 160.170 | -0.15% |
| common-prefixed-output | 3 | 29.994 | 30.305 | -1.04% | 159.863 | 160.165 | -0.19% |
| tree-dense-one-thread | 1 | 13.621 | 13.811 | -1.39% | 64.878 | 68.871 | -6.15% |
| tree-dense-one-thread | 2 | 13.773 | 13.828 | -0.40% | 65.135 | 68.800 | -5.63% |
| tree-dense-one-thread | 3 | 13.660 | 14.090 | -3.15% | 64.921 | 68.927 | -6.17% |

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.917 | 0.926 | 0.99% | 2.14% | 2.01% | 2.01% |
| large-literal | 2.760 | 3.116 | 11.44% | 11.81% | 9.40% | 11.44% |
| large-no-match | 2.538 | 3.345 | 24.14% | 25.55% | 25.32% | 25.32% |
| large-literals | 3.187 | 3.837 | 16.95% | 18.93% | 19.69% | 18.93% |
| large-regex | 3.140 | 3.926 | 20.02% | 20.56% | 18.73% | 20.02% |
| common-count-lines | 3.481 | 9.299 | 62.57% | 64.27% | 65.01% | 64.27% |
| common-output | 68.885 | 76.346 | 9.77% | 10.06% | 9.36% | 9.77% |
| common-prefixed-output | 160.013 | 171.694 | 6.80% | 7.52% | 7.36% | 7.36% |
| standard-input | 2.771 | 3.636 | 23.79% | 23.24% | 21.35% | 23.24% |
| tree-one-thread | 1.972 | 2.049 | 3.77% | 4.98% | 1.16% | 3.77% |
| tree-four-threads | 2.062 | 2.111 | 2.34% | 2.08% | 1.86% | 2.08% |
| tree-sparse-one-thread | 4.574 | 4.934 | 7.29% | 6.04% | 6.05% | 6.05% |
| tree-sparse-four-threads | 3.233 | 3.495 | 7.51% | 7.77% | 6.86% | 7.51% |
| tree-sparse-line-count | 3.151 | 3.433 | 8.20% | 8.10% | 5.70% | 8.10% |
| tree-sparse-file-list | 2.067 | 2.098 | 1.45% | 3.19% | 2.15% | 2.15% |
| tree-dense-one-thread | 68.871 | 72.981 | 5.63% | 5.20% | 5.35% | 5.35% |
| tree-dense-four-threads | 68.573 | 70.983 | 3.39% | 2.92% | 3.15% | 3.15% |
| repo-fn-output | 3.608 | 3.758 | 3.99% | 7.46% | 5.81% | 5.81% |
| repo-fn-file-list | 2.445 | 2.441 | -0.17% | -1.83% | -1.41% | -1.41% |
| repo-fn-line-count | 2.775 | 3.028 | 8.35% | 6.05% | 9.55% | 8.35% |
| kujo-source-tree | 2.895 | 2.930 | 1.21% | 2.37% | -0.17% | 1.21% |
| tree-compressed-gzip | 2.387 | 3.520 | 32.18% | 34.34% | 34.43% | 34.34% |
| tree-compressed-zstd | 2.137 | 2.155 | 0.80% | 4.19% | -1.04% | 0.80% |
| fixed-pattern-file-1000 | 1.417 | 4.135 | 65.72% | 65.67% | 65.69% | 65.69% |
| fixed-pattern-file-10000 | 2.712 | 11.901 | 77.21% | 77.75% | 77.52% | 77.52% |
| source-tree-file-list | 2.490 | 2.673 | 6.83% | 6.27% | 6.13% | 6.27% |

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
| startup | 0.917 | 0.926 | 0.99% | 1.01× | -4.77% | 0.989–1.083 |
| large-literal | 2.760 | 3.116 | 11.44% | 1.13× | 0.37% | 0.968–1.026 |
| large-no-match | 2.538 | 3.345 | 24.14% | 1.32× | -0.91% | 0.983–1.047 |
| large-literals | 3.187 | 3.837 | 16.95% | 1.20× | -0.76% | 0.982–1.025 |
| large-regex | 3.140 | 3.926 | 20.02% | 1.25× | -1.02% | 0.969–1.062 |
| common-count-lines | 3.481 | 9.299 | 62.57% | 2.67× | -12.23% | 1.021–1.155 |
| common-output | 68.885 | 76.346 | 9.77% | 1.11× | 1.82% | 0.960–1.085 |
| common-prefixed-output | 160.013 | 171.694 | 6.80% | 1.07× | 5.60% | 0.941–1.061 |
| standard-input | 2.771 | 3.636 | 23.79% | 1.31× | -0.91% | 0.990–1.057 |
| tree-one-thread | 1.972 | 2.049 | 3.77% | 1.04× | -3.94% | 0.970–1.107 |
| tree-four-threads | 2.062 | 2.111 | 2.34% | 1.02× | -1.47% | 0.979–1.037 |
| tree-sparse-one-thread | 4.574 | 4.934 | 7.29% | 1.08× | 0.77% | 0.964–1.012 |
| tree-sparse-four-threads | 3.233 | 3.495 | 7.51% | 1.08× | -3.33% | 1.002–1.069 |
| tree-sparse-line-count | 3.151 | 3.433 | 8.20% | 1.09× | 0.12% | 0.973–1.033 |
| tree-sparse-file-list | 2.067 | 2.098 | 1.45% | 1.01× | -2.24% | 0.988–1.070 |
| tree-dense-one-thread | 68.871 | 72.981 | 5.63% | 1.06× | -6.15% | 1.010–1.082 |
| tree-dense-four-threads | 68.573 | 70.983 | 3.39% | 1.04× | 0.49% | 0.945–1.020 |
| repo-fn-output | 3.608 | 3.758 | 3.99% | 1.04× | -1.79% | 0.988–1.056 |
| repo-fn-file-list | 2.445 | 2.441 | -0.17% | 1.00× | -3.86% | 1.009–1.061 |
| repo-fn-line-count | 2.775 | 3.028 | 8.35% | 1.09× | -2.10% | 0.998–1.058 |
| kujo-source-tree | 2.895 | 2.930 | 1.21% | 1.01× | -2.14% | 1.002–1.065 |
| tree-compressed-gzip | 2.387 | 3.520 | 32.18% | 1.47× | -3.70% | 0.931–1.096 |
| tree-compressed-zstd | 2.137 | 2.155 | 0.80% | 1.01× | -3.52% | 0.974–1.058 |
| fixed-pattern-file-1000 | 1.417 | 4.135 | 65.72% | 2.92× | -5.57% | 1.012–1.082 |
| fixed-pattern-file-10000 | 2.712 | 11.901 | 77.21% | 4.39× | -2.55% | 0.997–1.106 |
| source-tree-file-list | 2.490 | 2.673 | 6.83% | 1.07× | 0.16% | 0.965–1.038 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 2.551 | 2.560 | 2.628 | 0.920–1.024 |
| tree-four-threads | 2.017 | 2.005 | 2.089 | 0.956–1.021 |
| tree-one-thread | 1.961 | 1.886 | 1.921 | 0.925–1.066 |
| tree-sparse-one-thread | 5.086 | 4.383 | 4.692 | 0.850–0.870 |
| tree-sparse-four-threads | 3.430 | 3.182 | 3.410 | 0.893–0.947 |
| tree-sparse-line-count | 3.379 | 3.086 | 3.396 | 0.880–0.952 |
| kujo-source-tree | 2.977 | 2.885 | 2.969 | 0.942–0.985 |
| source-tree-file-list | 2.536 | 2.435 | 2.653 | 0.935–1.001 |
| tree-dense-four-threads | 68.565 | 68.074 | 71.111 | 0.949–1.042 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 150.540 | 28.078 |
| regular | kujo-rg | 150.231 | 28.310 |
| regular | bgrep | 160.701 | 38.406 |
| tmpfs | prior-kujo-rg | 16.294 | 16.134 |
| tmpfs | kujo-rg | 16.279 | 16.153 |
| tmpfs | bgrep | 26.615 | 26.487 |
| discard | prior-kujo-rg | 6.308 | 6.237 |
| discard | kujo-rg | 6.298 | 6.204 |
| discard | bgrep | 14.914 | 14.805 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.464 | 2.490 | 2.688 |
| large-no-match | 2.383 | 2.427 | 3.208 |
| large-regex | 2.716 | 2.718 | 3.374 |
| common-prefixed-output | 27.827 | 27.838 | 38.045 |
| tree-one-thread | 1.627 | 1.652 | 1.718 |
| tree-four-threads | 2.806 | 2.828 | 3.000 |
| tree-sparse-one-thread | 4.113 | 4.121 | 4.415 |
| tree-sparse-four-threads | 7.602 | 7.549 | 8.158 |
| tree-sparse-line-count | 7.858 | 7.647 | 8.332 |
| tree-dense-one-thread | 12.711 | 12.906 | 17.078 |
| tree-dense-four-threads | 20.465 | 20.683 | 17.211 |
| repo-fn-output | 6.072 | 6.082 | 6.001 |
| repo-fn-file-list | 3.136 | 3.126 | 3.434 |
| kujo-source-tree | 2.531 | 2.558 | 2.667 |
| tree-compressed-gzip | 3.391 | 3.361 | 3.102 |
| tree-compressed-zstd | 2.786 | 2.811 | 1.871 |
| source-tree-file-list | 2.180 | 2.174 | 2.347 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.875 | 0.917 | 1.747 | 1.716 | 0.926 | 1.805 | 0.636 |
| large-literal | 2.770 | 2.760 | 3.924 | 3.853 | 3.116 | 4.037 | 5.911 |
| large-no-match | 2.515 | 2.538 | 3.589 | 3.564 | 3.345 | 3.786 | 8.300 |
| large-literals | 3.163 | 3.187 | 4.280 | 4.276 | 3.837 | 5.366 | 8.741 |
| large-regex | 3.108 | 3.140 | 4.304 | 4.299 | 3.926 | 4.264 | 2.593 |
| common-count-lines | 3.101 | 3.481 | 4.360 | 4.410 | 9.299 | 16.162 | 9.877 |
| common-output | 70.166 | 68.885 | 71.066 | 71.446 | 76.346 | 88.672 | 81.893 |
| common-prefixed-output | 169.506 | 160.013 | 160.031 | 150.094 | 171.694 | 203.416 | 199.654 |
| standard-input | 2.746 | 2.771 | 3.956 | 3.834 | 3.636 | 4.588 | 5.902 |
| tree-one-thread | 1.897 | 1.972 | 2.948 | 3.009 | 2.049 | 3.780 | 1.769 |
| tree-four-threads | 2.032 | 2.062 | 3.192 | 3.168 | 2.111 | 5.236 | — |
| tree-sparse-one-thread | 4.610 | 4.574 | 5.671 | 5.698 | 4.934 | 6.493 | 4.615 |
| tree-sparse-four-threads | 3.128 | 3.233 | 4.308 | 4.380 | 3.495 | 6.744 | — |
| tree-sparse-line-count | 3.155 | 3.151 | 4.170 | 4.149 | 3.433 | 6.477 | — |
| tree-sparse-file-list | 2.022 | 2.067 | 3.050 | 3.062 | 2.098 | 3.962 | — |
| tree-dense-one-thread | 64.878 | 68.871 | 69.767 | 71.023 | 72.981 | 82.151 | 83.672 |
| tree-dense-four-threads | 68.911 | 68.573 | 70.218 | 71.202 | 70.983 | 74.233 | — |
| repo-fn-output | 3.545 | 3.608 | 4.776 | 4.796 | 3.758 | 10.271 | 14.876 |
| repo-fn-file-list | 2.354 | 2.445 | 3.568 | 3.559 | 2.441 | 9.264 | 2.244 |
| repo-fn-line-count | 2.718 | 2.775 | 3.881 | 3.897 | 3.028 | 9.399 | — |
| kujo-source-tree | 2.835 | 2.895 | 3.842 | 3.935 | 2.930 | 7.698 | — |
| tree-compressed-gzip | 2.302 | 2.387 | 3.443 | 3.393 | 3.520 | 15.027 | — |
| tree-compressed-zstd | 2.065 | 2.137 | 3.197 | 3.231 | 2.155 | 20.164 | — |
| fixed-pattern-file-1000 | 1.343 | 1.417 | 2.402 | 2.340 | 4.135 | 7.007 | 1.554 |
| fixed-pattern-file-10000 | 2.645 | 2.712 | 3.773 | 3.739 | 11.901 | 20.887 | 8.450 |
| source-tree-file-list | 2.494 | 2.490 | 3.502 | 3.474 | 2.673 | 3.322 | 2.697 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

The local macOS x64 harness passed 97 tests including exact repeated prefixes, split literals,
regexes, binary offsets, stale size hints, appended data and BOMs.
It uses Rust 1.96 with static PCRE2 and locked offline dependencies.
The general walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-18-gpt-6-qualify-repeated-record-scanning-and-separate-spawn-latency-on-dense-output-001`.

- [Raw standard CI benchmark](evidence/record-prefix-repeat-linux.json)
- [Raw controls and traces](evidence/record-prefix-repeat-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
