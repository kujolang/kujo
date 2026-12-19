# Wildcard filtering and repository listing

[CI run 50001476502](https://github.com/kujolang/kujo/actions/runs/50001476502) compared
optimized `7ece6924a7226c63e3c098f9a51644a99a9c1e77` with `f01504a5dd9cd510b29c0f885bc588c0f4fc8a7c` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 14/17 |
| New Kujo rg | 21/26 | 26/26 | 13/17 |
| Prior kujo grep | 3/26 | 24/26 | 9/17 |
| New kujo grep | 5/26 | 24/26 | 10/17 |

Kujo rg gained `tree-dense-four-threads` and lost `large-literal`, `common-output`, `common-prefixed-output`, `tree-dense-one-thread`, `repo-fn-file-list` against Blood
on this runner. Blood led or tied on `large-literal`, `common-output`, `common-prefixed-output`, `tree-dense-one-thread`, `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.410 | 3.459 | 3.447 |
| large-no-match | 3.344 | 3.365 | 3.631 |
| large-regex | 3.850 | 3.789 | 4.019 |
| common-count-lines | 3.724 | 3.856 | 8.257 |
| repo-fn-output | 4.208 | 4.219 | 4.502 |
| repo-fn-file-list | 2.966 | 3.026 | 3.018 |
| tree-compressed-zstd | 2.526 | 2.560 | 2.612 |
| tree-four-threads | 2.605 | 2.616 | 2.672 |

## Changes under test

The [buffered loader](buffered-ignore-rules.md) was reverted after two
listing losses. Its boundary tests remain. In the [unchanged engine
control](https://github.com/kujolang/kujo/actions/runs/49996554725),
Kujo won 24 of 26 in each of three suites, including repository listing
all three times. The losses were prefixed output and single-worker dense
output. Isolated repository listing took 2.926 ms on automatic scheduling,
3.276 ms with one worker, 2.887 with two, 2.855 with three and 2.836 with
four. Limiting workers would sacrifice throughput on larger trees.
Scheduling and explicit thread choices remain unchanged.

For groups of 5–64 direct wildcard patterns with at least one mandatory
initial byte, two tables map low byte bits to candidate patterns. One
indexes the normalized path and one the basename. Unconstrained patterns
always run. Each set bit invokes the original matcher in its original
order, so collisions cost extra work without affecting results. This adds
520 bytes per indexed group. No new dependencies or unsafe operations.
Regression tests compare grouped rules against individual matchers for
collisions, nested paths, Unicode, negations and directory-only rules.

On Intel macOS the release harness took 248,110 ns before and 220,086 ns
after per pass over source paths (11.29% less time). The harness checks
each path as a file against prepared root rules, without opening files.
Each sample averages 3,000 passes. Two warmups precede 11 alternating pairs.
See the controls for code and raw samples (0 prior, 1 candidate).

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Rejected for production. The primary and repeat suites scored 21, 24
and 25 wins against Blood versus 25, 24 and 25 for the baseline.
Listing was slower than the prior Kujo median in all three suites.
Only three cases saved at least half the time. The prefixed-output loss
reversed on replay, where regular-file output took 71.38 ms against
94.36 ms for Blood. The main scores retain the original timing.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.364 | 1.453 | 6.07% | 4.14% | 2.76% | 4.14% |
| large-literal | 3.459 | 3.447 | -0.35% | 0.14% | 1.41% | 0.14% |
| large-no-match | 3.365 | 3.631 | 7.34% | 8.28% | 6.83% | 7.34% |
| large-literals | 3.775 | 3.910 | 3.46% | 5.05% | 3.01% | 3.46% |
| large-regex | 3.789 | 4.019 | 5.72% | 5.91% | 3.23% | 5.72% |
| common-count-lines | 3.856 | 8.257 | 53.30% | 54.41% | 54.82% | 54.41% |
| common-output | 38.330 | 31.199 | -22.86% | 13.01% | 19.09% | 13.01% |
| common-prefixed-output | 91.938 | 70.205 | -30.96% | -23.39% | -26.09% | -26.09% |
| standard-input | 3.302 | 3.834 | 13.87% | 12.79% | 12.82% | 12.82% |
| tree-one-thread | 2.944 | 3.021 | 2.54% | 2.04% | 3.04% | 2.54% |
| tree-four-threads | 2.616 | 2.672 | 2.10% | 2.79% | 3.50% | 2.79% |
| tree-sparse-one-thread | 10.046 | 10.156 | 1.08% | 1.57% | 1.91% | 1.57% |
| tree-sparse-four-threads | 4.986 | 5.158 | 3.32% | 4.30% | 3.60% | 3.60% |
| tree-sparse-line-count | 5.049 | 5.252 | 3.85% | 3.41% | 4.26% | 3.85% |
| tree-sparse-file-list | 2.648 | 2.653 | 0.15% | 6.18% | 4.58% | 4.58% |
| tree-dense-one-thread | 29.792 | 26.734 | -11.44% | -50.66% | 13.83% | -11.44% |
| tree-dense-four-threads | 23.367 | 28.679 | 18.52% | 17.51% | 4.84% | 17.51% |
| repo-fn-output | 4.219 | 4.502 | 6.30% | 7.78% | 7.25% | 7.25% |
| repo-fn-file-list | 3.026 | 3.018 | -0.27% | 2.00% | 0.02% | 0.02% |
| repo-fn-line-count | 3.336 | 3.789 | 11.96% | 10.94% | 11.03% | 11.03% |
| kujo-source-tree | 3.793 | 3.975 | 4.58% | 4.87% | 3.08% | 4.58% |
| tree-compressed-gzip | 3.245 | 3.875 | 16.26% | 16.28% | 17.54% | 16.28% |
| tree-compressed-zstd | 2.560 | 2.612 | 1.96% | 2.33% | 1.39% | 1.96% |
| fixed-pattern-file-1000 | 1.698 | 5.641 | 69.90% | 70.06% | 69.83% | 69.90% |
| fixed-pattern-file-10000 | 3.342 | 16.070 | 79.21% | 79.59% | 79.55% | 79.55% |
| source-tree-file-list | 3.349 | 3.554 | 5.77% | 3.96% | 6.34% | 5.77% |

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
| repo-fn-output | 390 / 18 | 390 / 17 | 4 / 205 |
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
| startup | 1.364 | 1.453 | 6.07% | 1.06× | 0.10% | 0.966–1.030 |
| large-literal | 3.459 | 3.447 | -0.35% | 1.00× | -1.42% | 0.964–1.094 |
| large-no-match | 3.365 | 3.631 | 7.34% | 1.08× | -0.62% | 0.956–1.031 |
| large-literals | 3.775 | 3.910 | 3.46% | 1.04× | 1.83% | 0.950–1.028 |
| large-regex | 3.789 | 4.019 | 5.72% | 1.06× | 1.58% | 0.965–1.020 |
| common-count-lines | 3.856 | 8.257 | 53.30% | 2.14× | -3.54% | 0.984–1.086 |
| common-output | 38.330 | 31.199 | -22.86% | 0.81× | -51.56% | 0.910–1.574 |
| common-prefixed-output | 91.938 | 70.205 | -30.96% | 0.76× | -45.20% | 0.757–2.118 |
| standard-input | 3.302 | 3.834 | 13.87% | 1.16× | 0.32% | 0.960–1.025 |
| tree-one-thread | 2.944 | 3.021 | 2.54% | 1.03× | -0.11% | 0.980–1.028 |
| tree-four-threads | 2.616 | 2.672 | 2.10% | 1.02× | -0.44% | 0.976–1.017 |
| tree-sparse-one-thread | 10.046 | 10.156 | 1.08% | 1.01× | -1.30% | 0.991–1.042 |
| tree-sparse-four-threads | 4.986 | 5.158 | 3.32% | 1.03× | -0.52% | 1.000–1.015 |
| tree-sparse-line-count | 5.049 | 5.252 | 3.85% | 1.04× | -0.87% | 0.984–1.018 |
| tree-sparse-file-list | 2.648 | 2.653 | 0.15% | 1.00× | -4.76% | 1.020–1.083 |
| tree-dense-one-thread | 29.792 | 26.734 | -11.44% | 0.90× | -34.27% | 0.912–1.990 |
| tree-dense-four-threads | 23.367 | 28.679 | 18.52% | 1.23× | 45.93% | 0.505–1.995 |
| repo-fn-output | 4.219 | 4.502 | 6.30% | 1.07× | -0.27% | 0.979–1.025 |
| repo-fn-file-list | 3.026 | 3.018 | -0.27% | 1.00× | -2.03% | 0.996–1.108 |
| repo-fn-line-count | 3.336 | 3.789 | 11.96% | 1.14× | -1.25% | 0.971–1.040 |
| kujo-source-tree | 3.793 | 3.975 | 4.58% | 1.05× | -1.72% | 1.002–1.040 |
| tree-compressed-gzip | 3.245 | 3.875 | 16.26% | 1.19× | 2.56% | 0.954–1.019 |
| tree-compressed-zstd | 2.560 | 2.612 | 1.96% | 1.02× | -1.34% | 0.986–1.059 |
| fixed-pattern-file-1000 | 1.698 | 5.641 | 69.90% | 3.32× | -1.21% | 0.996–1.041 |
| fixed-pattern-file-10000 | 3.342 | 16.070 | 79.21% | 4.81× | -0.36% | 0.985–1.044 |
| source-tree-file-list | 3.349 | 3.554 | 5.77% | 1.06× | -1.38% | 0.998–1.030 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 3.108 | 2.932 | 3.036 | 0.913–0.949 |
| tree-sparse-one-thread | 11.294 | 10.029 | 10.074 | 0.873–0.903 |
| tree-sparse-four-threads | 5.377 | 4.949 | 5.152 | 0.911–0.932 |
| tree-sparse-line-count | 5.437 | 5.014 | 5.215 | 0.915–0.931 |
| kujo-source-tree | 4.028 | 3.859 | 4.010 | 0.938–0.977 |
| source-tree-file-list | 3.573 | 3.334 | 3.556 | 0.908–0.960 |
| tree-dense-four-threads | 23.432 | 35.148 | 29.412 | 0.512–1.924 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 66.812 | 45.148 |
| regular | kujo-rg | 71.376 | 44.769 |
| regular | bgrep | 94.360 | 54.036 |
| tmpfs | prior-kujo-rg | 27.652 | 27.403 |
| tmpfs | kujo-rg | 27.348 | 27.168 |
| tmpfs | bgrep | 36.273 | 36.079 |
| discard | prior-kujo-rg | 8.760 | 8.628 |
| discard | kujo-rg | 8.774 | 8.659 |
| discard | bgrep | 17.609 | 17.456 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.163 | 3.335 | 3.288 |
| large-no-match | 3.217 | 3.236 | 3.532 |
| large-regex | 3.760 | 3.824 | 3.922 |
| common-prefixed-output | 44.952 | 45.503 | 55.109 |
| tree-one-thread | 2.704 | 2.691 | 2.776 |
| tree-four-threads | 4.480 | 4.518 | 4.324 |
| tree-sparse-one-thread | 9.660 | 9.777 | 9.855 |
| tree-sparse-four-threads | 14.287 | 14.231 | 14.469 |
| tree-sparse-line-count | 14.562 | 14.534 | 14.809 |
| tree-dense-one-thread | 20.561 | 20.341 | 24.007 |
| tree-dense-four-threads | 28.719 | 28.505 | 24.510 |
| repo-fn-output | 8.028 | 7.941 | 7.866 |
| repo-fn-file-list | 5.073 | 5.003 | 4.730 |
| kujo-source-tree | 3.529 | 3.562 | 3.730 |
| tree-compressed-zstd | 4.018 | 4.057 | 2.374 |
| source-tree-file-list | 3.068 | 3.116 | 3.324 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.366 | 1.364 | 2.655 | 2.625 | 1.453 | 2.483 | 0.966 |
| large-literal | 3.410 | 3.459 | 4.908 | 4.929 | 3.447 | 5.347 | 5.557 |
| large-no-match | 3.344 | 3.365 | 4.736 | 4.840 | 3.631 | 5.134 | 7.639 |
| large-literals | 3.845 | 3.775 | 5.266 | 5.249 | 3.910 | 6.012 | 9.260 |
| large-regex | 3.850 | 3.789 | 5.338 | 5.346 | 4.019 | 5.376 | 3.020 |
| common-count-lines | 3.724 | 3.856 | 5.236 | 5.314 | 8.257 | 22.741 | 11.349 |
| common-output | 25.290 | 38.330 | 31.982 | 26.569 | 31.199 | 52.962 | 60.984 |
| common-prefixed-output | 63.318 | 91.938 | 93.527 | 56.032 | 70.205 | 131.832 | 92.802 |
| standard-input | 3.313 | 3.302 | 4.856 | 4.928 | 3.834 | 5.145 | 5.473 |
| tree-one-thread | 2.941 | 2.944 | 4.297 | 4.334 | 3.021 | 6.326 | 2.644 |
| tree-four-threads | 2.605 | 2.616 | 3.968 | 3.986 | 2.672 | 6.426 | — |
| tree-sparse-one-thread | 9.917 | 10.046 | 11.183 | 11.238 | 10.156 | 13.388 | 10.332 |
| tree-sparse-four-threads | 4.961 | 4.986 | 6.338 | 6.253 | 5.158 | 8.866 | — |
| tree-sparse-line-count | 5.006 | 5.049 | 6.462 | 6.417 | 5.252 | 9.085 | — |
| tree-sparse-file-list | 2.528 | 2.648 | 3.845 | 3.807 | 2.653 | 4.543 | — |
| tree-dense-one-thread | 22.187 | 29.792 | 29.753 | 30.673 | 26.734 | 40.864 | 42.573 |
| tree-dense-four-threads | 43.214 | 23.367 | 39.738 | 43.303 | 28.679 | 43.762 | — |
| repo-fn-output | 4.208 | 4.219 | 5.738 | 5.689 | 4.502 | 11.993 | 13.558 |
| repo-fn-file-list | 2.966 | 3.026 | 4.363 | 4.411 | 3.018 | 11.237 | 2.975 |
| repo-fn-line-count | 3.295 | 3.336 | 4.866 | 4.785 | 3.789 | 11.850 | — |
| kujo-source-tree | 3.729 | 3.793 | 5.187 | 5.182 | 3.975 | 9.663 | — |
| tree-compressed-gzip | 3.331 | 3.245 | 4.677 | 4.586 | 3.875 | 19.965 | — |
| tree-compressed-zstd | 2.526 | 2.560 | 3.970 | 3.931 | 2.612 | 28.172 | — |
| fixed-pattern-file-1000 | 1.677 | 1.698 | 2.974 | 2.996 | 5.641 | 8.805 | 1.864 |
| fixed-pattern-file-10000 | 3.330 | 3.342 | 4.685 | 4.696 | 16.070 | 24.798 | 9.497 |
| source-tree-file-list | 3.303 | 3.349 | 4.626 | 4.693 | 3.554 | 4.532 | 3.437 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 87 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-qualify-wildcard-candidate-filtering-001`.

- [Raw standard CI benchmark](evidence/wildcard-starts-linux.json)
- [Raw controls and traces](evidence/wildcard-starts-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
