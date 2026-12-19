# Repeated search qualification

[CI run 50010931913](https://github.com/kujolang/kujo/actions/runs/50010931913) compared
optimized `85e91155c968e1083cc1ab2763fef2836da7eccc` with `f01504a5dd9cd510b29c0f885bc588c0f4fc8a7c` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 24/26 | 26/26 | 14/17 |
| New Kujo rg | 24/26 | 26/26 | 14/17 |
| Prior kujo grep | 4/26 | 23/26 | 10/17 |
| New kujo grep | 6/26 | 23/26 | 10/17 |

Kujo rg gained `tree-one-thread`, `tree-dense-four-threads` and lost `common-prefixed-output`, `tree-dense-one-thread` against Blood
on this runner. Blood led or tied on `common-prefixed-output`, `tree-dense-one-thread`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.459 | 3.373 | 3.499 |
| large-no-match | 3.248 | 3.239 | 3.556 |
| large-regex | 3.856 | 3.818 | 4.027 |
| common-count-lines | 3.810 | 3.831 | 8.041 |
| repo-fn-output | 4.300 | 4.182 | 4.348 |
| repo-fn-file-list | 3.002 | 3.012 | 3.089 |
| tree-compressed-zstd | 2.619 | 2.649 | 2.661 |
| tree-four-threads | 2.562 | 2.557 | 2.642 |

## Changes under test

Production search code matches the baseline. The qualification workflow
now preserves three independent passes of the standard suite on the same
runner. A separate worker-count diagnostic checks equivalent output and
records 21 samples per configuration. The walker regression tests cover
invalid and split ignore records, grouped wildcard precedence and mixed
leaf and directory work under cancellation. No benchmark inputs changed.

Three experiments were rejected. The [buffered loader](buffered-ignore-rules.md)
and [wildcard filter](wildcard-starts.md) saved time in isolation but
failed to demonstrate an end-to-end benefit. [Root scheduling](root-work-sharing.md)
won all 26 cases three times on AMD, as did the prior build. It slowed
repository listing by 7–10% versus that prior build. The paired comparison
here measures variation between builds with the same production source.
Earlier [EPYC 7763 controls](https://github.com/kujolang/kujo/actions/runs/49996554725)
won 24 of 26 three times. Host differences remain a material factor.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Standalone Kujo rg won 24/26 in each pass. It won 23 of the same
workloads every time. Geometric mean time savings were 16.60%, 15.29%
and 15.89%. Three workloads reached 50% in all three. The built-in
command won 6, 7 and 6 comparisons against Blood.

Repository listing won all three times, with Kujo/Blood paired bootstrap
intervals of 0.925–1.019, 0.967–1.003 and 0.964–1.001. All include parity.
These data do not establish a durable listing lead. Prefixed output
lost in all passes. Its separate replay reversed the result on regular
storage (69.62 vs 93.49 ms) and Kujo led on tmpfs and discard as well.
This points to sensitivity to output conditions. The scored workload
and original destination remain unchanged. Single-worker dense output
lost twice and unprefixed output once.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.359 | 1.401 | 3.01% | 3.46% | 2.19% | 3.01% |
| large-literal | 3.373 | 3.499 | 3.60% | 2.10% | 3.21% | 3.21% |
| large-no-match | 3.239 | 3.556 | 8.91% | 8.54% | 6.43% | 8.54% |
| large-literals | 3.554 | 3.838 | 7.40% | 0.81% | 4.89% | 4.89% |
| large-regex | 3.818 | 4.027 | 5.19% | 3.92% | 3.17% | 3.92% |
| common-count-lines | 3.831 | 8.041 | 52.36% | 52.16% | 53.55% | 52.36% |
| common-output | 26.467 | 33.285 | 20.48% | 11.78% | -15.63% | 11.78% |
| common-prefixed-output | 92.188 | 75.061 | -22.82% | -22.87% | -22.05% | -22.82% |
| standard-input | 3.283 | 3.799 | 13.60% | 13.82% | 10.20% | 13.60% |
| tree-one-thread | 2.953 | 2.966 | 0.44% | 2.38% | 3.27% | 2.38% |
| tree-four-threads | 2.557 | 2.642 | 3.21% | 2.05% | 4.05% | 3.21% |
| tree-sparse-one-thread | 10.089 | 10.284 | 1.90% | 1.39% | 2.06% | 1.90% |
| tree-sparse-four-threads | 5.067 | 5.333 | 4.99% | 3.77% | 4.75% | 4.75% |
| tree-sparse-line-count | 5.108 | 5.348 | 4.50% | 2.78% | 5.23% | 4.50% |
| tree-sparse-file-list | 2.507 | 2.668 | 6.06% | 5.41% | 4.36% | 5.41% |
| tree-dense-one-thread | 32.926 | 28.786 | -14.38% | -33.82% | 19.41% | -14.38% |
| tree-dense-four-threads | 24.099 | 32.084 | 24.89% | 18.00% | 15.84% | 18.00% |
| repo-fn-output | 4.182 | 4.348 | 3.83% | 3.06% | 1.44% | 3.06% |
| repo-fn-file-list | 3.012 | 3.089 | 2.49% | 1.76% | 1.71% | 1.76% |
| repo-fn-line-count | 3.282 | 3.485 | 5.83% | 7.46% | 8.32% | 7.46% |
| kujo-source-tree | 3.783 | 4.067 | 6.97% | 8.14% | 5.26% | 6.97% |
| tree-compressed-gzip | 3.379 | 3.933 | 14.09% | 14.83% | 14.28% | 14.28% |
| tree-compressed-zstd | 2.649 | 2.661 | 0.48% | 3.95% | 2.14% | 2.14% |
| fixed-pattern-file-1000 | 1.767 | 5.772 | 69.38% | 69.85% | 69.59% | 69.59% |
| fixed-pattern-file-10000 | 3.371 | 15.874 | 78.77% | 78.84% | 78.43% | 78.77% |
| source-tree-file-list | 3.373 | 3.590 | 6.03% | 6.17% | 6.19% | 6.17% |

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
| repo-fn-output | 390 / 18 | 390 / 18 | 4 / 205 |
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
| startup | 1.359 | 1.401 | 3.01% | 1.03× | 0.03% | 0.975–1.063 |
| large-literal | 3.373 | 3.499 | 3.60% | 1.04× | 2.50% | 0.971–1.006 |
| large-no-match | 3.239 | 3.556 | 8.91% | 1.10× | 0.26% | 0.970–1.022 |
| large-literals | 3.554 | 3.838 | 7.40% | 1.08× | 3.50% | 0.940–0.999 |
| large-regex | 3.818 | 4.027 | 5.19% | 1.05× | 0.98% | 0.961–1.005 |
| common-count-lines | 3.831 | 8.041 | 52.36% | 2.10× | -0.55% | 0.982–1.062 |
| common-output | 26.467 | 33.285 | 20.48% | 1.26× | -2.89% | 0.778–1.238 |
| common-prefixed-output | 92.188 | 75.061 | -22.82% | 0.81× | -86.65% | 0.930–2.162 |
| standard-input | 3.283 | 3.799 | 13.60% | 1.16× | 0.77% | 0.947–1.043 |
| tree-one-thread | 2.953 | 2.966 | 0.44% | 1.00× | 0.56% | 0.981–1.017 |
| tree-four-threads | 2.557 | 2.642 | 3.21% | 1.03× | 0.20% | 0.972–1.018 |
| tree-sparse-one-thread | 10.089 | 10.284 | 1.90% | 1.02× | 0.50% | 0.986–1.008 |
| tree-sparse-four-threads | 5.067 | 5.333 | 4.99% | 1.05× | -0.40% | 0.977–1.011 |
| tree-sparse-line-count | 5.108 | 5.348 | 4.50% | 1.05× | 0.24% | 0.993–1.005 |
| tree-sparse-file-list | 2.507 | 2.668 | 6.06% | 1.06× | 0.28% | 0.975–1.012 |
| tree-dense-one-thread | 32.926 | 28.786 | -14.38% | 0.87× | -40.84% | 0.982–1.882 |
| tree-dense-four-threads | 24.099 | 32.084 | 24.89% | 1.33× | 36.03% | 0.543–1.935 |
| repo-fn-output | 4.182 | 4.348 | 3.83% | 1.04× | 2.75% | 0.949–1.046 |
| repo-fn-file-list | 3.012 | 3.089 | 2.49% | 1.03× | -0.32% | 0.976–1.019 |
| repo-fn-line-count | 3.282 | 3.485 | 5.83% | 1.06× | -1.43% | 0.993–1.035 |
| kujo-source-tree | 3.783 | 4.067 | 6.97% | 1.07× | 0.37% | 0.974–1.025 |
| tree-compressed-gzip | 3.379 | 3.933 | 14.09% | 1.16× | 0.22% | 0.959–1.032 |
| tree-compressed-zstd | 2.649 | 2.661 | 0.48% | 1.00× | -1.11% | 0.965–1.043 |
| fixed-pattern-file-1000 | 1.767 | 5.772 | 69.38% | 3.27× | -0.13% | 0.977–1.064 |
| fixed-pattern-file-10000 | 3.371 | 15.874 | 78.77% | 4.71× | 1.20% | 0.932–1.049 |
| source-tree-file-list | 3.373 | 3.590 | 6.03% | 1.06× | -0.43% | 0.968–1.018 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 3.140 | 2.874 | 2.985 | 0.907–0.922 |
| tree-sparse-one-thread | 11.588 | 10.041 | 10.280 | 0.837–0.886 |
| tree-sparse-four-threads | 5.467 | 5.007 | 5.253 | 0.905–0.930 |
| tree-sparse-line-count | 5.486 | 5.064 | 5.342 | 0.909–0.937 |
| kujo-source-tree | 3.991 | 3.735 | 3.935 | 0.916–0.974 |
| source-tree-file-list | 3.719 | 3.455 | 3.697 | 0.904–0.964 |
| tree-dense-four-threads | 39.298 | 26.336 | 45.297 | 0.430–1.623 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 58.060 | 46.076 |
| regular | kujo-rg | 69.616 | 46.272 |
| regular | bgrep | 93.486 | 55.151 |
| tmpfs | prior-kujo-rg | 28.602 | 28.350 |
| tmpfs | kujo-rg | 28.580 | 28.376 |
| tmpfs | bgrep | 37.668 | 37.382 |
| discard | prior-kujo-rg | 9.396 | 9.201 |
| discard | kujo-rg | 9.380 | 9.216 |
| discard | bgrep | 18.167 | 18.013 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.450 | 3.354 | 3.543 |
| large-no-match | 3.994 | 3.939 | 4.286 |
| large-regex | 4.225 | 4.257 | 4.333 |
| common-prefixed-output | 46.434 | 46.372 | 56.099 |
| tree-one-thread | 2.898 | 2.878 | 2.950 |
| tree-four-threads | 4.667 | 4.641 | 4.508 |
| tree-sparse-one-thread | 10.263 | 10.335 | 10.383 |
| tree-sparse-four-threads | 14.601 | 14.558 | 14.852 |
| tree-sparse-line-count | 14.809 | 14.780 | 15.017 |
| tree-dense-one-thread | 21.282 | 21.497 | 25.204 |
| tree-dense-four-threads | 30.119 | 29.574 | 25.275 |
| repo-fn-output | 8.424 | 8.473 | 8.236 |
| repo-fn-file-list | 5.252 | 5.269 | 4.939 |
| kujo-source-tree | 3.724 | 3.733 | 3.904 |
| tree-compressed-zstd | 4.129 | 4.143 | 2.432 |
| source-tree-file-list | 3.137 | 3.158 | 3.352 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.359 | 1.359 | 2.598 | 2.559 | 1.401 | 2.429 | 0.946 |
| large-literal | 3.459 | 3.373 | 4.927 | 4.994 | 3.499 | 5.299 | 5.522 |
| large-no-match | 3.248 | 3.239 | 4.679 | 4.691 | 3.556 | 4.983 | 7.485 |
| large-literals | 3.683 | 3.554 | 5.092 | 5.158 | 3.838 | 5.929 | 8.983 |
| large-regex | 3.856 | 3.818 | 5.449 | 5.378 | 4.027 | 5.346 | 3.083 |
| common-count-lines | 3.810 | 3.831 | 5.196 | 5.328 | 8.041 | 21.729 | 11.192 |
| common-output | 25.725 | 26.467 | 33.474 | 27.407 | 33.285 | 54.013 | 53.168 |
| common-prefixed-output | 49.390 | 92.188 | 84.644 | 53.953 | 75.061 | 134.310 | 93.363 |
| standard-input | 3.308 | 3.283 | 4.765 | 4.861 | 3.799 | 4.948 | 5.435 |
| tree-one-thread | 2.970 | 2.953 | 4.212 | 4.250 | 2.966 | 6.271 | 2.634 |
| tree-four-threads | 2.562 | 2.557 | 3.864 | 3.956 | 2.642 | 6.892 | — |
| tree-sparse-one-thread | 10.140 | 10.089 | 11.358 | 11.415 | 10.284 | 13.505 | 10.355 |
| tree-sparse-four-threads | 5.046 | 5.067 | 6.441 | 6.447 | 5.333 | 9.041 | — |
| tree-sparse-line-count | 5.120 | 5.108 | 6.458 | 6.477 | 5.348 | 8.990 | — |
| tree-sparse-file-list | 2.514 | 2.507 | 3.747 | 3.753 | 2.668 | 4.544 | — |
| tree-dense-one-thread | 23.378 | 32.926 | 24.474 | 24.706 | 28.786 | 41.340 | 58.264 |
| tree-dense-four-threads | 37.674 | 24.099 | 39.679 | 43.019 | 32.084 | 48.683 | — |
| repo-fn-output | 4.300 | 4.182 | 5.643 | 5.676 | 4.348 | 12.109 | 13.583 |
| repo-fn-file-list | 3.002 | 3.012 | 4.434 | 4.484 | 3.089 | 11.278 | 3.039 |
| repo-fn-line-count | 3.236 | 3.282 | 4.629 | 4.674 | 3.485 | 11.542 | — |
| kujo-source-tree | 3.797 | 3.783 | 5.172 | 5.199 | 4.067 | 9.621 | — |
| tree-compressed-gzip | 3.387 | 3.379 | 4.765 | 4.810 | 3.933 | 20.097 | — |
| tree-compressed-zstd | 2.619 | 2.649 | 4.019 | 4.089 | 2.661 | 28.824 | — |
| fixed-pattern-file-1000 | 1.765 | 1.767 | 3.137 | 3.128 | 5.772 | 9.007 | 1.958 |
| fixed-pattern-file-10000 | 3.412 | 3.371 | 4.724 | 4.735 | 15.874 | 24.703 | 9.699 |
| source-tree-file-list | 3.359 | 3.373 | 4.869 | 4.861 | 3.590 | 4.611 | 3.517 |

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
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-verify-retained-search-and-repeated-ci-scores-001`.

- [Raw standard CI benchmark](evidence/repeated-search-qualification-linux.json)
- [Raw controls and traces](evidence/repeated-search-qualification-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
