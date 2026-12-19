# Paired read and write buffer trial

[CI run 50066654581](https://github.com/kujolang/kujo/actions/runs/50066654581) compared
optimized `dc2bfc8c052d547e181e55cf42b5c87cc35340ce` with `f01504a5dd9cd510b29c0f885bc588c0f4fc8a7c` on one Linux x64 runner
(INTEL(R) XEON(R) PLATINUM 8573C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 13/17 |
| New Kujo rg | 23/26 | 26/26 | 13/17 |
| Prior kujo grep | 7/26 | 24/26 | 10/17 |
| New kujo grep | 7/26 | 24/26 | 10/17 |

Kujo rg gained none and lost `startup`, `tree-compressed-zstd` against Blood
on this runner. Blood led or tied on `startup`, `repo-fn-file-list`, `tree-compressed-zstd`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.058 | 3.157 | 3.339 |
| large-no-match | 2.702 | 2.700 | 3.706 |
| large-regex | 3.323 | 3.382 | 4.153 |
| common-count-lines | 3.581 | 3.664 | 9.758 |
| repo-fn-output | 5.007 | 4.931 | 5.551 |
| repo-fn-file-list | 2.576 | 2.654 | 2.535 |
| tree-compressed-zstd | 2.193 | 2.366 | 2.291 |
| tree-four-threads | 2.235 | 2.222 | 2.281 |

## Changes under test

This trial retains [three logical read windows](compact-input-windows.md)
and uses 256 KiB for prefixed regular-file output. The baseline uses
five windows and 512 KiB. No changes to the 64 KiB logical windows,
pipe and terminal output or file validation.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Standalone Kujo rg won 23, 22 and 23 cases. Both numbered output
workloads won in all three suites. Repository listing lost all three.
The large literal and regex comparisons with the prior Kujo build did
not repeat the previous improvements. Restore five logical read windows
and measure the 256 KiB output change independently.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.019 | 0.975 | -4.47% | 3.75% | 2.41% | 2.41% |
| large-literal | 3.157 | 3.339 | 5.46% | 8.69% | 7.92% | 7.92% |
| large-no-match | 2.700 | 3.706 | 27.15% | 25.42% | 20.93% | 25.42% |
| large-literals | 3.717 | 4.367 | 14.88% | 20.23% | 13.40% | 14.88% |
| large-regex | 3.382 | 4.153 | 18.56% | 17.71% | 13.52% | 17.71% |
| common-count-lines | 3.664 | 9.758 | 62.45% | 61.77% | 55.23% | 61.77% |
| common-output | 81.697 | 88.890 | 8.09% | 7.80% | 8.32% | 8.09% |
| common-prefixed-output | 167.263 | 175.646 | 4.77% | 4.86% | 5.38% | 4.86% |
| standard-input | 3.299 | 4.198 | 21.42% | 19.22% | 17.59% | 19.22% |
| tree-one-thread | 2.103 | 2.105 | 0.11% | -4.95% | -0.43% | -0.43% |
| tree-four-threads | 2.222 | 2.281 | 2.58% | -3.92% | 0.48% | 0.48% |
| tree-sparse-one-thread | 4.808 | 5.041 | 4.62% | 1.87% | 3.58% | 3.58% |
| tree-sparse-four-threads | 3.334 | 3.602 | 7.44% | 5.45% | 8.47% | 7.44% |
| tree-sparse-line-count | 3.316 | 3.539 | 6.31% | 4.31% | 6.82% | 6.31% |
| tree-sparse-file-list | 2.193 | 2.229 | 1.60% | 14.16% | 1.77% | 1.77% |
| tree-dense-one-thread | 75.415 | 79.218 | 4.80% | 4.63% | 4.64% | 4.64% |
| tree-dense-four-threads | 77.001 | 79.097 | 2.65% | 3.13% | 3.35% | 3.13% |
| repo-fn-output | 4.931 | 5.551 | 11.16% | -2.37% | 6.04% | 6.04% |
| repo-fn-file-list | 2.654 | 2.535 | -4.68% | -2.92% | -4.79% | -4.68% |
| repo-fn-line-count | 2.912 | 3.135 | 7.11% | 7.52% | 7.89% | 7.52% |
| kujo-source-tree | 3.174 | 3.189 | 0.48% | 1.27% | 1.79% | 1.27% |
| tree-compressed-gzip | 2.837 | 3.648 | 22.23% | 22.30% | 25.14% | 22.30% |
| tree-compressed-zstd | 2.366 | 2.291 | -3.26% | 1.32% | -0.98% | -0.98% |
| fixed-pattern-file-1000 | 1.501 | 4.434 | 66.14% | 65.29% | 66.07% | 66.07% |
| fixed-pattern-file-10000 | 2.939 | 12.808 | 77.05% | 77.80% | 76.85% | 77.05% |
| source-tree-file-list | 2.661 | 2.902 | 8.30% | 4.25% | 7.43% | 7.43% |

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
| startup | 1.019 | 0.975 | -4.47% | 0.96× | -5.14% | 0.966–1.106 |
| large-literal | 3.157 | 3.339 | 5.46% | 1.06× | -3.24% | 0.979–1.057 |
| large-no-match | 2.700 | 3.706 | 27.15% | 1.37× | 0.10% | 0.933–1.040 |
| large-literals | 3.717 | 4.367 | 14.88% | 1.17× | 1.74% | 0.926–1.008 |
| large-regex | 3.382 | 4.153 | 18.56% | 1.23× | -1.78% | 0.972–1.040 |
| common-count-lines | 3.664 | 9.758 | 62.45% | 2.66× | -2.30% | 0.922–1.100 |
| common-output | 81.697 | 88.890 | 8.09% | 1.09× | -0.08% | 0.994–1.003 |
| common-prefixed-output | 167.263 | 175.646 | 4.77% | 1.05× | 0.49% | 0.872–1.014 |
| standard-input | 3.299 | 4.198 | 21.42% | 1.27× | 0.99% | 0.954–1.049 |
| tree-one-thread | 2.103 | 2.105 | 0.11% | 1.00× | -1.38% | 0.989–1.053 |
| tree-four-threads | 2.222 | 2.281 | 2.58% | 1.03× | 0.58% | 0.957–1.062 |
| tree-sparse-one-thread | 4.808 | 5.041 | 4.62% | 1.05× | -0.52% | 0.979–1.028 |
| tree-sparse-four-threads | 3.334 | 3.602 | 7.44% | 1.08× | -0.24% | 0.976–1.045 |
| tree-sparse-line-count | 3.316 | 3.539 | 6.31% | 1.07× | -1.45% | 0.995–1.048 |
| tree-sparse-file-list | 2.193 | 2.229 | 1.60% | 1.02× | -3.00% | 0.938–1.040 |
| tree-dense-one-thread | 75.415 | 79.218 | 4.80% | 1.05× | 0.23% | 0.980–1.006 |
| tree-dense-four-threads | 77.001 | 79.097 | 2.65% | 1.03× | -0.38% | 0.996–1.011 |
| repo-fn-output | 4.931 | 5.551 | 11.16% | 1.13× | 1.51% | 0.890–1.091 |
| repo-fn-file-list | 2.654 | 2.535 | -4.68% | 0.96× | -3.02% | 0.981–1.089 |
| repo-fn-line-count | 2.912 | 3.135 | 7.11% | 1.08× | -0.76% | 0.980–1.029 |
| kujo-source-tree | 3.174 | 3.189 | 0.48% | 1.00× | -1.29% | 0.982–1.034 |
| tree-compressed-gzip | 2.837 | 3.648 | 22.23% | 1.29× | -1.28% | 0.975–1.020 |
| tree-compressed-zstd | 2.366 | 2.291 | -3.26% | 0.97× | -7.85% | 1.029–1.146 |
| fixed-pattern-file-1000 | 1.501 | 4.434 | 66.14% | 2.95× | -3.50% | 0.990–1.057 |
| fixed-pattern-file-10000 | 2.939 | 12.808 | 77.05% | 4.36× | -2.19% | 0.990–1.042 |
| source-tree-file-list | 2.661 | 2.902 | 8.30% | 1.09× | -0.63% | 0.973–1.100 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.204 | 2.014 | 2.091 | 0.856–0.979 |
| tree-sparse-one-thread | 5.375 | 4.764 | 5.008 | 0.845–0.915 |
| tree-sparse-four-threads | 3.524 | 3.172 | 3.446 | 0.885–0.929 |
| tree-sparse-line-count | 3.592 | 3.304 | 3.567 | 0.898–0.955 |
| kujo-source-tree | 3.270 | 3.058 | 3.146 | 0.907–0.992 |
| source-tree-file-list | 2.807 | 2.719 | 2.828 | 0.935–1.005 |
| tree-dense-four-threads | 76.904 | 77.022 | 79.400 | 0.999–1.006 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 156.877 | 30.811 |
| regular | kujo-rg | 156.945 | 30.530 |
| regular | bgrep | 165.888 | 39.451 |
| tmpfs | prior-kujo-rg | 19.914 | 19.733 |
| tmpfs | kujo-rg | 19.554 | 19.395 |
| tmpfs | bgrep | 28.509 | 28.217 |
| discard | prior-kujo-rg | 7.265 | 7.180 |
| discard | kujo-rg | 7.288 | 7.204 |
| discard | bgrep | 15.875 | 15.779 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.811 | 2.760 | 3.082 |
| large-no-match | 2.745 | 2.735 | 3.591 |
| large-regex | 3.529 | 3.603 | 4.284 |
| common-prefixed-output | 31.034 | 30.521 | 39.553 |
| tree-one-thread | 1.672 | 1.704 | 1.750 |
| tree-four-threads | 3.112 | 3.127 | 3.061 |
| tree-sparse-one-thread | 4.484 | 4.487 | 4.754 |
| tree-sparse-four-threads | 8.091 | 7.990 | 8.389 |
| tree-sparse-line-count | 8.013 | 8.056 | 8.664 |
| tree-dense-one-thread | 13.994 | 14.234 | 17.891 |
| tree-dense-four-threads | 22.025 | 21.927 | 17.814 |
| repo-fn-output | 6.384 | 6.305 | 6.311 |
| repo-fn-file-list | 3.722 | 3.819 | 3.502 |
| kujo-source-tree | 2.703 | 2.711 | 2.860 |
| tree-compressed-zstd | 3.274 | 3.293 | 1.824 |
| source-tree-file-list | 2.370 | 2.371 | 2.569 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.969 | 1.019 | 1.923 | 1.919 | 0.975 | 1.927 | 0.662 |
| large-literal | 3.058 | 3.157 | 4.244 | 4.264 | 3.339 | 4.540 | 6.330 |
| large-no-match | 2.702 | 2.700 | 4.083 | 3.952 | 3.706 | 4.201 | 8.698 |
| large-literals | 3.783 | 3.717 | 5.076 | 4.759 | 4.367 | 6.193 | 9.442 |
| large-regex | 3.323 | 3.382 | 4.735 | 4.743 | 4.153 | 4.629 | 2.945 |
| common-count-lines | 3.581 | 3.664 | 4.690 | 4.974 | 9.758 | 16.977 | 10.527 |
| common-output | 81.635 | 81.697 | 82.956 | 82.560 | 88.890 | 101.247 | 95.218 |
| common-prefixed-output | 168.093 | 167.263 | 169.010 | 169.092 | 175.646 | 208.912 | 204.299 |
| standard-input | 3.332 | 3.299 | 4.744 | 4.679 | 4.198 | 5.368 | 6.453 |
| tree-one-thread | 2.074 | 2.103 | 3.327 | 3.267 | 2.105 | 4.050 | 1.900 |
| tree-four-threads | 2.235 | 2.222 | 3.420 | 3.470 | 2.281 | 5.468 | — |
| tree-sparse-one-thread | 4.783 | 4.808 | 6.020 | 6.013 | 5.041 | 6.771 | 4.812 |
| tree-sparse-four-threads | 3.326 | 3.334 | 4.601 | 4.504 | 3.602 | 6.710 | — |
| tree-sparse-line-count | 3.269 | 3.316 | 4.625 | 4.500 | 3.539 | 6.889 | — |
| tree-sparse-file-list | 2.129 | 2.193 | 3.404 | 3.381 | 2.229 | 4.112 | — |
| tree-dense-one-thread | 75.592 | 75.415 | 76.726 | 76.446 | 79.218 | 91.043 | 90.254 |
| tree-dense-four-threads | 76.707 | 77.001 | 78.336 | 78.376 | 79.097 | 81.765 | — |
| repo-fn-output | 5.007 | 4.931 | 6.183 | 6.208 | 5.551 | 12.447 | 16.775 |
| repo-fn-file-list | 2.576 | 2.654 | 3.813 | 3.869 | 2.535 | 10.155 | 2.410 |
| repo-fn-line-count | 2.890 | 2.912 | 4.207 | 4.123 | 3.135 | 10.429 | — |
| kujo-source-tree | 3.133 | 3.174 | 4.388 | 4.466 | 3.189 | 8.450 | — |
| tree-compressed-gzip | 2.801 | 2.837 | 4.032 | 4.080 | 3.648 | 15.567 | — |
| tree-compressed-zstd | 2.193 | 2.366 | 3.668 | 3.407 | 2.291 | 20.389 | — |
| fixed-pattern-file-1000 | 1.451 | 1.501 | 2.592 | 2.574 | 4.434 | 7.529 | 1.588 |
| fixed-pattern-file-10000 | 2.877 | 2.939 | 4.123 | 4.094 | 12.808 | 22.271 | 9.020 |
| source-tree-file-list | 2.645 | 2.661 | 3.872 | 3.837 | 2.902 | 3.613 | 2.846 |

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
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-balance-regular-output-writes-against-scan-memory-001`.

- [Raw standard CI benchmark](evidence/balanced-search-buffers-linux.json)
- [Raw controls and traces](evidence/balanced-search-buffers-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
