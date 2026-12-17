# Sparse directory scanning and positional input startup

[CI run 50124615360](https://github.com/kujolang/kujo/actions/runs/50124615360) compared
optimized `d5af14f3bad6b82d0c95bb342dd677199d916811` with `f7815743d53391297472fb42cc6fa6696f303506` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 14/17 |
| Retested Kujo rg | 25/26 | 26/26 | 14/17 |
| Prior kujo grep | 7/26 | 22/26 | 10/17 |
| Retested kujo grep | 7/26 | 21/26 | 10/17 |

Kujo rg gained none and lost `repo-fn-file-list` against Blood
on this runner. Blood led or tied on `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | Retested Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| startup | 1.136 | 1.129 | 1.199 |
| large-literal | 2.966 | 3.030 | 3.201 |
| large-no-match | 2.840 | 2.910 | 3.157 |
| large-regex | 3.427 | 3.551 | 3.651 |
| common-count-lines | 3.387 | 3.367 | 7.103 |
| repo-fn-output | 3.481 | 3.496 | 3.699 |
| repo-fn-file-list | 2.517 | 2.577 | 2.565 |
| tree-compressed-gzip | 2.458 | 2.450 | 3.361 |
| tree-compressed-zstd | 2.228 | 2.294 | 2.346 |
| tree-sparse-one-thread | 9.165 | 9.102 | 9.363 |

## Implementation and scope

The [previous build](gzip-worker-reuse.md) runs alongside the candidate.
The [first trial](https://github.com/kujolang/kujo/actions/runs/50098662718)
borrowed buffers across directory siblings and bypassed dispatch for
one input. It scored 22, 23 and 23 wins. Serial sparse listing took
1.58%, 1.24% and 1.20% longer than the paired baseline. Startup also
took longer in each pass. We reverted both changes and retained a
regression test covering 80 misses, an unterminated hit, UTF-16 and
binary data, both selection directions and an all-miss exit status.

The [second trial](https://github.com/kujolang/kujo/actions/runs/50105560122)
isolated decoder recovery and simplified single-root argument handling.
It scored 21, 24 and 22 wins. Sparse serial listing saved 11.19%, 10.54%
and 10.33% against Blood, but dense serial output lost all three times.
[Halving the prefixed regular file buffer](https://github.com/kujolang/kujo/actions/runs/50111960260)
scored 24, 23 and 24 wins. Sparse serial listing took longer than the
paired baseline in every pass and large literal lost to Blood three times.
Both the decoder and output buffer experiments were reverted.

[The fourth trial](https://github.com/kujolang/kujo/actions/runs/50118303513)
computed path separators once per directory and simplified single-root
parsing. It scored 24, 22 and 23 wins versus 24, 25 and 24 for the
paired baseline. Sparse serial listing was within 0.3% of the baseline
on every pass. We rejected both changes.

The final build restores the production search code from the paired
baseline. Any timing difference between the two builds measures variation,
not an optimization. The suite searches the checkout itself, so additional
test source can affect repository workloads equally for both builds.
The Linux test now checks exact paths including a non-UTF-8 name, a dot
component and repeated slashes. The workflow runs the sparse regression
by its current name. A new [scorecard](../../scripts/native_search_scores.py)
verifies all three passes against raw medians and reports lost wins and
half-time counts in the job summary. Benchmark arguments and scoring
inputs are unchanged.

## Startup and filesystem controls

The primary startup budget for 50% savings was 0.600 ms. Launching
/usr/bin/true alone took 0.746 ms. Kujo rg and Blood version probes took
1.220 and 1.324 ms. Reading the 17,281,248-byte large input with dd took
3.388 ms and copying 33,488,904 prefixed bytes to a regular file took
114.723 ms. These separate 11-sample measurements are context, not
lower bounds. No control time is deducted.

The serial sparse trace recorded 2,533 reads, 1,349 opens, 1,349 closes
and 1,281 fstats. The descriptor checks protect against replacement
between enumeration and open. A short read cannot rule out an append.
Neither safeguard was removed. The final paired interval for this case
includes equal performance. The regression is still open.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

The restored standalone build won 25, 23 and 26 cases, while the paired
baseline won 26, 25 and 25. Only 23 cases won on all passes. The
geometric mean savings against Blood were 16.33%, 15.90% and 16.40%.
Three, two and three cases reached 50%. Only the two pattern files
cleared that threshold consistently. Startup won all three passes.
Repository matching file names lost twice, large literal and sparse
serial listing once each. None of the four experiments demonstrated a
consistent improvement over the baseline.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.129 | 1.199 | 5.84% | 2.34% | 3.63% | 3.63% |
| large-literal | 3.030 | 3.201 | 5.35% | -4.17% | 4.58% | 4.58% |
| large-no-match | 2.910 | 3.157 | 7.81% | 9.19% | 6.93% | 7.81% |
| large-literals | 3.567 | 3.637 | 1.94% | 4.14% | 4.94% | 4.14% |
| large-regex | 3.551 | 3.651 | 2.74% | 5.95% | 8.59% | 5.95% |
| common-count-lines | 3.367 | 7.103 | 52.59% | 49.75% | 52.08% | 52.08% |
| common-output | 73.596 | 80.226 | 8.26% | 2.26% | 0.53% | 2.26% |
| common-prefixed-output | 150.090 | 158.123 | 5.08% | 3.96% | 5.84% | 5.08% |
| standard-input | 3.073 | 3.431 | 10.42% | 12.67% | 12.25% | 12.25% |
| tree-one-thread | 2.677 | 2.697 | 0.74% | 3.13% | 1.88% | 1.88% |
| tree-four-threads | 2.378 | 2.489 | 4.47% | 2.90% | 0.95% | 2.90% |
| tree-sparse-one-thread | 9.102 | 9.363 | 2.79% | -0.07% | 2.82% | 2.79% |
| tree-sparse-four-threads | 4.350 | 4.482 | 2.95% | 3.41% | 2.48% | 2.95% |
| tree-sparse-line-count | 4.433 | 4.492 | 1.32% | 2.39% | 2.45% | 2.39% |
| tree-sparse-file-list | 2.222 | 2.255 | 1.48% | 3.52% | 2.80% | 2.80% |
| tree-dense-one-thread | 61.924 | 66.705 | 7.17% | 11.26% | 6.92% | 7.17% |
| tree-dense-four-threads | 64.531 | 67.170 | 3.93% | 4.91% | 5.81% | 4.91% |
| repo-fn-output | 3.496 | 3.699 | 5.49% | 3.40% | 4.94% | 4.94% |
| repo-fn-file-list | 2.577 | 2.565 | -0.49% | -0.27% | 1.04% | -0.27% |
| repo-fn-line-count | 2.825 | 3.044 | 7.18% | 5.79% | 7.35% | 7.18% |
| kujo-source-tree | 3.452 | 3.459 | 0.20% | 0.57% | 2.69% | 0.57% |
| tree-compressed-gzip | 2.450 | 3.361 | 27.10% | 28.11% | 27.40% | 27.40% |
| tree-compressed-zstd | 2.294 | 2.346 | 2.24% | 1.63% | 2.22% | 2.22% |
| fixed-pattern-file-1000 | 1.538 | 4.774 | 67.79% | 67.54% | 67.67% | 67.67% |
| fixed-pattern-file-10000 | 2.849 | 12.740 | 77.64% | 77.65% | 77.53% | 77.64% |
| source-tree-file-list | 2.982 | 3.119 | 4.38% | 3.82% | 3.17% | 3.82% |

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
| startup | 1.129 | 1.199 | 5.84% | 1.06× | 0.59% | 0.966–1.034 |
| large-literal | 3.030 | 3.201 | 5.35% | 1.06× | -2.16% | 0.980–1.059 |
| large-no-match | 2.910 | 3.157 | 7.81% | 1.08× | -2.50% | 0.945–1.185 |
| large-literals | 3.567 | 3.637 | 1.94% | 1.02× | -0.32% | 0.973–1.090 |
| large-regex | 3.551 | 3.651 | 2.74% | 1.03× | -3.62% | 0.968–1.120 |
| common-count-lines | 3.367 | 7.103 | 52.59% | 2.11× | 0.57% | 0.949–1.051 |
| common-output | 73.596 | 80.226 | 8.26% | 1.09× | 4.22% | 0.928–1.005 |
| common-prefixed-output | 150.090 | 158.123 | 5.08% | 1.05× | -0.07% | 1.000–1.069 |
| standard-input | 3.073 | 3.431 | 10.42% | 1.12× | -1.63% | 0.975–1.060 |
| tree-one-thread | 2.677 | 2.697 | 0.74% | 1.01× | -1.00% | 0.993–1.043 |
| tree-four-threads | 2.378 | 2.489 | 4.47% | 1.05× | -0.92% | 0.984–1.045 |
| tree-sparse-one-thread | 9.102 | 9.363 | 2.79% | 1.03× | 0.69% | 0.976–1.003 |
| tree-sparse-four-threads | 4.350 | 4.482 | 2.95% | 1.03× | 0.13% | 0.993–1.021 |
| tree-sparse-line-count | 4.433 | 4.492 | 1.32% | 1.01× | -0.73% | 0.984–1.023 |
| tree-sparse-file-list | 2.222 | 2.255 | 1.48% | 1.02× | -1.48% | 0.986–1.053 |
| tree-dense-one-thread | 61.924 | 66.705 | 7.17% | 1.08× | 0.98% | 0.939–1.013 |
| tree-dense-four-threads | 64.531 | 67.170 | 3.93% | 1.04× | 0.07% | 0.955–1.026 |
| repo-fn-output | 3.496 | 3.699 | 5.49% | 1.06× | -0.42% | 0.947–1.040 |
| repo-fn-file-list | 2.577 | 2.565 | -0.49% | 1.00× | -2.40% | 0.998–1.037 |
| repo-fn-line-count | 2.825 | 3.044 | 7.18% | 1.08× | -1.29% | 0.993–1.024 |
| kujo-source-tree | 3.452 | 3.459 | 0.20% | 1.00× | -1.32% | 0.992–1.043 |
| tree-compressed-gzip | 2.450 | 3.361 | 27.10% | 1.37× | 0.33% | 0.963–1.042 |
| tree-compressed-zstd | 2.294 | 2.346 | 2.24% | 1.02× | -2.92% | 1.000–1.052 |
| fixed-pattern-file-1000 | 1.538 | 4.774 | 67.79% | 3.10× | -0.80% | 0.976–1.035 |
| fixed-pattern-file-10000 | 2.849 | 12.740 | 77.64% | 4.47× | -0.85% | 0.993–1.022 |
| source-tree-file-list | 2.982 | 3.119 | 4.38% | 1.05× | -0.36% | 0.976–1.028 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.873 | 2.556 | 2.679 | 0.879–0.916 |
| tree-sparse-one-thread | 9.999 | 8.977 | 9.000 | 0.887–0.905 |
| tree-sparse-four-threads | 4.608 | 4.307 | 4.464 | 0.930–0.947 |
| tree-sparse-line-count | 4.648 | 4.392 | 4.460 | 0.931–0.950 |
| kujo-source-tree | 3.580 | 3.382 | 3.454 | 0.915–0.985 |
| source-tree-file-list | 3.196 | 2.979 | 3.211 | 0.902–0.941 |
| tree-dense-four-threads | 60.027 | 60.179 | 62.431 | 0.921–1.084 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 139.988 | 38.493 |
| regular | kujo-rg | 140.009 | 38.483 |
| regular | bgrep | 149.494 | 44.990 |
| tmpfs | prior-kujo-rg | 23.813 | 23.628 |
| tmpfs | kujo-rg | 23.773 | 23.608 |
| tmpfs | bgrep | 30.835 | 30.625 |
| discard | prior-kujo-rg | 7.099 | 6.993 |
| discard | kujo-rg | 7.076 | 6.980 |
| discard | bgrep | 14.545 | 14.432 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Retested Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.079 | 3.121 | 3.007 |
| large-no-match | 2.868 | 2.900 | 3.233 |
| large-regex | 3.334 | 3.276 | 3.510 |
| common-prefixed-output | 39.292 | 39.301 | 46.064 |
| tree-one-thread | 2.389 | 2.326 | 2.390 |
| tree-four-threads | 3.746 | 3.758 | 3.547 |
| tree-sparse-one-thread | 8.785 | 8.767 | 8.771 |
| tree-sparse-four-threads | 12.230 | 12.207 | 12.238 |
| tree-sparse-line-count | 12.385 | 12.396 | 12.341 |
| tree-dense-one-thread | 17.476 | 17.492 | 20.382 |
| tree-dense-four-threads | 24.430 | 24.418 | 20.345 |
| repo-fn-output | 6.410 | 6.422 | 6.285 |
| repo-fn-file-list | 4.057 | 4.056 | 3.813 |
| kujo-source-tree | 3.088 | 3.096 | 3.117 |
| tree-compressed-gzip | 4.178 | 4.165 | 3.030 |
| tree-compressed-zstd | 3.279 | 3.297 | 1.969 |
| source-tree-file-list | 2.752 | 2.761 | 2.889 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Retested Kujo rg | Prior kujo grep | Retested kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.136 | 1.129 | 2.209 | 2.190 | 1.199 | 2.070 | 0.815 |
| large-literal | 2.966 | 3.030 | 4.565 | 4.471 | 3.201 | 4.365 | 4.993 |
| large-no-match | 2.840 | 2.910 | 4.206 | 4.325 | 3.157 | 4.222 | 6.673 |
| large-literals | 3.556 | 3.567 | 5.081 | 4.946 | 3.637 | 5.428 | 8.068 |
| large-regex | 3.427 | 3.551 | 4.926 | 4.992 | 3.651 | 4.553 | 2.962 |
| common-count-lines | 3.387 | 3.367 | 4.802 | 4.756 | 7.103 | 15.590 | 8.893 |
| common-output | 76.839 | 73.596 | 77.997 | 76.470 | 80.226 | 95.634 | 89.020 |
| common-prefixed-output | 149.987 | 150.090 | 149.993 | 150.075 | 158.123 | 190.077 | 189.544 |
| standard-input | 3.024 | 3.073 | 4.550 | 4.533 | 3.431 | 4.562 | 5.002 |
| tree-one-thread | 2.651 | 2.677 | 3.922 | 3.919 | 2.697 | 5.736 | 2.376 |
| tree-four-threads | 2.356 | 2.378 | 3.797 | 3.856 | 2.489 | 6.033 | — |
| tree-sparse-one-thread | 9.165 | 9.102 | 10.479 | 10.421 | 9.363 | 12.225 | 9.483 |
| tree-sparse-four-threads | 4.356 | 4.350 | 5.548 | 5.538 | 4.482 | 7.986 | — |
| tree-sparse-line-count | 4.401 | 4.433 | 5.765 | 5.684 | 4.492 | 7.874 | — |
| tree-sparse-file-list | 2.190 | 2.222 | 3.450 | 3.362 | 2.255 | 4.057 | — |
| tree-dense-one-thread | 62.540 | 61.924 | 65.809 | 64.008 | 66.705 | 76.671 | 76.833 |
| tree-dense-four-threads | 64.576 | 64.531 | 65.561 | 65.267 | 67.170 | 68.365 | — |
| repo-fn-output | 3.481 | 3.496 | 4.810 | 4.849 | 3.699 | 10.189 | 11.950 |
| repo-fn-file-list | 2.517 | 2.577 | 3.789 | 3.766 | 2.565 | 9.450 | 2.667 |
| repo-fn-line-count | 2.789 | 2.825 | 4.057 | 4.005 | 3.044 | 9.740 | — |
| kujo-source-tree | 3.407 | 3.452 | 4.637 | 4.607 | 3.459 | 8.322 | — |
| tree-compressed-gzip | 2.458 | 2.450 | 3.664 | 3.656 | 3.361 | 16.891 | — |
| tree-compressed-zstd | 2.228 | 2.294 | 3.635 | 3.605 | 2.346 | 23.926 | — |
| fixed-pattern-file-1000 | 1.526 | 1.538 | 2.751 | 2.777 | 4.774 | 7.484 | 1.675 |
| fixed-pattern-file-10000 | 2.825 | 2.849 | 4.099 | 4.067 | 12.740 | 19.497 | 8.307 |
| source-tree-file-list | 2.971 | 2.982 | 4.120 | 4.106 | 3.119 | 3.995 | 3.084 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 91 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-reduce-sparse-file-and-single-input-overhead-001`.

- [Raw standard CI benchmark](evidence/sparse-scan-startup-linux.json)
- [Raw controls and traces](evidence/sparse-scan-startup-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
