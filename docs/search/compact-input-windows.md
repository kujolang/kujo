# Compact input windows

[CI run 50060346080](https://github.com/kujolang/kujo/actions/runs/50060346080) compared
optimized `5895766bc97d5d3c3ca92bdd4b7477e750ccecf6` with `f01504a5dd9cd510b29c0f885bc588c0f4fc8a7c` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 23/26 | 26/26 | 14/17 |
| New Kujo rg | 23/26 | 26/26 | 14/17 |
| Prior kujo grep | 5/26 | 22/26 | 10/17 |
| New kujo grep | 5/26 | 24/26 | 10/17 |

Kujo rg gained `startup`, `large-literal`, `tree-dense-four-threads` and lost `common-prefixed-output`, `tree-sparse-file-list`, `tree-compressed-zstd` against Blood
on this runner. Blood led or tied on `common-prefixed-output`, `tree-sparse-file-list`, `tree-compressed-zstd`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.981 | 3.641 | 3.940 |
| large-no-match | 3.787 | 3.684 | 4.069 |
| large-regex | 3.797 | 3.697 | 4.036 |
| common-count-lines | 3.772 | 3.803 | 8.351 |
| repo-fn-output | 4.287 | 4.434 | 4.519 |
| repo-fn-file-list | 3.041 | 3.069 | 3.079 |
| tree-compressed-zstd | 2.628 | 2.960 | 2.783 |
| tree-four-threads | 2.664 | 2.759 | 2.842 |

## Changes under test

This extends the [compact output trial](compact-numbered-buffer.md)
by reducing sustained positioned reads from five logical windows to
three (320 to 192 KiB). Each worker can save 128 KiB in scan buffer
capacity for files at least 1 MiB long. Early exits can now read up
to 128 KiB extra instead of 256 KiB. The BOM probe, alignment, record
boundaries and actual EOF reads remain unchanged. There are no new
dependencies, privilege changes or unsafe operations.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Standalone Kujo rg won 23 of 26 on each pass. Large literal won all
three. Prefixed output lost three times and dense single-worker output
lost twice. In the primary run prefixed output ranged from 47 to 93 ms
for Kujo and 57 to 118 ms for Blood. On tmpfs the replay favored Kujo
28.42 to 37.29 ms. These replays do not replace the scored timings.
The paired baseline also lost cases. Performance on this EPYC 7763
runner is not directly comparable to the earlier EPYC 9V74.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.542 | 1.634 | 5.63% | 0.65% | 4.27% | 4.27% |
| large-literal | 3.641 | 3.940 | 7.60% | 3.47% | 1.57% | 3.47% |
| large-no-match | 3.684 | 4.069 | 9.47% | 13.10% | 9.41% | 9.47% |
| large-literals | 3.795 | 4.011 | 5.37% | 9.33% | 6.13% | 6.13% |
| large-regex | 3.697 | 4.036 | 8.41% | 5.56% | 8.38% | 8.38% |
| common-count-lines | 3.803 | 8.351 | 54.45% | 53.14% | 56.07% | 54.45% |
| common-output | 26.860 | 41.889 | 35.88% | 16.77% | 16.47% | 16.77% |
| common-prefixed-output | 84.377 | 72.225 | -16.83% | -14.06% | -17.75% | -16.83% |
| standard-input | 3.844 | 4.319 | 10.99% | 11.25% | 12.99% | 11.25% |
| tree-one-thread | 3.004 | 3.102 | 3.17% | 2.39% | 1.56% | 2.39% |
| tree-four-threads | 2.759 | 2.842 | 2.92% | 3.86% | 4.88% | 3.86% |
| tree-sparse-one-thread | 11.019 | 11.217 | 1.77% | 1.52% | 0.57% | 1.52% |
| tree-sparse-four-threads | 5.313 | 5.691 | 6.64% | 4.65% | 16.91% | 6.64% |
| tree-sparse-line-count | 5.676 | 5.901 | 3.80% | 5.27% | 4.63% | 4.63% |
| tree-sparse-file-list | 2.946 | 2.932 | -0.46% | 2.99% | 4.90% | 2.99% |
| tree-dense-one-thread | 23.380 | 28.838 | 18.93% | -58.54% | -51.19% | -51.19% |
| tree-dense-four-threads | 26.752 | 26.999 | 0.92% | 8.50% | -22.66% | 0.92% |
| repo-fn-output | 4.434 | 4.519 | 1.87% | 9.48% | 5.61% | 5.61% |
| repo-fn-file-list | 3.069 | 3.079 | 0.30% | 2.23% | 2.70% | 2.23% |
| repo-fn-line-count | 3.360 | 3.808 | 11.77% | 10.76% | 10.66% | 10.76% |
| kujo-source-tree | 4.133 | 4.338 | 4.73% | 3.55% | 6.19% | 4.73% |
| tree-compressed-gzip | 3.601 | 4.163 | 13.48% | 12.48% | 12.43% | 12.48% |
| tree-compressed-zstd | 2.960 | 2.783 | -6.37% | -1.01% | 4.22% | -1.01% |
| fixed-pattern-file-1000 | 1.755 | 5.665 | 69.02% | 69.60% | 68.67% | 69.02% |
| fixed-pattern-file-10000 | 3.432 | 16.225 | 78.85% | 78.93% | 78.80% | 78.85% |
| source-tree-file-list | 3.416 | 3.711 | 7.95% | 3.75% | 5.30% | 5.30% |

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-four-threads. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 59 / 5 | 94 / 5 | 4 / 70 |
| large-no-match | 59 / 5 | 94 / 5 | 4 / 70 |
| large-regex | 59 / 11 | 94 / 11 | 4 / 70 |
| repo-fn-output | 390 / 17 | 390 / 18 | 4 / 205 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |
| tree-four-threads | 4 / 201 | 4 / 201 | 4 / 198 |

| Build | Repository payload | EOF | End seeks |
| --- | ---: | ---: | ---: |
| kujo-rg | 224 | 162 | 0 |
| bgrep | 194 | 4 | 0 |

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.



| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.542 | 1.634 | 5.63% | 1.06× | 6.44% | 0.732–1.379 |
| large-literal | 3.641 | 3.940 | 7.60% | 1.08× | 8.53% | 0.833–1.050 |
| large-no-match | 3.684 | 4.069 | 9.47% | 1.10× | 2.73% | 0.832–1.029 |
| large-literals | 3.795 | 4.011 | 5.37% | 1.06× | 1.08% | 0.920–1.005 |
| large-regex | 3.697 | 4.036 | 8.41% | 1.09× | 2.65% | 0.962–0.990 |
| common-count-lines | 3.803 | 8.351 | 54.45% | 2.20× | -0.82% | 0.935–1.039 |
| common-output | 26.860 | 41.889 | 35.88% | 1.56× | -2.60% | 0.885–1.776 |
| common-prefixed-output | 84.377 | 72.225 | -16.83% | 0.86× | -66.10% | 0.901–1.826 |
| standard-input | 3.844 | 4.319 | 10.99% | 1.12× | -4.52% | 1.009–1.060 |
| tree-one-thread | 3.004 | 3.102 | 3.17% | 1.03× | -0.62% | 0.988–1.054 |
| tree-four-threads | 2.759 | 2.842 | 2.92% | 1.03× | -3.58% | 0.967–1.071 |
| tree-sparse-one-thread | 11.019 | 11.217 | 1.77% | 1.02× | -0.80% | 0.986–1.034 |
| tree-sparse-four-threads | 5.313 | 5.691 | 6.64% | 1.07× | -0.81% | 0.994–1.050 |
| tree-sparse-line-count | 5.676 | 5.901 | 3.80% | 1.04× | -3.12% | 0.928–1.072 |
| tree-sparse-file-list | 2.946 | 2.932 | -0.46% | 1.00× | -8.57% | 1.024–1.223 |
| tree-dense-one-thread | 23.380 | 28.838 | 18.93% | 1.23× | 1.60% | 0.813–1.070 |
| tree-dense-four-threads | 26.752 | 26.999 | 0.92% | 1.01× | 31.59% | 0.543–1.354 |
| repo-fn-output | 4.434 | 4.519 | 1.87% | 1.02× | -3.42% | 0.994–1.137 |
| repo-fn-file-list | 3.069 | 3.079 | 0.30% | 1.00× | -0.93% | 0.974–1.151 |
| repo-fn-line-count | 3.360 | 3.808 | 11.77% | 1.13× | -1.94% | 0.967–1.093 |
| kujo-source-tree | 4.133 | 4.338 | 4.73% | 1.05× | 1.66% | 0.968–1.018 |
| tree-compressed-gzip | 3.601 | 4.163 | 13.48% | 1.16× | -1.10% | 0.959–1.053 |
| tree-compressed-zstd | 2.960 | 2.783 | -6.37% | 0.94× | -12.62% | 1.026–1.199 |
| fixed-pattern-file-1000 | 1.755 | 5.665 | 69.02% | 3.23× | -3.10% | 0.993–1.037 |
| fixed-pattern-file-10000 | 3.432 | 16.225 | 78.85% | 4.73× | -1.29% | 0.983–1.067 |
| source-tree-file-list | 3.416 | 3.711 | 7.95% | 1.09× | 1.12% | 0.973–1.010 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 3.251 | 2.981 | 3.025 | 0.901–0.932 |
| tree-sparse-one-thread | 11.687 | 10.432 | 10.547 | 0.859–0.923 |
| tree-sparse-four-threads | 5.612 | 5.118 | 5.363 | 0.900–0.938 |
| tree-sparse-line-count | 5.617 | 5.207 | 5.466 | 0.892–0.948 |
| kujo-source-tree | 4.148 | 3.998 | 4.141 | 0.914–1.117 |
| source-tree-file-list | 3.574 | 3.369 | 3.632 | 0.916–0.975 |
| tree-dense-four-threads | 25.661 | 44.561 | 26.935 | 0.907–1.867 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 82.469 | 46.341 |
| regular | kujo-rg | 93.089 | 48.318 |
| regular | bgrep | 68.020 | 55.877 |
| tmpfs | prior-kujo-rg | 27.874 | 27.656 |
| tmpfs | kujo-rg | 28.421 | 28.171 |
| tmpfs | bgrep | 37.290 | 37.037 |
| discard | prior-kujo-rg | 8.809 | 8.665 |
| discard | kujo-rg | 8.770 | 8.652 |
| discard | bgrep | 17.830 | 17.579 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.759 | 3.641 | 3.828 |
| large-no-match | 3.550 | 3.403 | 3.806 |
| large-regex | 4.068 | 3.913 | 4.267 |
| common-prefixed-output | 45.936 | 47.078 | 57.093 |
| tree-one-thread | 2.745 | 2.737 | 2.826 |
| tree-four-threads | 4.671 | 4.687 | 4.598 |
| tree-sparse-one-thread | 10.357 | 10.393 | 10.602 |
| tree-sparse-four-threads | 16.692 | 16.602 | 16.569 |
| tree-sparse-line-count | 14.858 | 14.790 | 15.143 |
| tree-dense-one-thread | 21.281 | 20.791 | 24.535 |
| tree-dense-four-threads | 30.245 | 30.694 | 25.134 |
| repo-fn-output | 9.607 | 10.017 | 9.300 |
| repo-fn-file-list | 5.410 | 5.430 | 5.347 |
| kujo-source-tree | 3.777 | 3.789 | 4.028 |
| tree-compressed-zstd | 4.171 | 4.075 | 2.410 |
| source-tree-file-list | 3.493 | 3.424 | 3.693 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.648 | 1.542 | 3.174 | 3.295 | 1.634 | 2.987 | 1.089 |
| large-literal | 3.981 | 3.641 | 5.400 | 5.228 | 3.940 | 5.806 | 5.972 |
| large-no-match | 3.787 | 3.684 | 5.418 | 5.153 | 4.069 | 5.526 | 7.943 |
| large-literals | 3.837 | 3.795 | 5.415 | 5.246 | 4.011 | 6.138 | 9.229 |
| large-regex | 3.797 | 3.697 | 5.438 | 5.156 | 4.036 | 5.327 | 3.053 |
| common-count-lines | 3.772 | 3.803 | 5.518 | 5.477 | 8.351 | 23.307 | 11.474 |
| common-output | 26.180 | 26.860 | 37.866 | 26.978 | 41.889 | 55.485 | 42.311 |
| common-prefixed-output | 50.800 | 84.377 | 94.152 | 68.374 | 72.225 | 131.562 | 100.369 |
| standard-input | 3.678 | 3.844 | 5.492 | 5.512 | 4.319 | 5.650 | 5.909 |
| tree-one-thread | 2.985 | 3.004 | 4.398 | 4.375 | 3.102 | 6.466 | 2.715 |
| tree-four-threads | 2.664 | 2.759 | 4.264 | 4.204 | 2.842 | 6.293 | — |
| tree-sparse-one-thread | 10.932 | 11.019 | 12.623 | 12.485 | 11.217 | 14.577 | 11.233 |
| tree-sparse-four-threads | 5.271 | 5.313 | 7.050 | 6.736 | 5.691 | 9.904 | — |
| tree-sparse-line-count | 5.505 | 5.676 | 7.184 | 7.193 | 5.901 | 9.334 | — |
| tree-sparse-file-list | 2.713 | 2.946 | 4.323 | 4.333 | 2.932 | 5.124 | — |
| tree-dense-one-thread | 23.760 | 23.380 | 28.437 | 32.111 | 28.838 | 50.983 | 45.392 |
| tree-dense-four-threads | 39.105 | 26.752 | 41.393 | 39.444 | 26.999 | 41.062 | — |
| repo-fn-output | 4.287 | 4.434 | 5.843 | 5.848 | 4.519 | 12.210 | 13.772 |
| repo-fn-file-list | 3.041 | 3.069 | 4.425 | 4.495 | 3.079 | 11.926 | 3.096 |
| repo-fn-line-count | 3.296 | 3.360 | 4.808 | 4.821 | 3.808 | 12.026 | — |
| kujo-source-tree | 4.203 | 4.133 | 5.841 | 5.858 | 4.338 | 10.517 | — |
| tree-compressed-gzip | 3.562 | 3.601 | 5.255 | 5.399 | 4.163 | 21.625 | — |
| tree-compressed-zstd | 2.628 | 2.960 | 4.216 | 4.296 | 2.783 | 29.837 | — |
| fixed-pattern-file-1000 | 1.702 | 1.755 | 3.114 | 3.068 | 5.665 | 8.910 | 1.891 |
| fixed-pattern-file-10000 | 3.388 | 3.432 | 4.843 | 4.879 | 16.225 | 25.167 | 9.975 |
| source-tree-file-list | 3.455 | 3.416 | 4.888 | 4.848 | 3.711 | 4.801 | 3.605 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 89 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-qualify-compact-aligned-bulk-reads-and-output-buffers-001`.

- [Raw standard CI benchmark](evidence/compact-input-windows-linux.json)
- [Raw controls and traces](evidence/compact-input-windows-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
