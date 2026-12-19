# Root scheduling and repository listing

[CI run 50006509633](https://github.com/kujolang/kujo/actions/runs/50006509633) compared
optimized `53f64217d83f1b92158624b421df7db5c7ba0685` with `f01504a5dd9cd510b29c0f885bc588c0f4fc8a7c` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 13/17 |
| New Kujo rg | 26/26 | 26/26 | 12/17 |
| Prior kujo grep | 7/26 | 24/26 | 10/17 |
| New kujo grep | 6/26 | 24/26 | 10/17 |

Kujo rg gained none and lost none against Blood
on this runner. Blood led or tied on none.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.006 | 2.076 | 2.166 |
| large-no-match | 1.892 | 1.917 | 2.288 |
| large-regex | 2.371 | 2.355 | 2.645 |
| common-count-lines | 2.346 | 2.451 | 5.991 |
| repo-fn-output | 2.220 | 2.182 | 2.342 |
| repo-fn-file-list | 1.480 | 1.633 | 1.650 |
| tree-compressed-zstd | 1.260 | 1.307 | 1.383 |
| tree-four-threads | 1.165 | 1.159 | 1.296 |

## Changes under test

The [wildcard filter](wildcard-starts.md) was removed after its local
matching improvement failed to carry over to repository searches.
The parallel walker now places up to one directory per peer at the
stealable end of its initial queue. It examines at most 128 already
buffered entries after rule discovery, with no extra filesystem probes.
The caller still processes local work in depth-first order. Each eligible
entry goes through normal ignore and file checks. Streaming directories,
single-worker traversal and sorted searches keep their previous order.

Independent review identified two limits. A directory may later be
ignored, and a thief can take several jobs in one batch. The regression
test mixes 137 root files with nested directories and checks the exact
file multiset and early cancellation with two, four and eight workers.
Physical directory order varies, so the test cannot guarantee which
entries are inside the preview on every filesystem.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Rejected. Both builds won all 26 comparisons against Blood in each
of the three runs on this runner. Repository listing regressed from
1.480 to 1.633 ms, 1.459 to 1.559 ms and 1.429 to 1.535 ms. The first
paired interval excludes parity. The primary line-count time also rose
8.55%. The prior build won listing by more on all three passes. Only
three workloads reached 50% savings versus Blood in each candidate run.
The earlier EPYC 7763 runs cannot be directly compared with this host.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.512 | 0.538 | 4.82% | 4.55% | 8.70% | 4.82% |
| large-literal | 2.076 | 2.166 | 4.14% | 5.79% | 7.29% | 5.79% |
| large-no-match | 1.917 | 2.288 | 16.20% | 14.41% | 14.17% | 14.41% |
| large-literals | 2.432 | 2.567 | 5.26% | 8.04% | 7.51% | 7.51% |
| large-regex | 2.355 | 2.645 | 10.96% | 9.02% | 11.30% | 10.96% |
| common-count-lines | 2.451 | 5.991 | 59.09% | 58.95% | 55.06% | 58.95% |
| common-output | 65.755 | 65.851 | 0.15% | 9.34% | 6.41% | 6.41% |
| common-prefixed-output | 130.501 | 137.198 | 4.88% | 7.15% | 7.03% | 7.03% |
| standard-input | 2.132 | 2.495 | 14.54% | 14.79% | 12.67% | 14.54% |
| tree-one-thread | 1.115 | 1.206 | 7.53% | 11.56% | 8.27% | 8.27% |
| tree-four-threads | 1.159 | 1.296 | 10.55% | 7.36% | 7.09% | 7.36% |
| tree-sparse-one-thread | 2.699 | 3.080 | 12.37% | 11.55% | 10.38% | 11.55% |
| tree-sparse-four-threads | 1.689 | 1.944 | 13.14% | 8.03% | 11.86% | 11.86% |
| tree-sparse-line-count | 1.721 | 1.934 | 11.03% | 9.17% | 13.15% | 11.03% |
| tree-sparse-file-list | 1.204 | 1.317 | 8.58% | 5.13% | 5.38% | 5.38% |
| tree-dense-one-thread | 56.665 | 61.033 | 7.16% | 6.43% | 11.73% | 7.16% |
| tree-dense-four-threads | 58.163 | 60.095 | 3.21% | 4.84% | 6.56% | 4.84% |
| repo-fn-output | 2.182 | 2.342 | 6.82% | 8.81% | 6.07% | 6.82% |
| repo-fn-file-list | 1.633 | 1.650 | 1.04% | 2.97% | 2.84% | 2.84% |
| repo-fn-line-count | 1.888 | 2.006 | 5.92% | 5.03% | 6.55% | 5.92% |
| kujo-source-tree | 2.066 | 2.096 | 1.43% | 3.48% | 4.82% | 3.48% |
| tree-compressed-gzip | 1.648 | 2.289 | 28.01% | 28.46% | 26.85% | 28.01% |
| tree-compressed-zstd | 1.307 | 1.383 | 5.45% | 9.26% | 9.69% | 9.26% |
| fixed-pattern-file-1000 | 0.848 | 2.532 | 66.52% | 67.17% | 66.23% | 66.52% |
| fixed-pattern-file-10000 | 1.718 | 7.009 | 75.49% | 76.32% | 75.39% | 75.49% |
| source-tree-file-list | 1.329 | 1.535 | 13.43% | 17.31% | 12.35% | 13.43% |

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
| startup | 0.512 | 0.538 | 4.82% | 1.05× | -0.15% | 0.888–1.075 |
| large-literal | 2.076 | 2.166 | 4.14% | 1.04× | -3.50% | 0.974–1.075 |
| large-no-match | 1.917 | 2.288 | 16.20% | 1.19× | -1.31% | 0.972–1.040 |
| large-literals | 2.432 | 2.567 | 5.26% | 1.06× | -3.12% | 0.975–1.091 |
| large-regex | 2.355 | 2.645 | 10.96% | 1.12× | 0.67% | 0.948–1.055 |
| common-count-lines | 2.451 | 5.991 | 59.09% | 2.44× | -4.46% | 0.990–1.060 |
| common-output | 65.755 | 65.851 | 0.15% | 1.00× | -7.28% | 1.040–1.095 |
| common-prefixed-output | 130.501 | 137.198 | 4.88% | 1.05× | -0.29% | 0.999–1.026 |
| standard-input | 2.132 | 2.495 | 14.54% | 1.17× | -2.46% | 0.980–1.101 |
| tree-one-thread | 1.115 | 1.206 | 7.53% | 1.08× | -2.69% | 0.975–1.089 |
| tree-four-threads | 1.159 | 1.296 | 10.55% | 1.12× | 0.54% | 0.944–1.008 |
| tree-sparse-one-thread | 2.699 | 3.080 | 12.37% | 1.14× | -3.26% | 0.995–1.058 |
| tree-sparse-four-threads | 1.689 | 1.944 | 13.14% | 1.15× | -1.13% | 0.991–1.067 |
| tree-sparse-line-count | 1.721 | 1.934 | 11.03% | 1.12× | -3.25% | 0.966–1.061 |
| tree-sparse-file-list | 1.204 | 1.317 | 8.58% | 1.09× | 3.14% | 0.921–1.012 |
| tree-dense-one-thread | 56.665 | 61.033 | 7.16% | 1.08× | 0.70% | 0.942–1.029 |
| tree-dense-four-threads | 58.163 | 60.095 | 3.21% | 1.03× | -2.63% | 0.969–1.054 |
| repo-fn-output | 2.182 | 2.342 | 6.82% | 1.07× | 1.70% | 0.836–1.036 |
| repo-fn-file-list | 1.633 | 1.650 | 1.04% | 1.01× | -10.33% | 1.036–1.136 |
| repo-fn-line-count | 1.888 | 2.006 | 5.92% | 1.06× | -8.55% | 1.035–1.130 |
| kujo-source-tree | 2.066 | 2.096 | 1.43% | 1.01× | -6.51% | 1.010–1.094 |
| tree-compressed-gzip | 1.648 | 2.289 | 28.01% | 1.39× | -0.60% | 0.944–1.347 |
| tree-compressed-zstd | 1.307 | 1.383 | 5.45% | 1.06× | -3.76% | 0.976–1.178 |
| fixed-pattern-file-1000 | 0.848 | 2.532 | 66.52% | 2.99× | -2.25% | 0.968–1.091 |
| fixed-pattern-file-10000 | 1.718 | 7.009 | 75.49% | 4.08× | -4.89% | 1.012–1.153 |
| source-tree-file-list | 1.329 | 1.535 | 13.43% | 1.16× | -1.57% | 0.999–1.037 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.350 | 1.488 | 1.615 | 0.920–3.252 |
| tree-sparse-one-thread | 3.314 | 2.847 | 3.209 | 0.762–0.896 |
| tree-sparse-four-threads | 1.955 | 1.732 | 2.047 | 0.846–0.971 |
| tree-sparse-line-count | 1.972 | 1.777 | 2.076 | 0.869–0.959 |
| kujo-source-tree | 1.963 | 1.898 | 2.059 | 0.928–1.008 |
| source-tree-file-list | 1.870 | 1.725 | 1.931 | 0.895–0.973 |
| tree-dense-four-threads | 58.241 | 55.333 | 60.021 | 0.926–1.013 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 119.959 | 18.571 |
| regular | kujo-rg | 119.917 | 18.086 |
| regular | bgrep | 129.913 | 23.472 |
| tmpfs | prior-kujo-rg | 11.409 | 11.342 |
| tmpfs | kujo-rg | 11.359 | 11.294 |
| tmpfs | bgrep | 16.617 | 16.483 |
| discard | prior-kujo-rg | 5.276 | 5.226 |
| discard | kujo-rg | 5.253 | 5.178 |
| discard | bgrep | 10.933 | 10.829 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.833 | 1.820 | 1.890 |
| large-no-match | 1.715 | 1.593 | 1.960 |
| large-regex | 2.364 | 2.478 | 2.654 |
| common-prefixed-output | 18.593 | 18.450 | 23.521 |
| tree-one-thread | 0.951 | 0.952 | 1.016 |
| tree-four-threads | 1.868 | 1.850 | 1.920 |
| tree-sparse-one-thread | 2.362 | 2.372 | 2.620 |
| tree-sparse-four-threads | 3.976 | 4.015 | 4.480 |
| tree-sparse-line-count | 3.834 | 3.826 | 4.446 |
| tree-dense-one-thread | 7.972 | 7.981 | 10.332 |
| tree-dense-four-threads | 12.772 | 12.718 | 11.069 |
| repo-fn-output | 3.452 | 3.485 | 3.450 |
| repo-fn-file-list | 1.958 | 1.914 | 1.952 |
| kujo-source-tree | 1.391 | 1.370 | 1.450 |
| tree-compressed-zstd | 1.762 | 1.743 | 1.026 |
| source-tree-file-list | 1.286 | 1.322 | 1.508 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.512 | 0.512 | 1.120 | 1.077 | 0.538 | 1.177 | 0.361 |
| large-literal | 2.006 | 2.076 | 2.991 | 2.991 | 2.166 | 3.106 | 3.903 |
| large-no-match | 1.892 | 1.917 | 2.786 | 2.848 | 2.288 | 2.909 | 5.400 |
| large-literals | 2.358 | 2.432 | 3.384 | 3.366 | 2.567 | 4.015 | 5.392 |
| large-regex | 2.371 | 2.355 | 3.316 | 3.328 | 2.645 | 3.146 | 1.985 |
| common-count-lines | 2.346 | 2.451 | 3.304 | 3.274 | 5.991 | 12.117 | 7.000 |
| common-output | 61.294 | 65.755 | 63.252 | 67.383 | 65.851 | 79.313 | 74.967 |
| common-prefixed-output | 130.120 | 130.501 | 130.039 | 129.910 | 137.198 | 159.861 | 149.963 |
| standard-input | 2.081 | 2.132 | 3.025 | 2.916 | 2.495 | 3.332 | 3.910 |
| tree-one-thread | 1.086 | 1.115 | 1.696 | 1.731 | 1.206 | 2.306 | 0.969 |
| tree-four-threads | 1.165 | 1.159 | 1.802 | 1.955 | 1.296 | 2.764 | — |
| tree-sparse-one-thread | 2.614 | 2.699 | 3.497 | 3.478 | 3.080 | 4.011 | 2.684 |
| tree-sparse-four-threads | 1.670 | 1.689 | 2.348 | 2.372 | 1.944 | 4.703 | — |
| tree-sparse-line-count | 1.667 | 1.721 | 2.452 | 2.450 | 1.934 | 3.891 | — |
| tree-sparse-file-list | 1.243 | 1.204 | 1.980 | 1.931 | 1.317 | 2.773 | — |
| tree-dense-one-thread | 57.063 | 56.665 | 57.886 | 57.151 | 61.033 | 67.581 | 64.519 |
| tree-dense-four-threads | 56.673 | 58.163 | 58.770 | 59.968 | 60.095 | 62.489 | — |
| repo-fn-output | 2.220 | 2.182 | 3.103 | 3.162 | 2.342 | 7.227 | 9.614 |
| repo-fn-file-list | 1.480 | 1.633 | 2.494 | 2.491 | 1.650 | 6.837 | 1.449 |
| repo-fn-line-count | 1.739 | 1.888 | 2.828 | 2.723 | 2.006 | 7.048 | — |
| kujo-source-tree | 1.940 | 2.066 | 2.815 | 2.829 | 2.096 | 5.621 | — |
| tree-compressed-gzip | 1.638 | 1.648 | 2.497 | 2.495 | 2.289 | 10.132 | — |
| tree-compressed-zstd | 1.260 | 1.307 | 2.175 | 2.123 | 1.383 | 12.379 | — |
| fixed-pattern-file-1000 | 0.829 | 0.848 | 1.523 | 1.522 | 2.532 | 4.527 | 0.921 |
| fixed-pattern-file-10000 | 1.638 | 1.718 | 2.482 | 2.494 | 7.009 | 12.191 | 4.900 |
| source-tree-file-list | 1.309 | 1.329 | 2.039 | 2.094 | 1.535 | 2.014 | 1.470 |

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
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-qualify-early-directory-sharing-001`.

- [Raw standard CI benchmark](evidence/root-work-sharing-linux.json)
- [Raw controls and traces](evidence/root-work-sharing-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
