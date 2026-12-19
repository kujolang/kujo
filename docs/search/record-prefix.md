# Repeated record scans and output timing

[CI run 50319650940](https://github.com/kujolang/kujo/actions/runs/50319650940) compared
optimized `cad979da02d60b3e8686b4d8ee1ee0b980471b1c` with `315042b86ab5146e36ee2e6ff607d2abfadd2335` on one Linux x64 runner
(INTEL(R) XEON(R) PLATINUM 8573C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 13/17 |
| Candidate Kujo rg | 25/26 | 26/26 | 13/17 |
| Prior kujo grep | 8/26 | 25/26 | 10/17 |
| Candidate kujo grep | 8/26 | 25/26 | 10/17 |

Kujo rg gained none and lost none against Blood
on this runner. Blood led or tied on `tree-compressed-zstd`.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 139.887 | 140.007 | 150.034 |
| tree-four-threads | 1.874 | 1.868 | 1.933 |
| tree-dense-one-thread | 54.752 | 58.827 | 62.746 |
| tree-dense-four-threads | 59.070 | 58.595 | 61.036 |
| startup | 0.849 | 0.851 | 0.894 |
| large-literal | 2.677 | 2.674 | 3.044 |
| large-no-match | 2.431 | 2.447 | 3.282 |
| large-regex | 2.854 | 2.861 | 3.619 |
| common-count-lines | 2.892 | 3.033 | 8.863 |
| repo-fn-output | 3.216 | 3.236 | 3.464 |
| repo-fn-file-list | 2.222 | 2.193 | 2.278 |
| tree-compressed-gzip | 2.161 | 2.104 | 3.298 |
| tree-compressed-zstd | 1.945 | 1.947 | 1.927 |
| tree-sparse-one-thread | 4.259 | 4.267 | 4.665 |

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
| 1 | common-output | before_kujo_rg | 69.675 | 56.279 | 13.325 | 16.028 | 4.000 |
| 1 | common-output | kujo_rg | 69.005 | 55.639 | 13.394 | 16.177 | 4.000 |
| 1 | common-output | bgrep | 77.055 | 56.587 | 20.163 | 22.889 | 4.000 |
| 1 | common-prefixed-output | before_kujo_rg | 139.887 | 30.819 | 109.132 | 28.971 | 4.000 |
| 1 | common-prefixed-output | kujo_rg | 140.007 | 31.021 | 108.938 | 29.324 | 4.000 |
| 1 | common-prefixed-output | bgrep | 150.034 | 30.801 | 119.115 | 38.917 | 4.000 |
| 1 | tree-dense-one-thread | before_kujo_rg | 54.752 | 43.754 | 10.825 | 13.079 | 4.000 |
| 1 | tree-dense-one-thread | kujo_rg | 58.827 | 47.630 | 10.906 | 13.118 | 4.000 |
| 1 | tree-dense-one-thread | bgrep | 62.746 | 47.719 | 15.004 | 17.207 | 4.000 |
| 1 | tree-dense-four-threads | before_kujo_rg | 59.070 | 46.096 | 12.692 | 21.544 | 31.000 |
| 1 | tree-dense-four-threads | kujo_rg | 58.595 | 45.862 | 12.657 | 21.483 | 31.000 |
| 1 | tree-dense-four-threads | bgrep | 61.036 | 46.174 | 14.946 | 17.346 | 4.000 |
| 2 | common-output | before_kujo_rg | 69.685 | 56.561 | 13.328 | 15.762 | 4.000 |
| 2 | common-output | kujo_rg | 70.331 | 57.012 | 13.287 | 15.851 | 4.000 |
| 2 | common-output | bgrep | 75.892 | 55.877 | 20.417 | 22.888 | 4.000 |
| 2 | common-prefixed-output | before_kujo_rg | 139.886 | 30.904 | 108.951 | 29.806 | 4.000 |
| 2 | common-prefixed-output | kujo_rg | 139.918 | 30.855 | 109.132 | 29.141 | 4.000 |
| 2 | common-prefixed-output | bgrep | 150.099 | 30.821 | 119.310 | 39.220 | 4.000 |
| 2 | tree-dense-one-thread | before_kujo_rg | 55.612 | 44.716 | 10.900 | 13.286 | 4.000 |
| 2 | tree-dense-one-thread | kujo_rg | 58.973 | 47.859 | 10.926 | 13.078 | 4.000 |
| 2 | tree-dense-one-thread | bgrep | 62.304 | 47.234 | 15.055 | 17.285 | 4.000 |
| 2 | tree-dense-four-threads | before_kujo_rg | 59.159 | 46.606 | 12.399 | 20.888 | 31.000 |
| 2 | tree-dense-four-threads | kujo_rg | 58.534 | 46.351 | 12.394 | 21.109 | 32.000 |
| 2 | tree-dense-four-threads | bgrep | 61.590 | 46.705 | 14.845 | 17.375 | 4.000 |
| 3 | common-output | before_kujo_rg | 68.690 | 55.536 | 13.150 | 15.553 | 4.000 |
| 3 | common-output | kujo_rg | 69.523 | 56.254 | 13.199 | 15.530 | 4.000 |
| 3 | common-output | bgrep | 77.909 | 58.143 | 20.252 | 22.666 | 4.000 |
| 3 | common-prefixed-output | before_kujo_rg | 139.884 | 30.813 | 109.078 | 29.530 | 4.000 |
| 3 | common-prefixed-output | kujo_rg | 139.865 | 30.914 | 109.106 | 28.797 | 4.000 |
| 3 | common-prefixed-output | bgrep | 152.180 | 30.736 | 121.934 | 39.301 | 4.000 |
| 3 | tree-dense-one-thread | before_kujo_rg | 55.415 | 43.972 | 10.865 | 13.286 | 4.000 |
| 3 | tree-dense-one-thread | kujo_rg | 58.584 | 47.813 | 10.813 | 13.107 | 4.000 |
| 3 | tree-dense-one-thread | bgrep | 62.531 | 47.615 | 14.896 | 17.327 | 4.000 |
| 3 | tree-dense-four-threads | before_kujo_rg | 58.979 | 46.558 | 12.421 | 20.919 | 30.000 |
| 3 | tree-dense-four-threads | kujo_rg | 58.346 | 46.069 | 12.441 | 21.081 | 30.000 |
| 3 | tree-dense-four-threads | bgrep | 60.732 | 45.426 | 14.848 | 17.397 | 4.000 |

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
| common-prefixed-output | prior-kujo-rg | 129.945 | 27.731 | 18.869 | 18.743 |
| common-prefixed-output | kujo-rg | 130.041 | 27.656 | 18.997 | 18.836 |
| common-prefixed-output | bgrep | 139.918 | 36.694 | 28.983 | 28.791 |
| tree-dense-one-thread | prior-kujo-rg | 56.100 | 12.572 | 8.468 | 8.384 |
| tree-dense-one-thread | kujo-rg | 59.907 | 12.552 | 8.514 | 8.421 |
| tree-dense-one-thread | bgrep | 63.947 | 16.623 | 12.520 | 12.420 |
| tree-dense-four-threads | prior-kujo-rg | 59.488 | 20.280 | 9.341 | 13.888 |
| tree-dense-four-threads | kujo-rg | 59.700 | 20.419 | 9.406 | 14.185 |
| tree-dense-four-threads | bgrep | 62.374 | 16.730 | 12.686 | 12.572 |

### Elapsed time in write and writev

Each cell sums milliseconds across threads in one separate
`strace -f -c -w` replay, including blocking and tracing overhead.
These include all descriptors. The replay checks the output digest.
These times do not enter the score or isolate filesystem latency.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 15.354 | 16.951 | 14.526 |
| tree-dense-one-thread | 7.129 | 7.352 | 7.221 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 59.706 | 12.442 |
| regular | kujo-rg | 59.764 | 12.334 |
| regular | bgrep | 63.643 | 16.338 |
| tmpfs | prior-kujo-rg | 5.966 | 5.870 |
| tmpfs | kujo-rg | 6.113 | 6.027 |
| tmpfs | bgrep | 10.015 | 9.906 |
| discard | prior-kujo-rg | 2.984 | 2.929 |
| discard | kujo-rg | 3.012 | 2.937 |
| discard | bgrep | 6.272 | 6.190 |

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
| large-literal | 1 | 2.347 | 2.364 | -0.72% | 2.677 | 2.674 | 0.11% |
| large-literal | 2 | 2.348 | 2.312 | 1.53% | 2.611 | 2.556 | 2.11% |
| large-literal | 3 | 2.317 | 2.296 | 0.91% | 2.558 | 2.540 | 0.71% |
| common-prefixed-output | 1 | 28.971 | 29.324 | -1.22% | 139.887 | 140.007 | -0.09% |
| common-prefixed-output | 2 | 29.806 | 29.141 | 2.23% | 139.886 | 139.918 | -0.02% |
| common-prefixed-output | 3 | 29.530 | 28.797 | 2.48% | 139.884 | 139.865 | 0.01% |
| tree-dense-one-thread | 1 | 13.079 | 13.118 | -0.30% | 54.752 | 58.827 | -7.44% |
| tree-dense-one-thread | 2 | 13.286 | 13.078 | 1.57% | 55.612 | 58.973 | -6.04% |
| tree-dense-one-thread | 3 | 13.286 | 13.107 | 1.35% | 55.415 | 58.584 | -5.72% |

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.851 | 0.894 | 4.84% | -0.05% | 3.16% | 3.16% |
| large-literal | 2.674 | 3.044 | 12.14% | 10.77% | 9.10% | 10.77% |
| large-no-match | 2.447 | 3.282 | 25.44% | 26.73% | 23.79% | 25.44% |
| large-literals | 2.982 | 3.644 | 18.17% | 20.21% | 19.57% | 19.57% |
| large-regex | 2.861 | 3.619 | 20.94% | 22.06% | 20.47% | 20.94% |
| common-count-lines | 3.033 | 8.863 | 65.78% | 66.16% | 66.04% | 66.04% |
| common-output | 69.005 | 77.055 | 10.45% | 7.33% | 10.76% | 10.45% |
| common-prefixed-output | 140.007 | 150.034 | 6.68% | 6.78% | 8.09% | 6.78% |
| standard-input | 2.611 | 3.449 | 24.30% | 22.80% | 22.48% | 22.80% |
| tree-one-thread | 1.806 | 1.853 | 2.53% | 4.54% | 2.31% | 2.53% |
| tree-four-threads | 1.868 | 1.933 | 3.36% | 2.02% | 4.60% | 3.36% |
| tree-sparse-one-thread | 4.267 | 4.665 | 8.51% | 4.99% | 5.64% | 5.64% |
| tree-sparse-four-threads | 2.941 | 3.232 | 9.00% | 5.89% | 6.35% | 6.35% |
| tree-sparse-line-count | 2.968 | 3.314 | 10.45% | 8.40% | 6.71% | 8.40% |
| tree-sparse-file-list | 1.951 | 2.001 | 2.51% | 2.57% | 4.31% | 2.57% |
| tree-dense-one-thread | 58.827 | 62.746 | 6.25% | 5.35% | 6.31% | 6.25% |
| tree-dense-four-threads | 58.595 | 61.036 | 4.00% | 4.96% | 3.93% | 4.00% |
| repo-fn-output | 3.236 | 3.464 | 6.59% | 4.26% | 6.44% | 6.44% |
| repo-fn-file-list | 2.193 | 2.278 | 3.70% | 1.43% | -0.28% | 1.43% |
| repo-fn-line-count | 2.530 | 2.852 | 11.30% | 9.05% | 9.88% | 9.88% |
| kujo-source-tree | 2.729 | 2.890 | 5.60% | 1.40% | 6.49% | 5.60% |
| tree-compressed-gzip | 2.104 | 3.298 | 36.20% | 34.93% | 36.33% | 36.20% |
| tree-compressed-zstd | 1.947 | 1.927 | -1.06% | 1.67% | 1.41% | 1.41% |
| fixed-pattern-file-1000 | 1.258 | 3.997 | 68.53% | 65.87% | 67.41% | 67.41% |
| fixed-pattern-file-10000 | 2.526 | 11.620 | 78.26% | 78.11% | 78.36% | 78.26% |
| source-tree-file-list | 2.348 | 2.660 | 11.71% | 12.56% | 12.34% | 12.34% |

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
| startup | 0.851 | 0.894 | 4.84% | 1.05× | -0.14% | 0.978–1.050 |
| large-literal | 2.674 | 3.044 | 12.14% | 1.14× | 0.11% | 0.979–1.045 |
| large-no-match | 2.447 | 3.282 | 25.44% | 1.34× | -0.65% | 0.986–1.029 |
| large-literals | 2.982 | 3.644 | 18.17% | 1.22× | 0.09% | 0.957–1.017 |
| large-regex | 2.861 | 3.619 | 20.94% | 1.26× | -0.25% | 0.939–1.051 |
| common-count-lines | 3.033 | 8.863 | 65.78% | 2.92× | -4.87% | 1.020–1.071 |
| common-output | 69.005 | 77.055 | 10.45% | 1.12× | 0.96% | 0.973–1.071 |
| common-prefixed-output | 140.007 | 150.034 | 6.68% | 1.07× | -0.09% | 0.999–1.001 |
| standard-input | 2.611 | 3.449 | 24.30% | 1.32× | -0.40% | 0.981–1.028 |
| tree-one-thread | 1.806 | 1.853 | 2.53% | 1.03× | 2.12% | 0.917–1.012 |
| tree-four-threads | 1.868 | 1.933 | 3.36% | 1.03× | 0.31% | 0.968–1.045 |
| tree-sparse-one-thread | 4.267 | 4.665 | 8.51% | 1.09× | -0.19% | 0.973–1.033 |
| tree-sparse-four-threads | 2.941 | 3.232 | 9.00% | 1.10× | 1.22% | 0.951–1.025 |
| tree-sparse-line-count | 2.968 | 3.314 | 10.45% | 1.12× | -0.63% | 0.977–1.033 |
| tree-sparse-file-list | 1.951 | 2.001 | 2.51% | 1.03× | 0.08% | 0.975–1.040 |
| tree-dense-one-thread | 58.827 | 62.746 | 6.25% | 1.07× | -7.44% | 1.008–1.086 |
| tree-dense-four-threads | 58.595 | 61.036 | 4.00% | 1.04× | 0.80% | 0.941–1.054 |
| repo-fn-output | 3.236 | 3.464 | 6.59% | 1.07× | -0.61% | 0.965–1.029 |
| repo-fn-file-list | 2.193 | 2.278 | 3.70% | 1.04× | 1.29% | 0.970–1.020 |
| repo-fn-line-count | 2.530 | 2.852 | 11.30% | 1.13× | -0.25% | 0.982–1.029 |
| kujo-source-tree | 2.729 | 2.890 | 5.60% | 1.06× | -2.21% | 0.983–1.066 |
| tree-compressed-gzip | 2.104 | 3.298 | 36.20% | 1.57× | 2.66% | 0.935–1.025 |
| tree-compressed-zstd | 1.947 | 1.927 | -1.06% | 0.99× | -0.09% | 0.957–1.037 |
| fixed-pattern-file-1000 | 1.258 | 3.997 | 68.53% | 3.18× | 1.35% | 0.960–1.045 |
| fixed-pattern-file-10000 | 2.526 | 11.620 | 78.26% | 4.60× | -1.32% | 0.955–1.045 |
| source-tree-file-list | 2.348 | 2.660 | 11.71% | 1.13× | -1.66% | 0.987–1.049 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 2.227 | 2.207 | 2.289 | 0.957–1.018 |
| tree-four-threads | 1.819 | 1.820 | 1.885 | 0.989–1.008 |
| tree-one-thread | 1.867 | 1.741 | 1.842 | 0.899–0.970 |
| tree-sparse-one-thread | 4.726 | 4.130 | 4.429 | 0.847–0.883 |
| tree-sparse-four-threads | 3.154 | 2.919 | 3.149 | 0.900–0.962 |
| tree-sparse-line-count | 3.231 | 2.926 | 3.228 | 0.884–0.936 |
| kujo-source-tree | 2.875 | 2.713 | 2.873 | 0.928–0.972 |
| source-tree-file-list | 2.501 | 2.290 | 2.655 | 0.906–0.949 |
| tree-dense-four-threads | 58.218 | 58.773 | 60.956 | 0.966–1.059 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 129.790 | 27.026 |
| regular | kujo-rg | 129.853 | 27.275 |
| regular | bgrep | 140.050 | 37.032 |
| tmpfs | prior-kujo-rg | 14.874 | 14.778 |
| tmpfs | kujo-rg | 14.803 | 14.691 |
| tmpfs | bgrep | 24.535 | 24.411 |
| discard | prior-kujo-rg | 5.832 | 5.772 |
| discard | kujo-rg | 5.727 | 5.625 |
| discard | bgrep | 14.275 | 14.169 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.263 | 2.280 | 2.430 |
| large-no-match | 2.262 | 2.268 | 2.950 |
| large-regex | 2.597 | 2.596 | 3.234 |
| common-prefixed-output | 27.731 | 27.656 | 36.694 |
| tree-one-thread | 1.445 | 1.454 | 1.551 |
| tree-four-threads | 2.637 | 2.656 | 2.770 |
| tree-sparse-one-thread | 3.847 | 3.872 | 4.105 |
| tree-sparse-four-threads | 7.145 | 7.128 | 7.623 |
| tree-sparse-line-count | 7.122 | 7.172 | 7.878 |
| tree-dense-one-thread | 12.572 | 12.552 | 16.623 |
| tree-dense-four-threads | 20.280 | 20.419 | 16.730 |
| repo-fn-output | 5.688 | 5.736 | 5.732 |
| repo-fn-file-list | 2.922 | 2.978 | 3.272 |
| kujo-source-tree | 2.397 | 2.425 | 2.595 |
| tree-compressed-gzip | 3.270 | 3.233 | 2.952 |
| tree-compressed-zstd | 2.656 | 2.636 | 1.675 |
| source-tree-file-list | 2.093 | 2.075 | 2.324 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.849 | 0.851 | 1.666 | 1.619 | 0.894 | 1.706 | 0.615 |
| large-literal | 2.677 | 2.674 | 3.762 | 3.787 | 3.044 | 4.028 | 5.705 |
| large-no-match | 2.431 | 2.447 | 3.455 | 3.476 | 3.282 | 3.608 | 8.194 |
| large-literals | 2.985 | 2.982 | 4.019 | 3.956 | 3.644 | 5.017 | 8.445 |
| large-regex | 2.854 | 2.861 | 3.925 | 3.897 | 3.619 | 3.930 | 2.470 |
| common-count-lines | 2.892 | 3.033 | 3.919 | 4.127 | 8.863 | 15.673 | 9.403 |
| common-output | 69.675 | 69.005 | 70.013 | 71.437 | 77.055 | 89.141 | 82.063 |
| common-prefixed-output | 139.887 | 140.007 | 139.907 | 140.046 | 150.034 | 179.924 | 179.864 |
| standard-input | 2.600 | 2.611 | 3.647 | 3.637 | 3.449 | 4.297 | 5.610 |
| tree-one-thread | 1.845 | 1.806 | 2.722 | 2.643 | 1.853 | 3.540 | 1.679 |
| tree-four-threads | 1.874 | 1.868 | 2.812 | 2.787 | 1.933 | 4.847 | — |
| tree-sparse-one-thread | 4.259 | 4.267 | 5.379 | 5.394 | 4.665 | 6.010 | 4.278 |
| tree-sparse-four-threads | 2.977 | 2.941 | 3.958 | 3.877 | 3.232 | 6.497 | — |
| tree-sparse-line-count | 2.949 | 2.968 | 3.999 | 4.033 | 3.314 | 6.407 | — |
| tree-sparse-file-list | 1.953 | 1.951 | 2.809 | 2.888 | 2.001 | 3.804 | — |
| tree-dense-one-thread | 54.752 | 58.827 | 59.888 | 61.274 | 62.746 | 73.893 | 73.051 |
| tree-dense-four-threads | 59.070 | 58.595 | 59.632 | 60.499 | 61.036 | 63.812 | — |
| repo-fn-output | 3.216 | 3.236 | 4.417 | 4.332 | 3.464 | 9.801 | 14.400 |
| repo-fn-file-list | 2.222 | 2.193 | 3.225 | 3.227 | 2.278 | 9.475 | 2.133 |
| repo-fn-line-count | 2.524 | 2.530 | 3.648 | 3.694 | 2.852 | 9.132 | — |
| kujo-source-tree | 2.670 | 2.729 | 3.666 | 3.763 | 2.890 | 7.560 | — |
| tree-compressed-gzip | 2.161 | 2.104 | 3.169 | 3.197 | 3.298 | 14.499 | — |
| tree-compressed-zstd | 1.945 | 1.947 | 2.944 | 2.914 | 1.927 | 18.876 | — |
| fixed-pattern-file-1000 | 1.275 | 1.258 | 2.202 | 2.160 | 3.997 | 6.788 | 1.429 |
| fixed-pattern-file-10000 | 2.493 | 2.526 | 3.592 | 3.575 | 11.620 | 20.389 | 7.930 |
| source-tree-file-list | 2.310 | 2.348 | 3.295 | 3.376 | 2.660 | 3.182 | 2.524 |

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

- [Raw standard CI benchmark](evidence/record-prefix-linux.json)
- [Raw controls and traces](evidence/record-prefix-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
