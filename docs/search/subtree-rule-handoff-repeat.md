# Linux directory scheduling and descriptor-relative traversal

[CI run 50188475868](https://github.com/kujolang/kujo/actions/runs/50188475868) compared
optimized `c8cb067e1cd228596eaefccdcc08c7ee714e8094` with `1b4a8f06d082370a37953629933ea789924e3ce8` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 25/26 | 14/17 |
| Candidate Kujo rg | 25/26 | 26/26 | 14/17 |
| Prior kujo grep | 5/26 | 22/26 | 10/17 |
| Candidate kujo grep | 5/26 | 22/26 | 10/17 |

Kujo rg gained `tree-dense-four-threads` and lost `common-prefixed-output` against Blood
on this runner. Blood led or tied on `common-prefixed-output`.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| tree-four-threads | 2.583 | 2.476 | 2.646 |
| tree-dense-one-thread | 21.854 | 22.442 | 33.445 |
| tree-dense-four-threads | 40.823 | 23.797 | 27.239 |
| startup | 1.350 | 1.335 | 1.376 |
| large-literal | 3.118 | 3.092 | 3.245 |
| large-no-match | 3.055 | 3.068 | 3.422 |
| large-regex | 3.719 | 3.660 | 3.968 |
| common-count-lines | 3.496 | 3.492 | 7.908 |
| repo-fn-output | 4.192 | 4.206 | 4.468 |
| repo-fn-file-list | 2.959 | 2.968 | 3.026 |
| tree-compressed-gzip | 2.962 | 2.973 | 3.821 |
| tree-compressed-zstd | 2.549 | 2.545 | 2.631 |
| tree-sparse-one-thread | 9.983 | 9.921 | 10.171 |

## Implementation and scope

The [previous build](serial-transfer-windows.md) is the paired baseline.
The repository listing workload finds files containing a literal with
`-l`. It reads file contents, unlike `--files`.

The [initial trial](https://github.com/kujolang/kujo/actions/runs/50178864988)
sampled the root in a separate directory read and assigned entire subtrees
to workers when it found at least two directories per thread. This helped
four-thread search by 1.80%, 2.64% and 0.57% against its paired baseline,
but hurt repository listing by 7.04%, 3.34% and 7.05%. The trial won
24/26 against Blood on all three passes. The baseline won 26/26 three
times on that runner. The repository trace showed one additional openat,
getdents64 and fstat with no reduction in reads.

The revised Linux walker uses the already buffered root listing when
discovering ignore rules. It considers up to 64 entries and keeps file
stealing on mixed roots where files equal or outnumber directories.
On sufficiently wide directory-heavy roots, workers receive the parent
ignore stack and enumerate their own subtrees. Streaming no-ignore roots
retain their bounded preview. Stdout identity is initialized once on
first handoff. Serial and parallel rule-free walks open child directories
relative to a live parent. Overlong paths retain full-path diagnostics.
File type validation, no-follow checks and live EOF probes remain enabled.

### Process-wide system calls in separate replays

The columns count openat, getdents64, fstat and read respectively.
Relative opens can shorten kernel path resolution without reducing call
counts. These traces do not time individual path components.

| Workload | Prior Kujo rg | Candidate Kujo rg | Blood |
| --- | --- | --- | --- |
| repo-fn-file-list | 189 / 28 / 162 / 184 | 189 / 28 / 162 / 184 | 195 / 28 / 0 / 174 |
| tree-four-threads | 213 / 26 / 192 / 201 | 213 / 26 / 193 / 201 | 217 / 26 / 0 / 198 |
| tree-sparse-one-thread | 1349 / 130 / 1281 / 2533 | 1349 / 130 / 1281 / 2533 | 1411 / 130 / 0 / 2530 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 37.085 | 21.283 |
| regular | kujo-rg | 43.229 | 21.320 |
| regular | bgrep | 32.692 | 25.603 |
| tmpfs | prior-kujo-rg | 12.848 | 12.728 |
| tmpfs | kujo-rg | 12.822 | 12.699 |
| tmpfs | bgrep | 16.817 | 16.692 |
| discard | prior-kujo-rg | 4.494 | 4.365 |
| discard | kujo-rg | 4.450 | 4.345 |
| discard | bgrep | 8.343 | 8.204 |

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

This is a [second qualification of the same build](subtree-rule-handoff.md).
Kujo rg won 25, 24 and 24 against Blood. The paired baseline won 25 each
time. Relative to prior Kujo, four-thread search saved 4.14%, 2.83% and
0.28%, sparse serial saved 0.62%, 0.47% and 0.07%, and repository listing
saved −0.31%, 0.53% and −3.54%. All three beat Blood on every pass.
Prefixed output lost to Blood on all three passes. Geometric mean savings
across the 26 cases were 20.05%, 17.65% and 17.45% against Blood.
Only the two large pattern files and common line counting cleared 50%
in all passes. Overall time ratios against prior Kujo varied from a
0.65% saving to a 3.48% slowdown. This does not establish a suite-wide gain.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.335 | 1.376 | 2.94% | 3.98% | 6.01% | 3.98% |
| large-literal | 3.092 | 3.245 | 4.72% | 1.62% | 5.66% | 4.72% |
| large-no-match | 3.068 | 3.422 | 10.33% | 11.56% | 9.63% | 10.33% |
| large-literals | 3.498 | 3.715 | 5.84% | 6.79% | 7.42% | 6.79% |
| large-regex | 3.660 | 3.968 | 7.77% | 8.89% | 5.63% | 7.77% |
| common-count-lines | 3.492 | 7.908 | 55.84% | 56.69% | 53.14% | 55.84% |
| common-output | 24.952 | 47.546 | 47.52% | -23.47% | 43.09% | 43.09% |
| common-prefixed-output | 90.890 | 68.611 | -32.47% | -8.92% | -24.12% | -24.12% |
| standard-input | 3.239 | 3.759 | 13.84% | 12.94% | 11.22% | 12.94% |
| tree-one-thread | 2.884 | 2.978 | 3.14% | 2.47% | 3.36% | 3.14% |
| tree-four-threads | 2.476 | 2.646 | 6.44% | 6.40% | 7.59% | 6.44% |
| tree-sparse-one-thread | 9.921 | 10.171 | 2.46% | 2.02% | 1.70% | 2.02% |
| tree-sparse-four-threads | 4.989 | 5.214 | 4.32% | 3.97% | 5.37% | 4.32% |
| tree-sparse-line-count | 5.028 | 5.245 | 4.12% | 4.42% | 6.82% | 4.42% |
| tree-sparse-file-list | 2.498 | 2.659 | 6.06% | 4.15% | 5.20% | 5.20% |
| tree-dense-one-thread | 22.442 | 33.445 | 32.90% | 20.18% | -42.35% | 20.18% |
| tree-dense-four-threads | 23.797 | 27.239 | 12.64% | 18.22% | 14.05% | 14.05% |
| repo-fn-output | 4.206 | 4.468 | 5.86% | 7.60% | 4.91% | 5.86% |
| repo-fn-file-list | 2.968 | 3.026 | 1.91% | 2.34% | 4.50% | 2.34% |
| repo-fn-line-count | 3.267 | 3.646 | 10.40% | 11.88% | 11.99% | 11.88% |
| kujo-source-tree | 3.784 | 3.952 | 4.27% | 3.75% | 4.96% | 4.27% |
| tree-compressed-gzip | 2.973 | 3.821 | 22.21% | 22.21% | 18.19% | 22.21% |
| tree-compressed-zstd | 2.545 | 2.631 | 3.27% | 2.33% | 4.49% | 3.27% |
| fixed-pattern-file-1000 | 1.692 | 5.666 | 70.14% | 69.72% | 69.47% | 69.72% |
| fixed-pattern-file-10000 | 3.251 | 15.544 | 79.09% | 79.18% | 78.44% | 79.09% |
| source-tree-file-list | 3.309 | 3.520 | 5.98% | 5.21% | 5.35% | 5.35% |

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-four-threads. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| tree-four-threads | 4 / 201 | 4 / 201 | 4 / 198 |
| tree-dense-one-thread | 124 / 7 | 124 / 7 | 4 / 50 |
| tree-dense-four-threads | 124 / 7 | 124 / 7 | 4 / 50 |
| large-literal | 72 / 5 | 72 / 5 | 4 / 70 |
| large-no-match | 72 / 5 | 72 / 5 | 4 / 70 |
| large-regex | 72 / 11 | 72 / 11 | 4 / 70 |
| repo-fn-output | 390 / 18 | 390 / 17 | 4 / 205 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-gzip | 84 / 13 | 84 / 13 | 4 / 122 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |
| tree-sparse-one-thread | 4 / 2533 | 4 / 2533 | 4 / 2530 |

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
| startup | 1.335 | 1.376 | 2.94% | 1.03× | 1.12% | 0.967–1.007 |
| large-literal | 3.092 | 3.245 | 4.72% | 1.05× | 0.82% | 0.973–1.013 |
| large-no-match | 3.068 | 3.422 | 10.33% | 1.12× | -0.44% | 0.984–1.024 |
| large-literals | 3.498 | 3.715 | 5.84% | 1.06× | -1.36% | 0.950–1.033 |
| large-regex | 3.660 | 3.968 | 7.77% | 1.08× | 1.60% | 0.973–1.018 |
| common-count-lines | 3.492 | 7.908 | 55.84% | 2.26× | 0.12% | 0.983–1.076 |
| common-output | 24.952 | 47.546 | 47.52% | 1.91× | 11.94% | 0.559–1.422 |
| common-prefixed-output | 90.890 | 68.611 | -32.47% | 0.75× | -78.42% | 0.533–2.079 |
| standard-input | 3.239 | 3.759 | 13.84% | 1.16× | 1.01% | 0.974–1.037 |
| tree-one-thread | 2.884 | 2.978 | 3.14% | 1.03× | 1.35% | 0.974–1.001 |
| tree-four-threads | 2.476 | 2.646 | 6.44% | 1.07× | 4.14% | 0.955–0.977 |
| tree-sparse-one-thread | 9.921 | 10.171 | 2.46% | 1.03× | 0.62% | 0.988–1.017 |
| tree-sparse-four-threads | 4.989 | 5.214 | 4.32% | 1.05× | 0.84% | 0.782–1.002 |
| tree-sparse-line-count | 5.028 | 5.245 | 4.12% | 1.04× | 0.37% | 0.988–1.005 |
| tree-sparse-file-list | 2.498 | 2.659 | 6.06% | 1.06× | 0.94% | 0.977–1.026 |
| tree-dense-one-thread | 22.442 | 33.445 | 32.90% | 1.49× | -2.69% | 0.529–1.143 |
| tree-dense-four-threads | 23.797 | 27.239 | 12.64% | 1.14× | 41.71% | 0.505–1.893 |
| repo-fn-output | 4.206 | 4.468 | 5.86% | 1.06× | -0.32% | 0.976–1.028 |
| repo-fn-file-list | 2.968 | 3.026 | 1.91% | 1.02× | -0.31% | 0.982–1.026 |
| repo-fn-line-count | 3.267 | 3.646 | 10.40% | 1.12× | 0.38% | 0.975–1.019 |
| kujo-source-tree | 3.784 | 3.952 | 4.27% | 1.04× | 0.12% | 0.978–1.012 |
| tree-compressed-gzip | 2.973 | 3.821 | 22.21% | 1.29× | -0.38% | 0.990–1.024 |
| tree-compressed-zstd | 2.545 | 2.631 | 3.27% | 1.03× | 0.14% | 0.981–1.032 |
| fixed-pattern-file-1000 | 1.692 | 5.666 | 70.14% | 3.35× | -0.60% | 0.973–1.015 |
| fixed-pattern-file-10000 | 3.251 | 15.544 | 79.09% | 4.78× | 0.17% | 0.980–1.027 |
| source-tree-file-list | 3.309 | 3.520 | 5.98% | 1.06× | 0.28% | 0.984–1.003 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 3.091 | 3.023 | 3.147 | 0.967–0.993 |
| tree-four-threads | 2.679 | 2.578 | 2.876 | 0.940–1.017 |
| tree-one-thread | 3.279 | 3.064 | 3.249 | 0.910–0.950 |
| tree-sparse-one-thread | 12.335 | 10.848 | 11.102 | 0.862–0.904 |
| tree-sparse-four-threads | 5.548 | 5.084 | 5.403 | 0.896–0.936 |
| tree-sparse-line-count | 5.521 | 5.047 | 5.339 | 0.905–0.934 |
| kujo-source-tree | 4.079 | 3.829 | 4.096 | 0.913–0.985 |
| source-tree-file-list | 3.638 | 3.397 | 3.583 | 0.919–0.962 |
| tree-dense-four-threads | 23.674 | 38.130 | 40.295 | 0.510–1.843 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 67.923 | 47.191 |
| regular | kujo-rg | 79.749 | 47.507 |
| regular | bgrep | 101.298 | 58.615 |
| tmpfs | prior-kujo-rg | 28.951 | 28.730 |
| tmpfs | kujo-rg | 29.054 | 28.771 |
| tmpfs | bgrep | 39.304 | 39.016 |
| discard | prior-kujo-rg | 9.007 | 8.894 |
| discard | kujo-rg | 9.066 | 8.920 |
| discard | bgrep | 18.081 | 17.933 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.306 | 3.356 | 3.422 |
| large-no-match | 3.318 | 3.310 | 3.676 |
| large-regex | 3.617 | 3.660 | 4.028 |
| common-prefixed-output | 46.961 | 46.882 | 58.085 |
| tree-one-thread | 2.772 | 2.785 | 2.858 |
| tree-four-threads | 4.598 | 4.300 | 4.411 |
| tree-sparse-one-thread | 9.928 | 9.871 | 10.212 |
| tree-sparse-four-threads | 14.530 | 14.537 | 14.860 |
| tree-sparse-line-count | 14.633 | 14.717 | 14.966 |
| tree-dense-one-thread | 20.475 | 20.539 | 24.765 |
| tree-dense-four-threads | 30.313 | 30.435 | 26.673 |
| repo-fn-output | 8.366 | 8.322 | 8.133 |
| repo-fn-file-list | 5.193 | 5.216 | 4.818 |
| kujo-source-tree | 3.682 | 3.692 | 3.820 |
| tree-compressed-gzip | 6.494 | 6.279 | 3.642 |
| tree-compressed-zstd | 4.266 | 4.356 | 2.450 |
| source-tree-file-list | 3.199 | 3.213 | 3.366 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.350 | 1.335 | 2.533 | 2.536 | 1.376 | 2.440 | 0.943 |
| large-literal | 3.118 | 3.092 | 4.767 | 4.758 | 3.245 | 5.006 | 5.312 |
| large-no-match | 3.055 | 3.068 | 4.572 | 4.640 | 3.422 | 4.770 | 7.373 |
| large-literals | 3.451 | 3.498 | 5.110 | 5.073 | 3.715 | 5.867 | 8.991 |
| large-regex | 3.719 | 3.660 | 5.374 | 5.329 | 3.968 | 5.228 | 2.954 |
| common-count-lines | 3.496 | 3.492 | 5.030 | 5.182 | 7.908 | 22.823 | 10.988 |
| common-output | 28.337 | 24.952 | 26.509 | 27.927 | 47.546 | 53.403 | 42.308 |
| common-prefixed-output | 50.943 | 90.890 | 87.524 | 71.494 | 68.611 | 144.270 | 91.980 |
| standard-input | 3.272 | 3.239 | 4.860 | 4.850 | 3.759 | 5.019 | 5.476 |
| tree-one-thread | 2.924 | 2.884 | 4.136 | 4.168 | 2.978 | 6.241 | 2.629 |
| tree-four-threads | 2.583 | 2.476 | 3.888 | 3.783 | 2.646 | 6.341 | — |
| tree-sparse-one-thread | 9.983 | 9.921 | 11.165 | 11.130 | 10.171 | 13.329 | 10.336 |
| tree-sparse-four-threads | 5.031 | 4.989 | 6.222 | 6.256 | 5.214 | 8.957 | — |
| tree-sparse-line-count | 5.047 | 5.028 | 6.339 | 6.330 | 5.245 | 9.011 | — |
| tree-sparse-file-list | 2.521 | 2.498 | 3.700 | 3.725 | 2.659 | 4.504 | — |
| tree-dense-one-thread | 21.854 | 22.442 | 26.554 | 30.162 | 33.445 | 46.639 | 44.902 |
| tree-dense-four-threads | 40.823 | 23.797 | 39.740 | 42.677 | 27.239 | 38.956 | — |
| repo-fn-output | 4.192 | 4.206 | 5.642 | 5.580 | 4.468 | 12.005 | 13.564 |
| repo-fn-file-list | 2.959 | 2.968 | 4.360 | 4.318 | 3.026 | 11.136 | 2.994 |
| repo-fn-line-count | 3.279 | 3.267 | 4.717 | 4.677 | 3.646 | 11.505 | — |
| kujo-source-tree | 3.788 | 3.784 | 5.095 | 5.136 | 3.952 | 9.604 | — |
| tree-compressed-gzip | 2.962 | 2.973 | 4.300 | 4.181 | 3.821 | 19.689 | — |
| tree-compressed-zstd | 2.549 | 2.545 | 3.919 | 3.934 | 2.631 | 28.402 | — |
| fixed-pattern-file-1000 | 1.682 | 1.692 | 3.017 | 2.970 | 5.666 | 8.872 | 1.893 |
| fixed-pattern-file-10000 | 3.256 | 3.251 | 4.639 | 4.633 | 15.544 | 24.639 | 9.382 |
| source-tree-file-list | 3.319 | 3.309 | 4.600 | 4.640 | 3.520 | 4.485 | 3.479 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review identified a diagnostic issue for vanished subtrees.
The fix has a Linux regression test. All 93 local macOS x64 search
harness tests and 220 ignore library tests passed. Linux CI also
exercises wide and mixed roots. The general walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-accelerate-linux-listing-and-sparse-searches-using-descriptor-relative-traversal-001`.

- [Raw standard CI benchmark](evidence/subtree-rule-handoff-repeat-linux.json)
- [Raw controls and traces](evidence/subtree-rule-handoff-repeat-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
