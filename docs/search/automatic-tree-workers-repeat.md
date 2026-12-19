# Linux worker selection for match listings and compressed trees

[CI run 50290068271](https://github.com/kujolang/kujo/actions/runs/50290068271) compared
optimized `b1f38d3f99c192a7fe401e7479003e25d7837557` with `789292c1a7ea565e9be1d21a84f669e5df58e4d0` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 13/17 |
| Candidate Kujo rg | 25/26 | 25/26 | 12/17 |
| Prior kujo grep | 5/26 | 23/26 | 10/17 |
| Candidate kujo grep | 7/26 | 22/26 | 10/17 |

Kujo rg gained none and lost `common-prefixed-output` against Blood
on this runner. Blood led or tied on `common-prefixed-output`.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 47.497 | 91.700 | 76.676 |
| tree-four-threads | 2.707 | 2.644 | 2.797 |
| tree-dense-one-thread | 22.377 | 25.311 | 27.549 |
| tree-dense-four-threads | 23.635 | 40.789 | 44.976 |
| startup | 1.478 | 1.467 | 1.520 |
| large-literal | 4.239 | 4.245 | 4.293 |
| large-no-match | 3.989 | 3.973 | 4.279 |
| large-regex | 4.815 | 4.773 | 5.078 |
| common-count-lines | 4.791 | 4.829 | 9.414 |
| repo-fn-output | 4.528 | 4.544 | 4.829 |
| repo-fn-file-list | 3.310 | 3.311 | 3.370 |
| tree-compressed-gzip | 3.379 | 3.204 | 4.122 |
| tree-compressed-zstd | 2.750 | 2.737 | 2.811 |
| tree-sparse-one-thread | 10.661 | 10.738 | 10.906 |

## Implementation and scope

The [prior build](serial-file-blocks.md) is the paired baseline.
The original worker scaling controls showed that three workers often
finished short listings and compressed trees faster than four. The new
Linux policy uses one fewer worker for automatic parallel searches with
at least four available workers when searching compressed files or
listing paths by match status. The caller participates. The default
count remains subject to Kujo's existing 12-worker limit before adjustment.

Explicit positive thread counts, small pools, plain --files, sorted
searches and non-Linux worker selection are unchanged. Repository listing
here is -Fl, so the engine still searches file contents. No matcher, filter,
decompression limits, file validation, EOF checks or scoring rules changed.
Large CPU-bound trees on higher core counts were not timed. Losing one
worker may reduce throughput there. Explicit -j controls remain available.

### Thread creation in separate Linux replays

Counts include clone and clone3 calls. Timing samples do not run under strace.

| Scenario | Prior Kujo rg | Candidate Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| repo-fn-file-list | 3 | 2 | 3 |
| tree-compressed-zstd | 3 | 2 | 0 |
| tree-compressed-gzip | 3 | 2 | 0 |
| tree-four-threads | 3 | 3 | 3 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 39.277 | 20.906 |
| regular | kujo-rg | 34.908 | 20.892 |
| regular | bgrep | 29.132 | 26.449 |
| tmpfs | prior-kujo-rg | 12.709 | 12.519 |
| tmpfs | kujo-rg | 12.706 | 12.498 |
| tmpfs | bgrep | 18.054 | 17.838 |
| discard | prior-kujo-rg | 4.364 | 4.250 |
| discard | kujo-rg | 4.454 | 4.324 |
| discard | bgrep | 8.552 | 8.405 |

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

This [independent repeat of the same revision](automatic-tree-workers.md)
scored 25, 24 and 24 versus Blood. The previous build scored 26, 24 and
23. Geometric mean savings versus Blood were 16.76%, 16.75% and 17.40%.
Relative to prior Kujo across the full suite the candidate took 5.19%,
1.61% and 0.04% longer. Listing and Zstd won each pass versus Blood.
Both large pattern files saved over half the time throughout. Prefixed
output lost all three passes. Dense serial output and large literal
each lost once. None of those cases use the changed worker policy.
The experiment does not identify the cause of those elapsed-time losses.

### CPU and elapsed time on the scored workloads

CPU is the median of user plus system time per sample. Elapsed time includes waiting. Times are milliseconds.

| Workload | Pass | CPU prior | CPU now | CPU saved | Elapsed prior | Elapsed now | Elapsed saved |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 1 | 5.734 | 4.933 | 13.97% | 3.310 | 3.311 | -0.01% |
| repo-fn-file-list | 2 | 5.610 | 4.888 | 12.87% | 3.234 | 3.226 | 0.24% |
| repo-fn-file-list | 3 | 5.502 | 5.050 | 8.22% | 3.336 | 3.333 | 0.10% |
| tree-compressed-zstd | 1 | 4.466 | 3.808 | 14.73% | 2.750 | 2.737 | 0.48% |
| tree-compressed-zstd | 2 | 4.574 | 3.905 | 14.63% | 2.803 | 2.802 | 0.02% |
| tree-compressed-zstd | 3 | 4.524 | 3.902 | 13.75% | 2.765 | 2.780 | -0.52% |
| tree-compressed-gzip | 1 | 6.646 | 5.193 | 21.86% | 3.379 | 3.204 | 5.18% |
| tree-compressed-gzip | 2 | 6.385 | 5.236 | 18.00% | 3.308 | 3.187 | 3.67% |
| tree-compressed-gzip | 3 | 6.763 | 5.232 | 22.64% | 3.410 | 3.218 | 5.62% |

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.467 | 1.520 | 3.48% | 7.23% | 4.08% | 4.08% |
| large-literal | 4.245 | 4.293 | 1.13% | 3.55% | -4.13% | 1.13% |
| large-no-match | 3.973 | 4.279 | 7.17% | 7.02% | 6.22% | 7.02% |
| large-literals | 4.684 | 4.721 | 0.80% | 4.18% | 4.62% | 4.18% |
| large-regex | 4.773 | 5.078 | 6.01% | 4.96% | 2.74% | 4.96% |
| common-count-lines | 4.829 | 9.414 | 48.70% | 50.45% | 47.74% | 48.70% |
| common-output | 26.775 | 33.347 | 19.71% | 21.50% | 24.32% | 21.50% |
| common-prefixed-output | 91.700 | 76.676 | -19.59% | -10.16% | -10.79% | -10.79% |
| standard-input | 4.052 | 4.508 | 10.11% | 9.53% | 9.21% | 9.53% |
| tree-one-thread | 3.227 | 3.353 | 3.75% | 1.71% | 2.98% | 2.98% |
| tree-four-threads | 2.644 | 2.797 | 5.47% | 6.81% | 3.62% | 5.47% |
| tree-sparse-one-thread | 10.738 | 10.906 | 1.54% | 1.77% | 0.73% | 1.54% |
| tree-sparse-four-threads | 5.287 | 5.571 | 5.09% | 4.25% | 5.15% | 5.09% |
| tree-sparse-line-count | 5.362 | 5.640 | 4.94% | 4.93% | 4.77% | 4.93% |
| tree-sparse-file-list | 2.656 | 2.817 | 5.68% | 4.32% | 2.03% | 4.32% |
| tree-dense-one-thread | 25.311 | 27.549 | 8.13% | -26.80% | 18.07% | 8.13% |
| tree-dense-four-threads | 40.789 | 44.976 | 9.31% | 15.13% | 17.91% | 15.13% |
| repo-fn-output | 4.544 | 4.829 | 5.89% | 8.24% | 7.32% | 7.32% |
| repo-fn-file-list | 3.311 | 3.370 | 1.76% | 3.18% | 1.65% | 1.76% |
| repo-fn-line-count | 3.641 | 4.021 | 9.45% | 10.24% | 10.42% | 10.24% |
| kujo-source-tree | 4.222 | 4.401 | 4.07% | 4.55% | 3.72% | 4.07% |
| tree-compressed-gzip | 3.204 | 4.122 | 22.27% | 22.75% | 22.35% | 22.35% |
| tree-compressed-zstd | 2.737 | 2.811 | 2.63% | 3.73% | 4.40% | 3.73% |
| fixed-pattern-file-1000 | 1.835 | 6.197 | 70.39% | 69.82% | 69.23% | 69.82% |
| fixed-pattern-file-10000 | 3.581 | 16.616 | 78.45% | 78.79% | 78.94% | 78.79% |
| source-tree-file-list | 3.705 | 3.931 | 5.73% | 5.32% | 3.94% | 5.32% |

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
| large-literal | 72 / 5 | 72 / 5 | 4 / 70 |
| large-no-match | 72 / 5 | 72 / 5 | 4 / 70 |
| large-regex | 72 / 11 | 72 / 11 | 4 / 70 |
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
| startup | 1.467 | 1.520 | 3.48% | 1.04× | 0.74% | 0.949–1.015 |
| large-literal | 4.245 | 4.293 | 1.13% | 1.01× | -0.13% | 0.975–1.041 |
| large-no-match | 3.973 | 4.279 | 7.17% | 1.08× | 0.41% | 0.943–1.040 |
| large-literals | 4.684 | 4.721 | 0.80% | 1.01× | -1.84% | 0.968–1.057 |
| large-regex | 4.773 | 5.078 | 6.01% | 1.06× | 0.87% | 0.952–1.060 |
| common-count-lines | 4.829 | 9.414 | 48.70% | 1.95× | -0.81% | 0.973–1.086 |
| common-output | 26.775 | 33.347 | 19.71% | 1.25× | -1.61% | 0.978–1.503 |
| common-prefixed-output | 91.700 | 76.676 | -19.59% | 0.84× | -93.07% | 0.741–2.002 |
| standard-input | 4.052 | 4.508 | 10.11% | 1.11× | -2.36% | 1.000–1.063 |
| tree-one-thread | 3.227 | 3.353 | 3.75% | 1.04× | -0.46% | 0.981–1.023 |
| tree-four-threads | 2.644 | 2.797 | 5.47% | 1.06× | 2.33% | 0.940–1.049 |
| tree-sparse-one-thread | 10.738 | 10.906 | 1.54% | 1.02× | -0.73% | 0.988–1.022 |
| tree-sparse-four-threads | 5.287 | 5.571 | 5.09% | 1.05× | 1.37% | 0.974–1.018 |
| tree-sparse-line-count | 5.362 | 5.640 | 4.94% | 1.05× | -0.89% | 0.986–1.026 |
| tree-sparse-file-list | 2.656 | 2.817 | 5.68% | 1.06× | 1.71% | 0.964–1.020 |
| tree-dense-one-thread | 25.311 | 27.549 | 8.13% | 1.09× | -13.11% | 0.986–1.965 |
| tree-dense-four-threads | 40.789 | 44.976 | 9.31% | 1.10× | -72.58% | 0.578–1.941 |
| repo-fn-output | 4.544 | 4.829 | 5.89% | 1.06× | -0.37% | 0.981–1.027 |
| repo-fn-file-list | 3.311 | 3.370 | 1.76% | 1.02× | -0.01% | 0.979–1.042 |
| repo-fn-line-count | 3.641 | 4.021 | 9.45% | 1.10× | 0.73% | 0.963–1.018 |
| kujo-source-tree | 4.222 | 4.401 | 4.07% | 1.04× | -0.30% | 0.988–1.061 |
| tree-compressed-gzip | 3.204 | 4.122 | 22.27% | 1.29× | 5.18% | 0.918–1.021 |
| tree-compressed-zstd | 2.737 | 2.811 | 2.63% | 1.03× | 0.48% | 0.965–1.019 |
| fixed-pattern-file-1000 | 1.835 | 6.197 | 70.39% | 3.38× | -1.39% | 0.973–1.037 |
| fixed-pattern-file-10000 | 3.581 | 16.616 | 78.45% | 4.64× | -1.21% | 0.955–1.040 |
| source-tree-file-list | 3.705 | 3.931 | 5.73% | 1.06× | -0.86% | 0.959–1.032 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 3.259 | 3.164 | 3.325 | 0.928–0.987 |
| tree-four-threads | 2.846 | 2.686 | 3.002 | 0.897–1.039 |
| tree-one-thread | 3.472 | 3.282 | 3.462 | 0.900–0.992 |
| tree-sparse-one-thread | 12.615 | 10.949 | 11.271 | 0.861–0.914 |
| tree-sparse-four-threads | 5.645 | 5.101 | 5.480 | 0.890–0.939 |
| tree-sparse-line-count | 5.811 | 5.338 | 5.679 | 0.901–0.944 |
| kujo-source-tree | 4.430 | 4.212 | 4.390 | 0.927–0.968 |
| source-tree-file-list | 4.015 | 3.741 | 3.955 | 0.917–0.949 |
| tree-dense-four-threads | 25.308 | 40.360 | 28.904 | 0.821–1.755 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 79.183 | 45.781 |
| regular | kujo-rg | 79.196 | 45.826 |
| regular | bgrep | 64.423 | 59.122 |
| tmpfs | prior-kujo-rg | 26.751 | 26.535 |
| tmpfs | kujo-rg | 26.576 | 26.330 |
| tmpfs | bgrep | 39.077 | 38.826 |
| discard | prior-kujo-rg | 9.270 | 9.121 |
| discard | kujo-rg | 9.336 | 9.156 |
| discard | bgrep | 18.579 | 18.403 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.596 | 3.670 | 3.862 |
| large-no-match | 3.602 | 3.658 | 3.933 |
| large-regex | 3.811 | 3.907 | 4.006 |
| common-prefixed-output | 44.571 | 44.998 | 58.891 |
| tree-one-thread | 2.892 | 2.879 | 2.952 |
| tree-four-threads | 4.430 | 4.405 | 4.623 |
| tree-sparse-one-thread | 10.362 | 10.370 | 10.608 |
| tree-sparse-four-threads | 15.029 | 14.889 | 15.141 |
| tree-sparse-line-count | 15.244 | 15.142 | 15.596 |
| tree-dense-one-thread | 20.522 | 20.632 | 26.646 |
| tree-dense-four-threads | 29.698 | 29.679 | 26.993 |
| repo-fn-output | 8.541 | 8.518 | 8.381 |
| repo-fn-file-list | 5.548 | 4.765 | 5.232 |
| kujo-source-tree | 3.836 | 3.790 | 4.082 |
| tree-compressed-gzip | 6.096 | 4.965 | 3.658 |
| tree-compressed-zstd | 4.276 | 3.566 | 2.453 |
| source-tree-file-list | 3.483 | 3.460 | 3.634 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.478 | 1.467 | 2.857 | 2.845 | 1.520 | 2.774 | 1.014 |
| large-literal | 4.239 | 4.245 | 5.913 | 5.873 | 4.293 | 6.103 | 6.307 |
| large-no-match | 3.989 | 3.973 | 5.655 | 5.583 | 4.279 | 5.965 | 8.353 |
| large-literals | 4.599 | 4.684 | 6.240 | 6.246 | 4.721 | 6.873 | 10.475 |
| large-regex | 4.815 | 4.773 | 6.537 | 6.596 | 5.078 | 6.485 | 4.070 |
| common-count-lines | 4.791 | 4.829 | 6.357 | 6.563 | 9.414 | 23.510 | 12.315 |
| common-output | 26.351 | 26.775 | 32.452 | 27.617 | 33.347 | 54.831 | 49.241 |
| common-prefixed-output | 47.497 | 91.700 | 81.713 | 53.996 | 76.676 | 132.445 | 99.289 |
| standard-input | 3.958 | 4.052 | 5.694 | 5.630 | 4.508 | 5.879 | 6.192 |
| tree-one-thread | 3.212 | 3.227 | 4.802 | 4.770 | 3.353 | 6.803 | 2.812 |
| tree-four-threads | 2.707 | 2.644 | 4.042 | 4.092 | 2.797 | 6.641 | — |
| tree-sparse-one-thread | 10.661 | 10.738 | 12.090 | 12.264 | 10.906 | 14.268 | 11.080 |
| tree-sparse-four-threads | 5.361 | 5.287 | 6.895 | 6.947 | 5.571 | 9.299 | — |
| tree-sparse-line-count | 5.314 | 5.362 | 6.916 | 6.930 | 5.640 | 9.422 | — |
| tree-sparse-file-list | 2.703 | 2.656 | 4.232 | 4.199 | 2.817 | 4.810 | — |
| tree-dense-one-thread | 22.377 | 25.311 | 28.657 | 26.216 | 27.549 | 42.497 | 44.554 |
| tree-dense-four-threads | 23.635 | 40.789 | 25.343 | 38.536 | 44.976 | 31.674 | — |
| repo-fn-output | 4.528 | 4.544 | 6.011 | 6.182 | 4.829 | 12.550 | 14.014 |
| repo-fn-file-list | 3.310 | 3.311 | 4.987 | 4.947 | 3.370 | 11.848 | 3.305 |
| repo-fn-line-count | 3.668 | 3.641 | 5.248 | 5.345 | 4.021 | 12.103 | — |
| kujo-source-tree | 4.209 | 4.222 | 5.820 | 5.970 | 4.401 | 10.397 | — |
| tree-compressed-gzip | 3.379 | 3.204 | 4.877 | 4.928 | 4.122 | 20.941 | — |
| tree-compressed-zstd | 2.750 | 2.737 | 4.352 | 4.233 | 2.811 | 29.933 | — |
| fixed-pattern-file-1000 | 1.810 | 1.835 | 3.369 | 3.304 | 6.197 | 9.558 | 1.993 |
| fixed-pattern-file-10000 | 3.538 | 3.581 | 5.179 | 5.079 | 16.616 | 25.796 | 10.165 |
| source-tree-file-list | 3.674 | 3.705 | 5.222 | 5.209 | 3.931 | 5.077 | 3.705 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

The local macOS x64 harness passed 96 tests, including automatic
selection, small pools and explicit counts. The Linux workflow exercised
the Linux policy. The local harness uses Rust 1.96 with static PCRE2,
locked offline dependencies and checkout search modules. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-18-gpt-6-reduce-automatic-worker-overhead-for-match-listing-and-compressed-search-001`.

- [Raw standard CI benchmark](evidence/automatic-tree-workers-repeat-linux.json)
- [Raw controls and traces](evidence/automatic-tree-workers-repeat-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
