# Compact numbered output buffer

[CI run 50054770088](https://github.com/kujolang/kujo/actions/runs/50054770088) compared
optimized `d768215aed6e787461e32318fb3d8f75b5127f77` with `f01504a5dd9cd510b29c0f885bc588c0f4fc8a7c` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 14/17 |
| New Kujo rg | 25/26 | 26/26 | 14/17 |
| Prior kujo grep | 7/26 | 21/26 | 10/17 |
| New kujo grep | 7/26 | 20/26 | 10/17 |

Kujo rg gained none and lost none against Blood
on this runner. Blood led or tied on `repo-fn-output`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.704 | 3.731 | 3.764 |
| large-no-match | 3.685 | 3.529 | 3.768 |
| large-regex | 4.004 | 3.936 | 4.275 |
| common-count-lines | 4.053 | 3.960 | 7.741 |
| repo-fn-output | 4.984 | 5.355 | 4.632 |
| repo-fn-file-list | 2.610 | 2.688 | 2.699 |
| tree-compressed-zstd | 2.249 | 2.330 | 2.385 |
| tree-four-threads | 2.366 | 2.417 | 2.522 |

## Changes under test

The [larger output buffer](larger-numbered-buffer.md) was rejected.
A 128 KiB prefixed file buffer saves 384 KiB of reserved capacity against
the original 512 KiB. This is per CLI process, not per worker. The pipe,
terminal, spool and plain-output capacities are unchanged. There are no
changes to the matcher, reader or worker count. A reduction in reserved
capacity does not imply the same reduction in resident memory.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Scores were 25, 24 and 25 against Blood. Both previous output losses
won all three times. Prefixed output saved 4.08%, 3.65% and 3.01%,
and dense single-worker output saved 4.69%, 4.46% and 4.12%. The
same-runner prior build also won both workloads. The smaller buffer
showed mixed timing versus that build. The first loss was repository
match output, and large literal lost two repeats by 1.34% and 0.55%.
Two workloads reached 50% savings in each run.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.199 | 1.267 | 5.36% | 3.93% | 2.70% | 3.93% |
| large-literal | 3.731 | 3.764 | 0.88% | -1.34% | -0.55% | -0.55% |
| large-no-match | 3.529 | 3.768 | 6.34% | 6.85% | 7.42% | 6.85% |
| large-literals | 3.899 | 4.123 | 5.44% | 3.87% | 2.91% | 3.87% |
| large-regex | 3.936 | 4.275 | 7.93% | 4.43% | 1.14% | 4.43% |
| common-count-lines | 3.960 | 7.741 | 48.85% | 46.41% | 46.92% | 46.92% |
| common-output | 78.180 | 83.477 | 6.35% | 5.40% | 6.10% | 6.10% |
| common-prefixed-output | 157.922 | 164.631 | 4.08% | 3.65% | 3.01% | 3.65% |
| standard-input | 3.617 | 4.047 | 10.63% | 8.79% | 10.47% | 10.47% |
| tree-one-thread | 2.658 | 2.783 | 4.49% | 1.12% | 3.70% | 3.70% |
| tree-four-threads | 2.417 | 2.522 | 4.18% | 3.95% | 1.68% | 3.95% |
| tree-sparse-one-thread | 9.204 | 9.583 | 3.96% | 2.87% | 3.16% | 3.16% |
| tree-sparse-four-threads | 4.397 | 4.504 | 2.36% | 4.50% | 3.71% | 3.71% |
| tree-sparse-line-count | 4.577 | 4.778 | 4.22% | 2.37% | 3.78% | 3.78% |
| tree-sparse-file-list | 2.219 | 2.268 | 2.16% | 5.76% | 2.54% | 2.54% |
| tree-dense-one-thread | 71.148 | 74.651 | 4.69% | 4.46% | 4.12% | 4.46% |
| tree-dense-four-threads | 72.757 | 74.765 | 2.69% | 2.94% | 2.91% | 2.91% |
| repo-fn-output | 5.355 | 4.632 | -15.61% | 0.83% | 1.39% | 0.83% |
| repo-fn-file-list | 2.688 | 2.699 | 0.42% | -0.85% | 1.43% | 0.42% |
| repo-fn-line-count | 2.882 | 3.098 | 6.95% | 6.58% | 4.50% | 6.58% |
| kujo-source-tree | 3.468 | 3.624 | 4.31% | 3.68% | 3.34% | 3.68% |
| tree-compressed-gzip | 2.924 | 3.552 | 17.68% | 15.41% | 17.48% | 17.48% |
| tree-compressed-zstd | 2.330 | 2.385 | 2.31% | 2.71% | 4.32% | 2.71% |
| fixed-pattern-file-1000 | 1.619 | 5.091 | 68.21% | 68.63% | 67.57% | 68.21% |
| fixed-pattern-file-10000 | 2.862 | 13.020 | 78.02% | 76.87% | 77.31% | 77.31% |
| source-tree-file-list | 3.082 | 3.265 | 5.63% | 7.43% | 4.53% | 5.63% |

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
| startup | 1.199 | 1.267 | 5.36% | 1.06× | -0.83% | 0.959–1.035 |
| large-literal | 3.731 | 3.764 | 0.88% | 1.01× | -0.74% | 0.988–1.044 |
| large-no-match | 3.529 | 3.768 | 6.34% | 1.07× | 4.25% | 0.932–1.017 |
| large-literals | 3.899 | 4.123 | 5.44% | 1.06× | -0.46% | 0.965–1.019 |
| large-regex | 3.936 | 4.275 | 7.93% | 1.09× | 1.70% | 0.968–1.021 |
| common-count-lines | 3.960 | 7.741 | 48.85% | 1.95× | 2.29% | 0.964–1.015 |
| common-output | 78.180 | 83.477 | 6.35% | 1.07× | -0.26% | 0.993–1.013 |
| common-prefixed-output | 157.922 | 164.631 | 4.08% | 1.04× | 0.65% | 0.973–1.035 |
| standard-input | 3.617 | 4.047 | 10.63% | 1.12× | 0.38% | 0.981–1.021 |
| tree-one-thread | 2.658 | 2.783 | 4.49% | 1.05× | 2.30% | 0.962–1.016 |
| tree-four-threads | 2.417 | 2.522 | 4.18% | 1.04× | -2.14% | 0.960–1.049 |
| tree-sparse-one-thread | 9.204 | 9.583 | 3.96% | 1.04× | -0.41% | 0.969–1.020 |
| tree-sparse-four-threads | 4.397 | 4.504 | 2.36% | 1.02× | 0.90% | 0.971–1.025 |
| tree-sparse-line-count | 4.577 | 4.778 | 4.22% | 1.04× | 0.15% | 0.983–1.019 |
| tree-sparse-file-list | 2.219 | 2.268 | 2.16% | 1.02× | -0.71% | 0.982–1.023 |
| tree-dense-one-thread | 71.148 | 74.651 | 4.69% | 1.05× | 0.43% | 0.985–1.005 |
| tree-dense-four-threads | 72.757 | 74.765 | 2.69% | 1.03× | -0.05% | 0.992–1.008 |
| repo-fn-output | 5.355 | 4.632 | -15.61% | 0.86× | -7.45% | 0.972–1.190 |
| repo-fn-file-list | 2.688 | 2.699 | 0.42% | 1.00× | -2.99% | 1.003–1.094 |
| repo-fn-line-count | 2.882 | 3.098 | 6.95% | 1.07× | 0.59% | 0.974–1.025 |
| kujo-source-tree | 3.468 | 3.624 | 4.31% | 1.05× | 1.79% | 0.956–1.014 |
| tree-compressed-gzip | 2.924 | 3.552 | 17.68% | 1.21× | 1.28% | 0.960–1.023 |
| tree-compressed-zstd | 2.330 | 2.385 | 2.31% | 1.02× | -3.62% | 0.985–1.070 |
| fixed-pattern-file-1000 | 1.619 | 5.091 | 68.21% | 3.15× | -0.60% | 0.969–1.059 |
| fixed-pattern-file-10000 | 2.862 | 13.020 | 78.02% | 4.55× | 2.61% | 0.958–1.046 |
| source-tree-file-list | 3.082 | 3.265 | 5.63% | 1.06× | -0.75% | 0.970–1.036 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.925 | 2.742 | 2.815 | 0.902–0.967 |
| tree-sparse-one-thread | 10.840 | 9.695 | 9.557 | 0.874–0.916 |
| tree-sparse-four-threads | 4.845 | 4.511 | 4.732 | 0.912–0.948 |
| tree-sparse-line-count | 4.831 | 4.484 | 4.718 | 0.918–0.967 |
| kujo-source-tree | 3.761 | 3.533 | 3.661 | 0.913–0.971 |
| source-tree-file-list | 3.267 | 3.094 | 3.296 | 0.920–0.971 |
| tree-dense-four-threads | 72.778 | 72.475 | 74.914 | 0.992–1.000 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 148.923 | 38.716 |
| regular | kujo-rg | 148.949 | 38.313 |
| regular | bgrep | 155.902 | 45.643 |
| tmpfs | prior-kujo-rg | 23.904 | 23.642 |
| tmpfs | kujo-rg | 23.588 | 23.361 |
| tmpfs | bgrep | 31.088 | 30.851 |
| discard | prior-kujo-rg | 7.696 | 7.558 |
| discard | kujo-rg | 7.790 | 7.649 |
| discard | bgrep | 15.093 | 14.967 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.846 | 3.897 | 3.921 |
| large-no-match | 3.737 | 3.762 | 4.005 |
| large-regex | 4.050 | 4.030 | 4.181 |
| common-prefixed-output | 38.075 | 38.245 | 45.374 |
| tree-one-thread | 2.463 | 2.424 | 2.492 |
| tree-four-threads | 3.865 | 3.850 | 3.713 |
| tree-sparse-one-thread | 9.668 | 9.702 | 9.840 |
| tree-sparse-four-threads | 12.695 | 12.720 | 12.748 |
| tree-sparse-line-count | 12.690 | 12.681 | 12.679 |
| tree-dense-one-thread | 17.829 | 17.623 | 20.884 |
| tree-dense-four-threads | 25.414 | 25.578 | 21.265 |
| repo-fn-output | 6.884 | 6.922 | 6.655 |
| repo-fn-file-list | 4.425 | 4.353 | 4.179 |
| kujo-source-tree | 3.509 | 3.534 | 3.646 |
| tree-compressed-zstd | 3.496 | 3.532 | 2.144 |
| source-tree-file-list | 3.041 | 3.067 | 3.260 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.189 | 1.199 | 2.517 | 2.464 | 1.267 | 2.268 | 0.816 |
| large-literal | 3.704 | 3.731 | 5.223 | 5.265 | 3.764 | 5.023 | 5.630 |
| large-no-match | 3.685 | 3.529 | 4.977 | 4.985 | 3.768 | 4.807 | 7.359 |
| large-literals | 3.881 | 3.899 | 5.400 | 5.426 | 4.123 | 5.809 | 8.512 |
| large-regex | 4.004 | 3.936 | 5.515 | 5.547 | 4.275 | 5.057 | 3.492 |
| common-count-lines | 4.053 | 3.960 | 5.409 | 5.499 | 7.741 | 16.240 | 9.486 |
| common-output | 77.974 | 78.180 | 80.081 | 79.766 | 83.477 | 99.148 | 91.211 |
| common-prefixed-output | 158.953 | 157.922 | 158.896 | 159.290 | 164.631 | 198.315 | 193.026 |
| standard-input | 3.631 | 3.617 | 5.117 | 5.221 | 4.047 | 5.131 | 5.640 |
| tree-one-thread | 2.721 | 2.658 | 4.079 | 4.073 | 2.783 | 5.732 | 2.390 |
| tree-four-threads | 2.366 | 2.417 | 3.836 | 3.770 | 2.522 | 6.188 | — |
| tree-sparse-one-thread | 9.166 | 9.204 | 10.632 | 10.561 | 9.583 | 12.144 | 9.507 |
| tree-sparse-four-threads | 4.437 | 4.397 | 5.782 | 5.797 | 4.504 | 8.376 | — |
| tree-sparse-line-count | 4.584 | 4.577 | 6.119 | 6.071 | 4.778 | 8.397 | — |
| tree-sparse-file-list | 2.204 | 2.219 | 3.461 | 3.461 | 2.268 | 4.111 | — |
| tree-dense-one-thread | 71.452 | 71.148 | 72.622 | 72.952 | 74.651 | 87.106 | 85.082 |
| tree-dense-four-threads | 72.722 | 72.757 | 74.293 | 74.487 | 74.765 | 77.576 | — |
| repo-fn-output | 4.984 | 5.355 | 6.497 | 6.396 | 4.632 | 11.674 | 13.468 |
| repo-fn-file-list | 2.610 | 2.688 | 4.063 | 4.106 | 2.699 | 9.768 | 2.764 |
| repo-fn-line-count | 2.900 | 2.882 | 4.420 | 4.241 | 3.098 | 10.010 | — |
| kujo-source-tree | 3.531 | 3.468 | 4.896 | 4.906 | 3.624 | 8.659 | — |
| tree-compressed-gzip | 2.962 | 2.924 | 4.396 | 4.449 | 3.552 | 17.485 | — |
| tree-compressed-zstd | 2.249 | 2.330 | 3.819 | 3.599 | 2.385 | 23.424 | — |
| fixed-pattern-file-1000 | 1.609 | 1.619 | 2.987 | 2.973 | 5.091 | 7.796 | 1.724 |
| fixed-pattern-file-10000 | 2.938 | 2.862 | 4.211 | 4.322 | 13.020 | 20.388 | 8.675 |
| source-tree-file-list | 3.059 | 3.082 | 4.392 | 4.452 | 3.265 | 4.171 | 3.167 |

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
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-qualify-smaller-prefixed-output-working-set-001`.

- [Raw standard CI benchmark](evidence/compact-numbered-buffer-linux.json)
- [Raw controls and traces](evidence/compact-numbered-buffer-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
