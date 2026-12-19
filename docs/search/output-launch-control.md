# Output timing with the retained scanner

[CI run 50326795231](https://github.com/kujolang/kujo/actions/runs/50326795231) compared
optimized `748ca76121ccdaa67d6695ab258eba0db6286219` with `315042b86ab5146e36ee2e6ff607d2abfadd2335` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 25/26 | 14/17 |
| Candidate Kujo rg | 25/26 | 25/26 | 13/17 |
| Prior kujo grep | 5/26 | 24/26 | 10/17 |
| Candidate kujo grep | 6/26 | 24/26 | 10/17 |

Kujo rg gained none and lost `common-prefixed-output` against Blood
on this runner. Blood led or tied on `common-prefixed-output`.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 48.235 | 91.310 | 73.080 |
| tree-four-threads | 2.492 | 2.550 | 2.673 |
| tree-dense-one-thread | 21.603 | 25.438 | 26.650 |
| tree-dense-four-threads | 36.299 | 40.028 | 44.274 |
| startup | 1.339 | 1.362 | 1.416 |
| large-literal | 3.319 | 3.331 | 3.534 |
| large-no-match | 3.390 | 3.445 | 3.789 |
| large-regex | 3.715 | 3.878 | 4.207 |
| common-count-lines | 3.707 | 3.662 | 8.275 |
| repo-fn-output | 4.247 | 4.206 | 4.541 |
| repo-fn-file-list | 2.973 | 2.977 | 3.066 |
| tree-compressed-gzip | 2.885 | 2.853 | 3.927 |
| tree-compressed-zstd | 2.487 | 2.481 | 2.609 |
| tree-sparse-one-thread | 10.069 | 10.076 | 10.244 |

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

### Identical executable check

The [Linux job](https://github.com/kujolang/kujo/actions/runs/50326795231/job/155243730782)
printed the same SHA-256 for both standalone executables,
`a184f4ad0ef187f9f260cc17b39eaf196dd286c395ed8bdbe7e1247c2e013265`.
The two slots scored 26/25/24 and 25/23/22 wins. In pass one,
prefixed output differed by 43.075 ms. Median time through spawn
differed by 42.608 ms and median time after spawn by 0.188 ms.
The fresh-file control measured 29.915 and 30.050 ms. This supports
a large destination reuse effect without identifying a specific kernel
mechanism. Changing the scanner cannot eliminate work that occurred
before the program started. The full wall times remain the scores.

### Time through process launch

Every end-to-end score includes the time through return from posix_spawn,
including opening and truncating the output file. That interval can include
scheduling delay. It is not a direct measure of truncation alone. All
columns are independent sample medians. Times are in milliseconds.

| Pass | Workload | Tool | Wall | Through spawn | After spawn | CPU | Voluntary switches |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | common-output | before_kujo_rg | 25.579 | 5.335 | 20.643 | 24.084 | 3.000 |
| 1 | common-output | kujo_rg | 26.400 | 5.553 | 20.814 | 24.416 | 3.000 |
| 1 | common-output | bgrep | 33.561 | 6.230 | 26.881 | 30.388 | 3.000 |
| 1 | common-prefixed-output | before_kujo_rg | 48.235 | 9.113 | 38.926 | 46.184 | 4.000 |
| 1 | common-prefixed-output | kujo_rg | 91.310 | 51.721 | 39.114 | 46.756 | 3.000 |
| 1 | common-prefixed-output | bgrep | 73.080 | 23.440 | 49.876 | 56.875 | 3.000 |
| 1 | tree-dense-one-thread | before_kujo_rg | 21.603 | 3.381 | 17.868 | 20.961 | 2.000 |
| 1 | tree-dense-one-thread | kujo_rg | 25.438 | 7.734 | 17.806 | 21.208 | 3.000 |
| 1 | tree-dense-one-thread | bgrep | 26.650 | 3.790 | 22.775 | 25.912 | 3.000 |
| 1 | tree-dense-four-threads | before_kujo_rg | 36.299 | 16.988 | 19.282 | 30.045 | 29.000 |
| 1 | tree-dense-four-threads | kujo_rg | 40.028 | 20.585 | 19.297 | 30.173 | 30.000 |
| 1 | tree-dense-four-threads | bgrep | 44.274 | 22.025 | 22.632 | 26.024 | 3.000 |
| 2 | common-output | before_kujo_rg | 25.004 | 3.689 | 20.957 | 24.452 | 2.000 |
| 2 | common-output | kujo_rg | 30.270 | 9.197 | 21.073 | 24.561 | 3.000 |
| 2 | common-output | bgrep | 31.448 | 3.761 | 27.311 | 30.605 | 2.000 |
| 2 | common-prefixed-output | before_kujo_rg | 66.114 | 27.235 | 39.331 | 46.898 | 3.000 |
| 2 | common-prefixed-output | kujo_rg | 89.231 | 50.013 | 39.295 | 46.510 | 3.000 |
| 2 | common-prefixed-output | bgrep | 64.223 | 14.147 | 50.313 | 57.126 | 3.000 |
| 2 | tree-dense-one-thread | before_kujo_rg | 21.927 | 4.280 | 17.648 | 20.782 | 3.000 |
| 2 | tree-dense-one-thread | kujo_rg | 38.686 | 20.578 | 17.865 | 21.197 | 3.000 |
| 2 | tree-dense-one-thread | bgrep | 28.348 | 5.586 | 22.580 | 26.133 | 3.000 |
| 2 | tree-dense-four-threads | before_kujo_rg | 25.207 | 6.358 | 18.849 | 29.535 | 30.000 |
| 2 | tree-dense-four-threads | kujo_rg | 41.743 | 22.779 | 19.259 | 29.850 | 27.000 |
| 2 | tree-dense-four-threads | bgrep | 28.604 | 6.027 | 22.576 | 25.991 | 3.000 |
| 3 | common-output | before_kujo_rg | 36.378 | 15.840 | 20.628 | 24.340 | 3.000 |
| 3 | common-output | kujo_rg | 24.960 | 3.938 | 20.868 | 24.221 | 3.000 |
| 3 | common-output | bgrep | 31.260 | 3.511 | 26.738 | 30.200 | 2.000 |
| 3 | common-prefixed-output | before_kujo_rg | 50.086 | 11.503 | 38.937 | 45.733 | 3.000 |
| 3 | common-prefixed-output | kujo_rg | 91.264 | 52.258 | 38.970 | 46.590 | 4.000 |
| 3 | common-prefixed-output | bgrep | 71.023 | 21.440 | 49.942 | 57.416 | 3.000 |
| 3 | tree-dense-one-thread | before_kujo_rg | 21.195 | 3.975 | 17.379 | 20.695 | 3.000 |
| 3 | tree-dense-one-thread | kujo_rg | 41.574 | 23.607 | 17.232 | 20.915 | 3.000 |
| 3 | tree-dense-one-thread | bgrep | 31.417 | 9.518 | 22.287 | 25.497 | 3.000 |
| 3 | tree-dense-four-threads | before_kujo_rg | 39.507 | 20.237 | 19.270 | 29.936 | 29.000 |
| 3 | tree-dense-four-threads | kujo_rg | 28.264 | 9.019 | 19.204 | 29.889 | 28.000 |
| 3 | tree-dense-four-threads | bgrep | 26.890 | 4.177 | 22.479 | 25.957 | 3.000 |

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
| common-prefixed-output | prior-kujo-rg | 83.269 | 42.497 | 29.915 | 29.677 |
| common-prefixed-output | kujo-rg | 91.038 | 42.675 | 30.050 | 29.844 |
| common-prefixed-output | bgrep | 61.993 | 54.059 | 41.375 | 41.162 |
| tree-dense-one-thread | prior-kujo-rg | 21.609 | 19.700 | 14.364 | 14.180 |
| tree-dense-one-thread | kujo-rg | 20.018 | 19.463 | 14.395 | 14.200 |
| tree-dense-one-thread | bgrep | 25.025 | 24.365 | 19.169 | 18.969 |
| tree-dense-four-threads | prior-kujo-rg | 20.629 | 27.046 | 14.548 | 20.942 |
| tree-dense-four-threads | kujo-rg | 27.209 | 27.228 | 14.766 | 21.243 |
| tree-dense-four-threads | bgrep | 24.464 | 24.007 | 18.678 | 18.529 |

### Elapsed time in write and writev

Each cell sums milliseconds across threads in one separate
`strace -f -c -w` replay, including blocking and tracing overhead.
These include all descriptors. The replay checks the output digest.
These times do not enter the score or isolate filesystem latency.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 25.574 | 25.395 | 24.908 |
| tree-dense-one-thread | 11.856 | 12.024 | 10.738 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 38.559 | 19.910 |
| regular | kujo-rg | 39.756 | 19.807 |
| regular | bgrep | 32.900 | 24.665 |
| tmpfs | prior-kujo-rg | 12.109 | 11.959 |
| tmpfs | kujo-rg | 12.038 | 11.888 |
| tmpfs | bgrep | 17.047 | 16.839 |
| discard | prior-kujo-rg | 4.068 | 3.957 |
| discard | kujo-rg | 4.129 | 4.030 |
| discard | bgrep | 8.001 | 7.894 |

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
| large-literal | 1 | 3.111 | 3.159 | -1.54% | 3.319 | 3.331 | -0.37% |
| large-literal | 2 | 3.268 | 3.325 | -1.74% | 3.444 | 3.498 | -1.58% |
| large-literal | 3 | 3.536 | 3.510 | 0.74% | 3.695 | 3.669 | 0.70% |
| common-prefixed-output | 1 | 46.184 | 46.756 | -1.24% | 48.235 | 91.310 | -89.30% |
| common-prefixed-output | 2 | 46.898 | 46.510 | 0.83% | 66.114 | 89.231 | -34.97% |
| common-prefixed-output | 3 | 45.733 | 46.590 | -1.87% | 50.086 | 91.264 | -82.21% |
| tree-dense-one-thread | 1 | 20.961 | 21.208 | -1.18% | 21.603 | 25.438 | -17.75% |
| tree-dense-one-thread | 2 | 20.782 | 21.197 | -2.00% | 21.927 | 38.686 | -76.43% |
| tree-dense-one-thread | 3 | 20.695 | 20.915 | -1.06% | 21.195 | 41.574 | -96.14% |

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.362 | 1.416 | 3.78% | 2.27% | 6.81% | 3.78% |
| large-literal | 3.331 | 3.534 | 5.74% | 6.46% | 7.54% | 6.46% |
| large-no-match | 3.445 | 3.789 | 9.09% | 7.11% | 8.81% | 8.81% |
| large-literals | 3.667 | 3.994 | 8.20% | 9.93% | 9.50% | 9.50% |
| large-regex | 3.878 | 4.207 | 7.80% | 11.34% | 10.30% | 10.30% |
| common-count-lines | 3.662 | 8.275 | 55.75% | 53.54% | 54.23% | 54.23% |
| common-output | 26.400 | 33.561 | 21.34% | 3.74% | 20.15% | 20.15% |
| common-prefixed-output | 91.310 | 73.080 | -24.95% | -38.94% | -28.50% | -28.50% |
| standard-input | 3.463 | 3.905 | 11.30% | 9.92% | 9.33% | 9.92% |
| tree-one-thread | 2.929 | 3.024 | 3.13% | 0.73% | 1.17% | 1.17% |
| tree-four-threads | 2.550 | 2.673 | 4.58% | 4.36% | 4.93% | 4.58% |
| tree-sparse-one-thread | 10.076 | 10.244 | 1.64% | 2.21% | 1.53% | 1.64% |
| tree-sparse-four-threads | 4.971 | 5.222 | 4.81% | 3.67% | 3.99% | 3.99% |
| tree-sparse-line-count | 5.060 | 5.315 | 4.80% | 4.29% | 5.13% | 4.80% |
| tree-sparse-file-list | 2.534 | 2.692 | 5.87% | 3.65% | 3.72% | 3.72% |
| tree-dense-one-thread | 25.438 | 26.650 | 4.55% | -36.47% | -32.33% | -32.33% |
| tree-dense-four-threads | 40.028 | 44.274 | 9.59% | -45.94% | -5.11% | -5.11% |
| repo-fn-output | 4.206 | 4.541 | 7.38% | 5.72% | 5.06% | 5.72% |
| repo-fn-file-list | 2.977 | 3.066 | 2.90% | 2.76% | -0.04% | 2.76% |
| repo-fn-line-count | 3.298 | 3.760 | 12.29% | 8.93% | 10.92% | 10.92% |
| kujo-source-tree | 3.865 | 4.082 | 5.33% | 4.69% | 3.85% | 4.69% |
| tree-compressed-gzip | 2.853 | 3.927 | 27.34% | 26.85% | 25.29% | 26.85% |
| tree-compressed-zstd | 2.481 | 2.609 | 4.91% | 3.97% | 4.65% | 4.65% |
| fixed-pattern-file-1000 | 1.725 | 5.792 | 70.22% | 69.72% | 69.83% | 69.83% |
| fixed-pattern-file-10000 | 3.337 | 16.131 | 79.31% | 79.91% | 78.92% | 79.31% |
| source-tree-file-list | 3.324 | 3.597 | 7.60% | 6.45% | 6.66% | 6.66% |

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
| repo-fn-output | 391 / 17 | 391 / 18 | 4 / 205 |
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
| startup | 1.362 | 1.416 | 3.78% | 1.04× | -1.71% | 0.981–1.032 |
| large-literal | 3.331 | 3.534 | 5.74% | 1.06× | -0.37% | 0.905–1.040 |
| large-no-match | 3.445 | 3.789 | 9.09% | 1.10× | -1.61% | 0.987–1.051 |
| large-literals | 3.667 | 3.994 | 8.20% | 1.09× | -0.32% | 0.917–1.033 |
| large-regex | 3.878 | 4.207 | 7.80% | 1.08× | -4.41% | 0.964–1.117 |
| common-count-lines | 3.662 | 8.275 | 55.75% | 2.26× | 1.21% | 0.960–1.045 |
| common-output | 26.400 | 33.561 | 21.34% | 1.27× | -3.21% | 0.900–1.832 |
| common-prefixed-output | 91.310 | 73.080 | -24.95% | 0.80× | -89.30% | 0.660–1.993 |
| standard-input | 3.463 | 3.905 | 11.30% | 1.13× | 1.69% | 0.919–1.068 |
| tree-one-thread | 2.929 | 3.024 | 3.13% | 1.03× | -0.32% | 0.982–1.023 |
| tree-four-threads | 2.550 | 2.673 | 4.58% | 1.05× | -2.34% | 1.005–1.039 |
| tree-sparse-one-thread | 10.076 | 10.244 | 1.64% | 1.02× | -0.07% | 0.990–1.013 |
| tree-sparse-four-threads | 4.971 | 5.222 | 4.81% | 1.05× | 0.82% | 0.984–1.024 |
| tree-sparse-line-count | 5.060 | 5.315 | 4.80% | 1.05× | -1.08% | 0.998–1.022 |
| tree-sparse-file-list | 2.534 | 2.692 | 5.87% | 1.06× | -0.73% | 0.988–1.023 |
| tree-dense-one-thread | 25.438 | 26.650 | 4.55% | 1.05× | -17.75% | 0.840–2.019 |
| tree-dense-four-threads | 40.028 | 44.274 | 9.59% | 1.11× | -10.27% | 0.556–1.906 |
| repo-fn-output | 4.206 | 4.541 | 7.38% | 1.08× | 0.97% | 0.955–1.027 |
| repo-fn-file-list | 2.977 | 3.066 | 2.90% | 1.03× | -0.13% | 0.987–1.020 |
| repo-fn-line-count | 3.298 | 3.760 | 12.29% | 1.14× | 1.25% | 0.958–1.020 |
| kujo-source-tree | 3.865 | 4.082 | 5.33% | 1.06× | 1.21% | 0.935–1.031 |
| tree-compressed-gzip | 2.853 | 3.927 | 27.34% | 1.38× | 1.08% | 0.969–1.047 |
| tree-compressed-zstd | 2.481 | 2.609 | 4.91% | 1.05× | 0.24% | 0.966–1.049 |
| fixed-pattern-file-1000 | 1.725 | 5.792 | 70.22% | 3.36× | -0.59% | 0.978–1.040 |
| fixed-pattern-file-10000 | 3.337 | 16.131 | 79.31% | 4.83× | -0.52% | 0.980–1.029 |
| source-tree-file-list | 3.324 | 3.597 | 7.60% | 1.08× | -0.29% | 0.980–1.023 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 3.026 | 3.007 | 3.094 | 0.965–0.998 |
| tree-four-threads | 2.589 | 2.514 | 2.664 | 0.950–1.001 |
| tree-one-thread | 3.172 | 2.911 | 3.021 | 0.903–0.940 |
| tree-sparse-one-thread | 11.668 | 10.174 | 10.415 | 0.848–0.896 |
| tree-sparse-four-threads | 5.473 | 4.991 | 5.411 | 0.894–0.939 |
| tree-sparse-line-count | 5.684 | 5.220 | 5.530 | 0.888–0.939 |
| kujo-source-tree | 4.206 | 3.909 | 4.110 | 0.913–0.974 |
| source-tree-file-list | 3.525 | 3.317 | 3.570 | 0.907–0.974 |
| tree-dense-four-threads | 23.970 | 39.972 | 27.305 | 0.484–1.904 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 79.825 | 44.333 |
| regular | kujo-rg | 91.635 | 44.893 |
| regular | bgrep | 62.162 | 55.217 |
| tmpfs | prior-kujo-rg | 26.376 | 26.083 |
| tmpfs | kujo-rg | 26.604 | 26.286 |
| tmpfs | bgrep | 37.857 | 37.595 |
| discard | prior-kujo-rg | 9.335 | 9.167 |
| discard | kujo-rg | 9.393 | 9.216 |
| discard | bgrep | 18.642 | 18.447 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.097 | 3.061 | 3.244 |
| large-no-match | 3.593 | 3.406 | 3.778 |
| large-regex | 3.456 | 3.546 | 3.828 |
| common-prefixed-output | 42.497 | 42.675 | 54.059 |
| tree-one-thread | 2.739 | 2.688 | 2.788 |
| tree-four-threads | 4.208 | 4.252 | 4.328 |
| tree-sparse-one-thread | 9.847 | 9.951 | 10.050 |
| tree-sparse-four-threads | 14.474 | 14.350 | 14.645 |
| tree-sparse-line-count | 14.565 | 14.525 | 14.784 |
| tree-dense-one-thread | 19.700 | 19.463 | 24.365 |
| tree-dense-four-threads | 27.046 | 27.228 | 24.007 |
| repo-fn-output | 8.268 | 8.228 | 8.104 |
| repo-fn-file-list | 4.342 | 4.339 | 4.663 |
| kujo-source-tree | 3.606 | 3.543 | 3.734 |
| tree-compressed-gzip | 4.600 | 4.620 | 3.572 |
| tree-compressed-zstd | 3.383 | 3.416 | 2.330 |
| source-tree-file-list | 3.128 | 3.112 | 3.394 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.339 | 1.362 | 2.652 | 2.629 | 1.416 | 2.487 | 0.943 |
| large-literal | 3.319 | 3.331 | 4.796 | 4.955 | 3.534 | 5.211 | 5.590 |
| large-no-match | 3.390 | 3.445 | 4.902 | 5.121 | 3.789 | 5.221 | 7.813 |
| large-literals | 3.655 | 3.667 | 5.332 | 5.341 | 3.994 | 6.145 | 9.326 |
| large-regex | 3.715 | 3.878 | 5.567 | 5.364 | 4.207 | 5.659 | 3.202 |
| common-count-lines | 3.707 | 3.662 | 5.164 | 5.267 | 8.275 | 22.895 | 11.337 |
| common-output | 25.579 | 26.400 | 40.179 | 26.328 | 33.561 | 54.025 | 60.504 |
| common-prefixed-output | 48.235 | 91.310 | 67.021 | 59.344 | 73.080 | 132.015 | 90.238 |
| standard-input | 3.523 | 3.463 | 4.857 | 5.018 | 3.905 | 5.185 | 5.673 |
| tree-one-thread | 2.920 | 2.929 | 4.298 | 4.324 | 3.024 | 6.288 | 2.636 |
| tree-four-threads | 2.492 | 2.550 | 3.977 | 3.952 | 2.673 | 6.602 | — |
| tree-sparse-one-thread | 10.069 | 10.076 | 11.568 | 11.383 | 10.244 | 13.383 | 10.359 |
| tree-sparse-four-threads | 5.012 | 4.971 | 6.405 | 6.365 | 5.222 | 8.982 | — |
| tree-sparse-line-count | 5.006 | 5.060 | 6.551 | 6.462 | 5.315 | 8.349 | — |
| tree-sparse-file-list | 2.516 | 2.534 | 3.854 | 3.909 | 2.692 | 4.626 | — |
| tree-dense-one-thread | 21.603 | 25.438 | 30.950 | 28.727 | 26.650 | 47.752 | 40.977 |
| tree-dense-four-threads | 36.299 | 40.028 | 24.827 | 25.484 | 44.274 | 31.318 | — |
| repo-fn-output | 4.247 | 4.206 | 5.770 | 5.746 | 4.541 | 12.286 | 13.743 |
| repo-fn-file-list | 2.973 | 2.977 | 4.433 | 4.457 | 3.066 | 11.219 | 3.001 |
| repo-fn-line-count | 3.340 | 3.298 | 4.866 | 4.833 | 3.760 | 11.708 | — |
| kujo-source-tree | 3.912 | 3.865 | 5.338 | 5.271 | 4.082 | 9.860 | — |
| tree-compressed-gzip | 2.885 | 2.853 | 4.300 | 4.374 | 3.927 | 19.369 | — |
| tree-compressed-zstd | 2.487 | 2.481 | 3.984 | 3.870 | 2.609 | 28.467 | — |
| fixed-pattern-file-1000 | 1.715 | 1.725 | 3.185 | 3.121 | 5.792 | 8.981 | 1.884 |
| fixed-pattern-file-10000 | 3.320 | 3.337 | 4.702 | 4.812 | 16.131 | 25.097 | 9.591 |
| source-tree-file-list | 3.314 | 3.324 | 4.746 | 4.850 | 3.597 | 4.596 | 3.533 |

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

- [Raw standard CI benchmark](evidence/output-launch-control-linux.json)
- [Raw controls and traces](evidence/output-launch-control-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
