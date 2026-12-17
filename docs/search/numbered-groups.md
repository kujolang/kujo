# Numbered runs and parallel ignore discovery

[CI run 49978299758](https://github.com/kujolang/kujo/actions/runs/49978299758) compared
optimized `21dda477b6b5ef0abc2f48fd6a9a9fc02688f356` with `51ae1d0c8425f0b11999817f818079ee0f695d7b` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 14/17 |
| New Kujo rg | 23/26 | 26/26 | 14/17 |
| Prior kujo grep | 7/26 | 21/26 | 10/17 |
| New kujo grep | 6/26 | 22/26 | 10/17 |

Kujo rg gained `tree-dense-four-threads` and lost `tree-one-thread`, `tree-four-threads`, `tree-sparse-one-thread` against Blood
on this runner. Blood led or tied on `tree-one-thread`, `tree-four-threads`, `tree-sparse-one-thread`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.305 | 3.397 | 3.637 |
| large-no-match | 3.499 | 3.636 | 3.760 |
| large-regex | 3.632 | 3.700 | 3.914 |
| common-count-lines | 4.170 | 4.143 | 7.981 |
| repo-fn-output | 3.829 | 4.045 | 4.161 |
| repo-fn-file-list | 2.652 | 2.688 | 2.926 |
| tree-compressed-zstd | 2.363 | 2.553 | 2.603 |
| tree-four-threads | 2.407 | 2.604 | 2.585 |

## Changes under test

The [previous run](zstd-frame-sizing.md) lost prefixed output and
repository filename search by 0.04% and 0.44%. The output writer now
groups repeated records up to the next decimal carry. Each record still
passes through the same join, flush and spill checks. Expanded tests
compare exact buffered and flushed bytes through five-digit rollovers.

During parallel ignore discovery, the walker uses its existing leaf-name
routine for enumerated children. When all rule filenames start with a dot,
ordinary children bypass rule filename comparisons. This does not skip
matching those children against ignore rules. A new test checks custom
non-dot ignore names. No new unsafe operations, platform APIs, queueing,
permissions or dependencies were introduced.

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-four-threads. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 59 / 5 | 59 / 5 | 4 / 70 |
| large-no-match | 59 / 5 | 59 / 5 | 4 / 70 |
| large-regex | 59 / 11 | 59 / 11 | 4 / 70 |
| repo-fn-output | 390 / 17 | 390 / 17 | 4 / 205 |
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

Rejected both production changes and kept the regression tests. This candidate won 23/26 against 25/26 for the prior executable. Prefixed output saved 0.30% versus prior Kujo, but repository listing took 1.38% longer. The two tree listing modes lost to Blood as did sparse serial search. Some intervals are very wide. No consistent gain was established.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.223 | 1.268 | 3.57% | 1.04× | -3.54% | 0.993–1.061 |
| large-literal | 3.397 | 3.637 | 6.62% | 1.07× | -2.78% | 0.955–1.374 |
| large-no-match | 3.636 | 3.760 | 3.29% | 1.03× | -3.94% | 1.001–1.099 |
| large-literals | 3.818 | 4.115 | 7.20% | 1.08× | 1.25% | 0.880–1.039 |
| large-regex | 3.700 | 3.914 | 5.46% | 1.06× | -1.87% | 0.990–1.080 |
| common-count-lines | 4.143 | 7.981 | 48.09% | 1.93× | 0.65% | 0.896–1.165 |
| common-output | 78.079 | 81.637 | 4.36% | 1.05× | -2.91% | 0.949–1.077 |
| common-prefixed-output | 152.763 | 160.472 | 4.80% | 1.05× | 0.30% | 0.587–1.021 |
| standard-input | 4.384 | 4.767 | 8.03% | 1.09× | -3.43% | 1.003–1.049 |
| tree-one-thread | 3.189 | 3.187 | -0.07% | 1.00× | -3.46% | 1.011–1.058 |
| tree-four-threads | 2.604 | 2.585 | -0.71% | 0.99× | -8.19% | 0.995–1.114 |
| tree-sparse-one-thread | 10.199 | 10.106 | -0.93% | 0.99× | -1.19% | 0.991–1.038 |
| tree-sparse-four-threads | 4.886 | 5.019 | 2.67% | 1.03× | -4.30% | 1.005–1.070 |
| tree-sparse-line-count | 4.957 | 4.968 | 0.22% | 1.00× | -6.03% | 1.003–3.672 |
| tree-sparse-file-list | 2.333 | 2.451 | 4.82% | 1.05× | -3.86% | 1.000–1.069 |
| tree-dense-one-thread | 60.287 | 75.161 | 19.79% | 1.25× | 9.06% | 0.741–1.090 |
| tree-dense-four-threads | 67.272 | 68.743 | 2.14% | 1.02× | 4.90% | 0.403–3.920 |
| repo-fn-output | 4.045 | 4.161 | 2.79% | 1.03× | -5.66% | 0.388–5.140 |
| repo-fn-file-list | 2.688 | 2.926 | 8.12% | 1.09× | -1.38% | 0.318–1.070 |
| repo-fn-line-count | 3.094 | 3.365 | 8.06% | 1.09× | -0.62% | 0.451–1.115 |
| kujo-source-tree | 3.851 | 3.897 | 1.16% | 1.01× | -2.61% | 0.987–1.053 |
| tree-compressed-gzip | 3.014 | 3.617 | 16.67% | 1.20× | -0.45% | 0.961–1.058 |
| tree-compressed-zstd | 2.553 | 2.603 | 1.93% | 1.02× | -8.06% | 0.953–1.107 |
| fixed-pattern-file-1000 | 1.748 | 5.179 | 66.26% | 2.96× | -2.46% | 0.789–1.615 |
| fixed-pattern-file-10000 | 3.138 | 13.273 | 76.36% | 4.23× | -5.02% | 0.981–1.103 |
| source-tree-file-list | 3.286 | 3.510 | 6.38% | 1.07× | -1.43% | 0.943–1.096 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 3.110 | 2.864 | 3.077 | 0.863–0.990 |
| tree-sparse-one-thread | 10.843 | 9.686 | 9.909 | 0.886–0.908 |
| tree-sparse-four-threads | 5.109 | 4.771 | 4.954 | 0.889–0.964 |
| tree-sparse-line-count | 4.901 | 4.653 | 4.799 | 0.924–0.978 |
| kujo-source-tree | 3.976 | 3.834 | 3.940 | 0.924–0.984 |
| source-tree-file-list | 3.567 | 3.346 | 3.563 | 0.870–0.946 |
| tree-dense-four-threads | 60.198 | 67.436 | 62.437 | 1.013–1.131 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 141.074 | 38.686 |
| regular | kujo-rg | 150.068 | 38.967 |
| regular | bgrep | 149.300 | 45.717 |
| tmpfs | prior-kujo-rg | 23.927 | 23.708 |
| tmpfs | kujo-rg | 24.099 | 23.847 |
| tmpfs | bgrep | 31.066 | 30.874 |
| discard | prior-kujo-rg | 7.720 | 7.620 |
| discard | kujo-rg | 7.835 | 7.702 |
| discard | bgrep | 15.216 | 15.056 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.806 | 3.841 | 3.818 |
| large-no-match | 3.557 | 3.698 | 3.878 |
| large-regex | 4.098 | 4.189 | 4.336 |
| common-prefixed-output | 38.010 | 38.295 | 45.758 |
| tree-one-thread | 2.440 | 2.482 | 2.506 |
| tree-four-threads | 3.862 | 3.967 | 3.832 |
| tree-sparse-one-thread | 9.367 | 9.381 | 9.432 |
| tree-sparse-four-threads | 12.681 | 12.807 | 12.823 |
| tree-sparse-line-count | 12.890 | 13.169 | 12.964 |
| tree-dense-one-thread | 17.659 | 17.673 | 20.709 |
| tree-dense-four-threads | 25.560 | 25.597 | 20.870 |
| repo-fn-output | 7.044 | 7.142 | 6.988 |
| repo-fn-file-list | 4.469 | 4.576 | 4.352 |
| kujo-source-tree | 3.545 | 3.650 | 3.754 |
| tree-compressed-zstd | 3.497 | 3.606 | 2.152 |
| source-tree-file-list | 3.091 | 3.217 | 3.409 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.181 | 1.223 | 2.483 | 2.463 | 1.268 | 2.241 | 0.822 |
| large-literal | 3.305 | 3.397 | 4.886 | 4.782 | 3.637 | 4.871 | 5.263 |
| large-no-match | 3.499 | 3.636 | 5.021 | 5.038 | 3.760 | 4.789 | 7.343 |
| large-literals | 3.867 | 3.818 | 5.392 | 5.447 | 4.115 | 5.621 | 8.634 |
| large-regex | 3.632 | 3.700 | 5.174 | 5.241 | 3.914 | 4.741 | 3.113 |
| common-count-lines | 4.170 | 4.143 | 5.293 | 5.378 | 7.981 | 16.486 | 9.515 |
| common-output | 75.869 | 78.079 | 77.624 | 75.038 | 81.637 | 94.642 | 91.349 |
| common-prefixed-output | 153.217 | 152.763 | 154.370 | 154.386 | 160.472 | 194.938 | 186.519 |
| standard-input | 4.239 | 4.384 | 5.777 | 5.837 | 4.767 | 5.957 | 6.274 |
| tree-one-thread | 3.082 | 3.189 | 4.630 | 4.691 | 3.187 | 6.331 | 2.754 |
| tree-four-threads | 2.407 | 2.604 | 3.910 | 3.975 | 2.585 | 6.220 | — |
| tree-sparse-one-thread | 10.079 | 10.199 | 11.423 | 11.396 | 10.106 | 13.196 | 10.291 |
| tree-sparse-four-threads | 4.684 | 4.886 | 6.372 | 6.594 | 5.019 | 8.609 | — |
| tree-sparse-line-count | 4.675 | 4.957 | 6.380 | 6.359 | 4.968 | 8.630 | — |
| tree-sparse-file-list | 2.246 | 2.333 | 3.619 | 3.665 | 2.451 | 4.232 | — |
| tree-dense-one-thread | 66.294 | 60.287 | 67.369 | 63.020 | 75.161 | 82.181 | 76.319 |
| tree-dense-four-threads | 70.741 | 67.272 | 68.025 | 69.046 | 68.743 | 72.104 | — |
| repo-fn-output | 3.829 | 4.045 | 5.490 | 5.432 | 4.161 | 11.212 | 12.526 |
| repo-fn-file-list | 2.652 | 2.688 | 4.078 | 4.072 | 2.926 | 9.785 | 2.819 |
| repo-fn-line-count | 3.075 | 3.094 | 4.728 | 4.532 | 3.365 | 10.411 | — |
| kujo-source-tree | 3.753 | 3.851 | 5.352 | 5.278 | 3.897 | 9.137 | — |
| tree-compressed-gzip | 3.000 | 3.014 | 4.559 | 4.484 | 3.617 | 17.363 | — |
| tree-compressed-zstd | 2.363 | 2.553 | 4.022 | 3.803 | 2.603 | 24.839 | — |
| fixed-pattern-file-1000 | 1.706 | 1.748 | 3.077 | 3.073 | 5.179 | 8.055 | 1.787 |
| fixed-pattern-file-10000 | 2.988 | 3.138 | 4.494 | 4.505 | 13.273 | 20.247 | 9.721 |
| source-tree-file-list | 3.240 | 3.286 | 4.668 | 4.711 | 3.510 | 4.456 | 3.376 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 85 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-qualify-parallel-ignore-name-filtering-and-numbered-output-001`.

- [Raw standard CI benchmark](evidence/numbered-groups-linux.json)
- [Raw controls and traces](evidence/numbered-groups-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
