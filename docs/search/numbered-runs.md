# Repeated numbered output and redirected writes

[CI run 49906287290](https://github.com/kujolang/kujo/actions/runs/49906287290) compared
optimized `03dee01b58b9d7fb552fe969a0069f445b2dc464` with `9e4ecff655f5d14a0edf07a3af970194e7d09539` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 18/26 | 26/26 | 14/17 |
| New Kujo rg | 20/26 | 26/26 | 14/17 |
| Prior kujo grep | 5/26 | 21/26 | 10/17 |
| New kujo grep | 5/26 | 21/26 | 10/17 |

Kujo rg gained `large-no-match`, `large-literals`, `tree-sparse-file-list`, `tree-dense-four-threads` and lost `tree-sparse-one-thread`, `tree-sparse-line-count` against Blood
on this runner. Blood led or tied on `large-literal`, `large-regex`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-line-count`, `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-output | 76.445 | 76.902 | 82.155 |
| common-prefixed-output | 156.116 | 158.282 | 165.768 |
| repo-fn-output | 4.579 | 4.803 | 5.094 |
| repo-fn-file-list | 2.909 | 2.894 | 2.883 |
| source-tree-file-list | 3.148 | 3.236 | 3.409 |
| tree-sparse-one-thread | 9.125 | 9.213 | 9.178 |
| tree-sparse-four-threads | 5.143 | 5.147 | 5.154 |
| tree-dense-four-threads | 72.455 | 71.782 | 72.119 |
| kujo-source-tree | 3.956 | 3.945 | 3.988 |

## Changes under test

The scanner passes the repeat count for identical, complete literal hits
to the internal numbered formatter. It reuses a single encoded record,
incrementing decimal digits in place. It preserves prefix and body write
boundaries on a flush or spill. The public scanner still visits each line.
For at least 64 KiB of confirmed repeated output, a worker can reserve its
existing spool budget early. Allocation failure falls back to normal growth.
The per-record spill limit still applies, including at decimal rollovers.

The [first trial](https://github.com/kujolang/kujo/actions/runs/49901020170)
used a 256 KiB plain file buffer. It won 23/26 against Blood versus 25/26
for the same-runner baseline. Repository output took 3.812 ms versus 3.599 ms
for the baseline and plain output saved only 0.43%. This revision restores
64 KiB for plain output and isolates repeated formatting from ordinary
records. The changes are measured jointly, so the results cannot isolate
the effect of buffer size.

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.

Standalone Kujo rg won 20/26 against Blood, compared with 18/26 for
the previous build on this runner. Two workloads saved at least 50%.
All three targeted output medians beat Blood. Against prior Kujo, plain
and prefixed output took 0.60% and 1.39% longer, while dense parallel
output saved 0.93%. All three intervals include parity. The focused dense
parallel replay used 25.231 ms of CPU versus 26.722 ms before and 21.230
ms for Blood. The CPU improvement does not establish a sustained wall-time
lead. The prefixed discard replay saved 47.3% against Blood, compared
with 7.4% on regular files. Only the main suite counts toward the score.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.320 | 1.325 | 0.40% | 1.00× | -4.53% | 0.994–1.070 |
| large-literal | 4.743 | 4.534 | -4.60% | 0.96× | -3.94% | 0.964–1.197 |
| large-no-match | 4.228 | 4.377 | 3.41% | 1.04× | 4.08% | 0.940–1.064 |
| large-literals | 4.287 | 4.433 | 3.28% | 1.03× | 3.87% | 0.920–1.001 |
| large-regex | 4.230 | 4.171 | -1.41% | 0.99× | -0.08% | 0.959–1.073 |
| common-count-lines | 4.165 | 7.799 | 46.60% | 1.87× | -0.79% | 0.941–1.068 |
| common-output | 76.902 | 82.155 | 6.39% | 1.07× | -0.60% | 0.982–1.027 |
| common-prefixed-output | 158.282 | 165.768 | 4.52% | 1.05× | -1.39% | 0.988–1.034 |
| standard-input | 4.755 | 4.995 | 4.80% | 1.05× | 0.29% | 0.985–1.028 |
| tree-one-thread | 2.689 | 2.685 | -0.16% | 1.00× | 0.25% | 0.960–1.043 |
| tree-four-threads | 2.294 | 2.355 | 2.57% | 1.03× | 1.66% | 0.951–1.025 |
| tree-sparse-one-thread | 9.213 | 9.178 | -0.38% | 1.00× | -0.97% | 0.994–1.040 |
| tree-sparse-four-threads | 5.147 | 5.154 | 0.14% | 1.00× | -0.08% | 0.990–1.023 |
| tree-sparse-line-count | 5.164 | 5.163 | -0.02% | 1.00× | -0.10% | 0.976–1.006 |
| tree-sparse-file-list | 2.575 | 2.615 | 1.53% | 1.02× | 1.59% | 0.974–1.002 |
| tree-dense-one-thread | 70.040 | 72.198 | 2.99% | 1.03× | 2.66% | 0.483–1.013 |
| tree-dense-four-threads | 71.782 | 72.119 | 0.47% | 1.00× | 0.93% | 0.956–1.011 |
| repo-fn-output | 4.803 | 5.094 | 5.71% | 1.06× | -4.90% | 0.776–1.280 |
| repo-fn-file-list | 2.894 | 2.883 | -0.36% | 1.00× | 0.51% | 0.967–1.028 |
| repo-fn-line-count | 3.171 | 3.353 | 5.43% | 1.06× | 0.35% | 0.974–1.048 |
| kujo-source-tree | 3.945 | 3.988 | 1.09% | 1.01× | 0.30% | 0.964–1.022 |
| tree-compressed-gzip | 2.782 | 3.455 | 19.48% | 1.24× | 6.28% | 0.889–0.990 |
| tree-compressed-zstd | 2.313 | 2.382 | 2.91% | 1.03× | 1.74% | 0.952–1.056 |
| fixed-pattern-file-1000 | 1.620 | 5.155 | 68.58% | 3.18× | 4.07% | 0.910–1.052 |
| fixed-pattern-file-10000 | 3.014 | 13.297 | 77.33% | 4.41× | -0.43% | 0.926–1.909 |
| source-tree-file-list | 3.236 | 3.409 | 5.06% | 1.05× | -2.82% | 0.975–1.041 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.927 | 2.699 | 2.775 | 0.886–0.957 |
| tree-sparse-one-thread | 10.492 | 9.126 | 9.261 | 0.865–0.898 |
| tree-sparse-four-threads | 4.669 | 4.302 | 4.513 | 0.902–0.941 |
| tree-sparse-line-count | 4.695 | 4.417 | 4.493 | 0.916–0.955 |
| kujo-source-tree | 3.797 | 3.639 | 3.686 | 0.922–1.015 |
| source-tree-file-list | 3.307 | 3.025 | 3.253 | 0.893–0.952 |
| tree-dense-four-threads | 69.430 | 70.358 | 72.802 | 0.967–1.026 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 149.971 | 40.523 |
| regular | kujo-rg | 146.118 | 38.952 |
| regular | bgrep | 157.751 | 46.726 |
| tmpfs | prior-kujo-rg | 25.447 | 25.200 |
| tmpfs | kujo-rg | 23.831 | 23.610 |
| tmpfs | bgrep | 30.983 | 30.784 |
| discard | prior-kujo-rg | 9.576 | 9.410 |
| discard | kujo-rg | 8.039 | 7.892 |
| discard | bgrep | 15.267 | 15.122 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.940 | 3.952 | 3.850 |
| common-prefixed-output | 40.478 | 39.434 | 46.495 |
| tree-one-thread | 2.551 | 2.565 | 2.589 |
| tree-sparse-one-thread | 9.450 | 9.165 | 9.367 |
| tree-sparse-four-threads | 12.325 | 12.190 | 12.231 |
| tree-sparse-line-count | 12.327 | 12.300 | 12.252 |
| tree-dense-one-thread | 18.699 | 18.078 | 20.947 |
| tree-dense-four-threads | 26.722 | 25.231 | 21.230 |
| repo-fn-output | 7.145 | 7.092 | 6.577 |
| repo-fn-file-list | 4.341 | 4.303 | 4.018 |
| kujo-source-tree | 3.486 | 3.467 | 3.565 |
| source-tree-file-list | 2.829 | 2.800 | 3.003 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.263 | 1.320 | 2.635 | 2.623 | 1.325 | 2.431 | 0.845 |
| large-literal | 4.563 | 4.743 | 5.981 | 6.024 | 4.534 | 5.778 | 6.363 |
| large-no-match | 4.408 | 4.228 | 5.847 | 5.806 | 4.377 | 5.648 | 7.974 |
| large-literals | 4.460 | 4.287 | 5.778 | 5.775 | 4.433 | 6.133 | 8.902 |
| large-regex | 4.227 | 4.230 | 5.702 | 5.627 | 4.171 | 4.968 | 3.430 |
| common-count-lines | 4.132 | 4.165 | 5.707 | 5.533 | 7.799 | 16.234 | 9.502 |
| common-output | 76.445 | 76.902 | 77.932 | 78.156 | 82.155 | 96.798 | 90.711 |
| common-prefixed-output | 156.116 | 158.282 | 163.749 | 158.015 | 165.768 | 196.064 | 191.903 |
| standard-input | 4.769 | 4.755 | 6.267 | 6.284 | 4.995 | 6.325 | 6.603 |
| tree-one-thread | 2.696 | 2.689 | 3.884 | 3.932 | 2.685 | 5.676 | 2.353 |
| tree-four-threads | 2.333 | 2.294 | 3.585 | 3.694 | 2.355 | 5.912 | — |
| tree-sparse-one-thread | 9.125 | 9.213 | 10.619 | 10.568 | 9.178 | 12.365 | 9.292 |
| tree-sparse-four-threads | 5.143 | 5.147 | 6.742 | 6.806 | 5.154 | 8.363 | — |
| tree-sparse-line-count | 5.159 | 5.164 | 6.756 | 6.703 | 5.163 | 9.011 | — |
| tree-sparse-file-list | 2.617 | 2.575 | 4.084 | 4.179 | 2.615 | 4.656 | — |
| tree-dense-one-thread | 71.958 | 70.040 | 74.920 | 72.725 | 72.198 | 86.301 | 85.246 |
| tree-dense-four-threads | 72.455 | 71.782 | 72.709 | 72.585 | 72.119 | 76.687 | — |
| repo-fn-output | 4.579 | 4.803 | 6.842 | 6.284 | 5.094 | 11.189 | 12.934 |
| repo-fn-file-list | 2.909 | 2.894 | 4.494 | 4.459 | 2.883 | 10.232 | 3.070 |
| repo-fn-line-count | 3.182 | 3.171 | 4.751 | 4.696 | 3.353 | 10.401 | — |
| kujo-source-tree | 3.956 | 3.945 | 5.391 | 5.367 | 3.988 | 9.200 | — |
| tree-compressed-gzip | 2.968 | 2.782 | 4.295 | 4.285 | 3.455 | 17.377 | — |
| tree-compressed-zstd | 2.354 | 2.313 | 3.750 | 3.680 | 2.382 | 23.726 | — |
| fixed-pattern-file-1000 | 1.688 | 1.620 | 3.069 | 3.144 | 5.155 | 8.076 | 1.756 |
| fixed-pattern-file-10000 | 3.001 | 3.014 | 4.452 | 4.434 | 13.297 | 20.831 | 9.250 |
| source-tree-file-list | 3.148 | 3.236 | 4.615 | 4.628 | 3.409 | 4.359 | 3.305 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking defects. A rejected binary run may
advance internal matched-line accounting for the run before stopping.
Stats output avoids this path. All 76 search tests in the local macOS x64
harness passed, including rollover, spill and flush checks. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-qualify-dense-numbered-output-runs-001`.

- [Raw standard CI benchmark](evidence/numbered-runs-linux.json)
- [Raw controls and traces](evidence/numbered-runs-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
