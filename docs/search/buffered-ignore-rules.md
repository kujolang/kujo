# Buffered ignore parsing and repeated search measurements

[CI run 49991902686](https://github.com/kujolang/kujo/actions/runs/49991902686) compared
optimized `3f6a7f446f391a078c5f640cbe80dfd754814470` with `f01504a5dd9cd510b29c0f885bc588c0f4fc8a7c` on one Linux x64 runner
(INTEL(R) XEON(R) PLATINUM 8573C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 13/17 |
| New Kujo rg | 24/26 | 26/26 | 13/17 |
| Prior kujo grep | 7/26 | 25/26 | 10/17 |
| New kujo grep | 6/26 | 25/26 | 10/17 |

Kujo rg gained `repo-fn-file-list` and lost `kujo-source-tree`, `tree-compressed-zstd` against Blood
on this runner. Blood led or tied on `kujo-source-tree`, `tree-compressed-zstd`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.929 | 2.953 | 3.195 |
| large-no-match | 2.603 | 2.580 | 3.425 |
| large-regex | 3.036 | 3.134 | 3.869 |
| common-count-lines | 3.241 | 3.260 | 9.348 |
| repo-fn-output | 3.604 | 3.655 | 3.690 |
| repo-fn-file-list | 2.519 | 2.420 | 2.430 |
| tree-compressed-zstd | 2.054 | 2.293 | 2.219 |
| tree-four-threads | 2.010 | 2.081 | 2.142 |

## Changes under test

[Prior qualification](retained-decoder.md) lost repository match listing
by 24 microseconds. The ignore loader now borrows complete lines from its
existing read buffer, validates each complete group once, and skips empty
and comment lines before cloning source references. Split records and
unterminated tails still use the line reader. Invalid UTF-8 switches to
line-by-line diagnostics. The tests cover BOMs, CRLF, long comments, a
multibyte character across a buffer boundary, negation, malformed input,
line numbers and recovery. No new dependencies, unsafe operations or
changes to descriptor validation, permission checks or EOF handling.

In a local Intel macOS Rust 1.96 release harness, preparing parent rules for
the absolute Kujo src directory took 1.145 ms before and 1.101 ms after
(3.78% less time). Each round averaged 500 calls, alternating binary order
and omitting two warmups from 13 pairs. This includes ancestor filesystem
lookups specific to this checkout. It does not isolate CPU parsing time.
The controls include the harness and raw data (round, variant 0 prior or
1 new, nanoseconds per call).

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

The three runs won 24, 24 and 23 of 26 against Blood. The previous build won 25 each time. Repository match listing saved 0.39%, −2.46% and −0.89%. Three cases halved time on each run. The profiling change did not establish consistent end-to-end gains. Zstandard lost in all three trials, though the compressed fixture does not load the checkout ignore file.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.887 | 0.952 | 6.86% | 1.14% | 3.42% | 3.42% |
| large-literal | 2.953 | 3.195 | 7.58% | 10.01% | 12.06% | 10.01% |
| large-no-match | 2.580 | 3.425 | 24.66% | 25.37% | 26.69% | 25.37% |
| large-literals | 3.172 | 3.911 | 18.89% | 16.25% | 18.80% | 18.80% |
| large-regex | 3.134 | 3.869 | 19.00% | 17.88% | 20.56% | 19.00% |
| common-count-lines | 3.260 | 9.348 | 65.13% | 63.35% | 65.58% | 65.13% |
| common-output | 69.033 | 75.784 | 8.91% | 9.96% | 9.80% | 9.80% |
| common-prefixed-output | 159.014 | 169.223 | 6.03% | 5.93% | 5.95% | 5.95% |
| standard-input | 2.867 | 3.628 | 20.97% | 23.66% | 21.39% | 21.39% |
| tree-one-thread | 1.898 | 1.941 | 2.22% | 5.79% | 4.36% | 4.36% |
| tree-four-threads | 2.081 | 2.142 | 2.82% | 0.24% | -0.92% | 0.24% |
| tree-sparse-one-thread | 4.602 | 4.917 | 6.42% | 6.65% | 6.34% | 6.42% |
| tree-sparse-four-threads | 3.260 | 3.466 | 5.92% | 7.27% | 6.99% | 6.99% |
| tree-sparse-line-count | 3.246 | 3.431 | 5.38% | 8.00% | 8.95% | 8.00% |
| tree-sparse-file-list | 2.065 | 2.150 | 3.97% | 2.35% | 4.64% | 3.97% |
| tree-dense-one-thread | 67.954 | 71.454 | 4.90% | 4.53% | 5.04% | 4.90% |
| tree-dense-four-threads | 69.746 | 73.311 | 4.86% | 4.54% | 6.08% | 4.86% |
| repo-fn-output | 3.655 | 3.690 | 0.96% | 2.48% | 0.59% | 0.96% |
| repo-fn-file-list | 2.420 | 2.430 | 0.39% | -2.46% | -0.89% | -0.89% |
| repo-fn-line-count | 2.800 | 3.034 | 7.72% | 6.75% | 6.29% | 6.75% |
| kujo-source-tree | 3.019 | 3.018 | -0.02% | 4.55% | 2.63% | 2.63% |
| tree-compressed-gzip | 2.675 | 3.542 | 24.50% | 26.11% | 25.96% | 25.96% |
| tree-compressed-zstd | 2.293 | 2.219 | -3.35% | -1.07% | -1.90% | -1.90% |
| fixed-pattern-file-1000 | 1.429 | 4.233 | 66.24% | 66.67% | 65.23% | 66.24% |
| fixed-pattern-file-10000 | 2.817 | 12.598 | 77.64% | 77.80% | 77.85% | 77.80% |
| source-tree-file-list | 2.474 | 2.652 | 6.71% | 6.28% | 6.11% | 6.28% |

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
| startup | 0.887 | 0.952 | 6.86% | 1.07× | -0.08% | 0.953–1.042 |
| large-literal | 2.953 | 3.195 | 7.58% | 1.08× | -0.81% | 0.978–1.082 |
| large-no-match | 2.580 | 3.425 | 24.66% | 1.33× | 0.89% | 0.960–1.028 |
| large-literals | 3.172 | 3.911 | 18.89% | 1.23× | 2.61% | 0.935–1.021 |
| large-regex | 3.134 | 3.869 | 19.00% | 1.23× | -3.22% | 0.982–1.063 |
| common-count-lines | 3.260 | 9.348 | 65.13% | 2.87× | -0.60% | 0.954–1.074 |
| common-output | 69.033 | 75.784 | 8.91% | 1.10× | 0.48% | 0.956–1.052 |
| common-prefixed-output | 159.014 | 169.223 | 6.03% | 1.06× | -0.00% | 0.941–1.069 |
| standard-input | 2.867 | 3.628 | 20.97% | 1.27× | -1.17% | 0.980–1.042 |
| tree-one-thread | 1.898 | 1.941 | 2.22% | 1.02× | -0.47% | 0.974–1.035 |
| tree-four-threads | 2.081 | 2.142 | 2.82% | 1.03× | -3.52% | 0.996–1.045 |
| tree-sparse-one-thread | 4.602 | 4.917 | 6.42% | 1.07× | -1.47% | 0.987–1.042 |
| tree-sparse-four-threads | 3.260 | 3.466 | 5.92% | 1.06× | -1.39% | 0.984–1.045 |
| tree-sparse-line-count | 3.246 | 3.431 | 5.38% | 1.06× | -0.17% | 0.975–1.062 |
| tree-sparse-file-list | 2.065 | 2.150 | 3.97% | 1.04× | -0.46% | 0.973–1.034 |
| tree-dense-one-thread | 67.954 | 71.454 | 4.90% | 1.05× | -4.78% | 1.009–1.057 |
| tree-dense-four-threads | 69.746 | 73.311 | 4.86% | 1.05× | -0.30% | 0.950–1.042 |
| repo-fn-output | 3.655 | 3.690 | 0.96% | 1.01× | -1.41% | 0.988–1.042 |
| repo-fn-file-list | 2.420 | 2.430 | 0.39% | 1.00× | 3.91% | 0.942–1.012 |
| repo-fn-line-count | 2.800 | 3.034 | 7.72% | 1.08× | -0.72% | 0.978–1.081 |
| kujo-source-tree | 3.019 | 3.018 | -0.02% | 1.00× | -3.54% | 0.990–1.062 |
| tree-compressed-gzip | 2.675 | 3.542 | 24.50% | 1.32× | 1.31% | 0.962–1.027 |
| tree-compressed-zstd | 2.293 | 2.219 | -3.35% | 0.97× | -11.62% | 1.022–1.146 |
| fixed-pattern-file-1000 | 1.429 | 4.233 | 66.24% | 2.96× | -3.41% | 0.969–1.054 |
| fixed-pattern-file-10000 | 2.817 | 12.598 | 77.64% | 4.47× | 0.72% | 0.930–1.043 |
| source-tree-file-list | 2.474 | 2.652 | 6.71% | 1.07× | 0.98% | 0.921–1.038 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.984 | 1.861 | 1.941 | 0.884–0.963 |
| tree-sparse-one-thread | 5.117 | 4.482 | 4.790 | 0.857–0.897 |
| tree-sparse-four-threads | 3.382 | 3.104 | 3.377 | 0.877–0.926 |
| tree-sparse-line-count | 3.390 | 3.080 | 3.429 | 0.882–0.929 |
| kujo-source-tree | 3.071 | 3.007 | 3.161 | 0.936–1.014 |
| source-tree-file-list | 2.562 | 2.399 | 2.670 | 0.899–0.954 |
| tree-dense-four-threads | 70.988 | 69.531 | 71.935 | 0.950–1.016 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 149.762 | 30.044 |
| regular | kujo-rg | 149.169 | 29.926 |
| regular | bgrep | 158.340 | 37.967 |
| tmpfs | prior-kujo-rg | 19.203 | 19.000 |
| tmpfs | kujo-rg | 19.374 | 19.244 |
| tmpfs | bgrep | 27.728 | 27.541 |
| discard | prior-kujo-rg | 6.954 | 6.863 |
| discard | kujo-rg | 6.998 | 6.910 |
| discard | bgrep | 15.320 | 15.203 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.472 | 2.474 | 2.739 |
| large-no-match | 2.423 | 2.442 | 3.237 |
| large-regex | 2.937 | 2.930 | 3.638 |
| common-prefixed-output | 29.321 | 29.394 | 38.098 |
| tree-one-thread | 1.610 | 1.592 | 1.687 |
| tree-four-threads | 3.027 | 3.052 | 2.946 |
| tree-sparse-one-thread | 4.290 | 4.324 | 4.530 |
| tree-sparse-four-threads | 7.538 | 7.641 | 8.036 |
| tree-sparse-line-count | 7.726 | 7.627 | 8.208 |
| tree-dense-one-thread | 13.680 | 13.605 | 17.173 |
| tree-dense-four-threads | 21.476 | 21.357 | 17.406 |
| repo-fn-output | 6.072 | 5.998 | 5.878 |
| repo-fn-file-list | 3.611 | 3.633 | 3.453 |
| kujo-source-tree | 2.535 | 2.540 | 2.641 |
| tree-compressed-zstd | 3.220 | 3.206 | 1.812 |
| source-tree-file-list | 2.226 | 2.236 | 2.468 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.886 | 0.887 | 1.740 | 1.708 | 0.952 | 1.803 | 0.635 |
| large-literal | 2.929 | 2.953 | 4.134 | 4.224 | 3.195 | 4.251 | 6.141 |
| large-no-match | 2.603 | 2.580 | 3.782 | 3.720 | 3.425 | 4.032 | 8.411 |
| large-literals | 3.257 | 3.172 | 4.419 | 4.427 | 3.911 | 5.403 | 8.831 |
| large-regex | 3.036 | 3.134 | 4.255 | 4.254 | 3.869 | 4.275 | 2.616 |
| common-count-lines | 3.241 | 3.260 | 4.505 | 4.493 | 9.348 | 16.924 | 9.876 |
| common-output | 69.365 | 69.033 | 70.649 | 70.774 | 75.784 | 89.379 | 81.687 |
| common-prefixed-output | 159.007 | 159.014 | 168.962 | 159.166 | 169.223 | 198.945 | 197.068 |
| standard-input | 2.834 | 2.867 | 4.002 | 4.017 | 3.628 | 4.665 | 5.957 |
| tree-one-thread | 1.890 | 1.898 | 2.919 | 2.918 | 1.941 | 3.783 | 1.670 |
| tree-four-threads | 2.010 | 2.081 | 3.179 | 3.235 | 2.142 | 5.252 | — |
| tree-sparse-one-thread | 4.535 | 4.602 | 5.734 | 5.772 | 4.917 | 6.565 | 4.675 |
| tree-sparse-four-threads | 3.216 | 3.260 | 4.453 | 4.327 | 3.466 | 5.981 | — |
| tree-sparse-line-count | 3.241 | 3.246 | 4.382 | 4.360 | 3.431 | 6.641 | — |
| tree-sparse-file-list | 2.055 | 2.065 | 3.098 | 3.152 | 2.150 | 4.013 | — |
| tree-dense-one-thread | 64.855 | 67.954 | 69.180 | 70.792 | 71.454 | 82.804 | 82.367 |
| tree-dense-four-threads | 69.541 | 69.746 | 70.084 | 73.685 | 73.311 | 74.058 | — |
| repo-fn-output | 3.604 | 3.655 | 4.824 | 4.833 | 3.690 | 10.279 | 15.094 |
| repo-fn-file-list | 2.519 | 2.420 | 3.692 | 3.621 | 2.430 | 9.750 | 2.304 |
| repo-fn-line-count | 2.780 | 2.800 | 3.956 | 3.969 | 3.034 | 9.995 | — |
| kujo-source-tree | 2.915 | 3.019 | 4.066 | 4.056 | 3.018 | 7.942 | — |
| tree-compressed-gzip | 2.710 | 2.675 | 3.866 | 3.864 | 3.542 | 15.069 | — |
| tree-compressed-zstd | 2.054 | 2.293 | 3.343 | 3.320 | 2.219 | 20.264 | — |
| fixed-pattern-file-1000 | 1.382 | 1.429 | 2.511 | 2.463 | 4.233 | 7.253 | 1.534 |
| fixed-pattern-file-10000 | 2.837 | 2.817 | 3.890 | 3.940 | 12.598 | 21.658 | 9.436 |
| source-tree-file-list | 2.499 | 2.474 | 3.574 | 3.606 | 2.652 | 3.422 | 2.659 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 86 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-measure-and-optimize-repository-ignore-compilation-001`.

- [Raw standard CI benchmark](evidence/buffered-ignore-rules-linux.json)
- [Raw controls and traces](evidence/buffered-ignore-rules-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
