# Literal listing probes and four-window reads

[CI run 50152359326](https://github.com/kujolang/kujo/actions/runs/50152359326) compared
optimized `9d1644a0aca4cda9dacccdbbafff9bb2364cb548` with `523fde93fd951a888fc274e9a89fceab6acc6bda` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 13/17 |
| New Kujo rg | 25/26 | 26/26 | 13/17 |
| Prior kujo grep | 6/26 | 24/26 | 10/17 |
| New kujo grep | 6/26 | 25/26 | 10/17 |

Kujo rg gained none and lost `tree-dense-one-thread` against Blood
on this runner. Blood led or tied on `tree-dense-one-thread`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| startup | 0.450 | 0.469 | 0.488 |
| large-literal | 1.814 | 1.730 | 1.870 |
| large-no-match | 1.575 | 1.436 | 1.787 |
| large-regex | 2.012 | 1.920 | 2.193 |
| common-count-lines | 1.949 | 1.880 | 5.313 |
| repo-fn-output | 1.995 | 1.982 | 2.177 |
| repo-fn-file-list | 1.386 | 1.395 | 1.521 |
| tree-compressed-gzip | 1.539 | 1.413 | 2.193 |
| tree-compressed-zstd | 1.206 | 1.235 | 1.318 |
| tree-sparse-one-thread | 2.412 | 2.427 | 2.748 |

## Implementation and scope

The [previous build](sparse-scan-startup.md) runs alongside this revision.
The Unix reader reserves four logical windows for bulk input, down from
five. This saves 64 KiB of scan capacity per active bulk reader, with a
tradeoff of more positioned reads. The 64 KiB logical window, initial
BOM probe, partial-window rereads and live EOF checks are unchanged.

Literal file selection now reuses the count scanner's combined NUL and
first-byte probe. The existing AVX2 implementation applies to windows
of at least 4096 bytes on supported CPUs. Short chunks use memchr2.
The scanner checks pending overlap and unfinished records first. Small
sparse files still pay the same open, validation and read costs. The new
tests cover split matches, binary data and EOF around the probe threshold.

Short byte glob automata now check the last byte against the final
transition mask for literal, single-byte wildcard and class endings.
A candidate that fails this necessary condition cannot match. Patterns
ending in a star or recursive segment retain full evaluation. Tests
compare the result and precedence with individually compiled regexes.

## Earlier trials

| CI comparison | Prior wins | Candidate wins | Decision |
| --- | --- | --- | --- |
| [Separate initial probe](https://github.com/kujolang/kujo/actions/runs/50132937244) | 24, 25, 24 | 26, 25, 25 | Retest. Only repository listing lost, twice. |
| [Buffered ignore lines](https://github.com/kujolang/kujo/actions/runs/50140138414) | 24, 23, 25 | 21, 23, 24 | Reverted. No consistent listing improvement against the paired baseline. |
| [Identical first-trial tree on a fresh runner](https://github.com/kujolang/kujo/actions/runs/50146238464) | 24, 26, 26 | 23, 24, 24 | Removed the extra candidate handoff. Repository listing took 2.49%, 3.41% and 0.90% longer than the paired baseline. |

These experiments do not isolate the cost of any one instruction.
In particular, the separated scanner stopped using the combined probe
after the first candidate. The final scanner can use it again whenever
no overlap or unfinished match is pending.

The review covered search I/O, memory, cancellation and compatibility.
No new unsafe operations, dependencies, concurrency model, CLI flags,
agent behavior, telemetry or public API changes. File validation remains
mandatory. Neither the workloads nor the benchmark timing changed.

## Unscored controls

The primary startup target at half Blood's time was 0.244 ms.
Launching /usr/bin/true took 0.421 ms. The Kujo rg and Blood version
probes took 0.618 and 0.754 ms. A dd read of the large input took
2.116 ms, and copying the captured prefixed output to a regular file
took 100.514 ms. These independent controls provide context only.
They are neither lower bounds nor deductions from elapsed time.

The separate dense four-worker replay took 55.51 ms to a regular file
versus 5.38 ms on tmpfs and 1.76 ms to discard. Dense single-thread
output lost in each scored pass and took 4.42%, 8.44% and 5.79% longer
than the paired build. The single-thread result is a regression on this
runner. The four-worker sink comparison cannot establish its cause.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Kujo rg won 25, 25 and 24 cases against Blood. The paired build won
26, 26 and 25. The new build saved 21.13%, 19.62% and 20.27% by
geometric mean against Blood and 1.40%, 0.84% and 0.92% against the
paired build. It improved aggregate time ratios while losing wins.
Only three cases consistently saved half. All 26 beat upstream ripgrep
in all three passes.

Repository listing and sparse serial search beat Blood in every pass.
Relative to prior Kujo, repository listing saved -0.65%, 0.22% and
2.32%, and sparse serial search saved -0.63%, -0.10% and -0.06%.
Neither is a demonstrated consistent improvement. Large literal saved
4.65%, 2.97% and 7.52% against prior Kujo, but lost to Blood by 1.83%
in the last pass. The primary bootstrap intervals for all three include
equal performance. These results do not establish cross-runner parity.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.469 | 0.488 | 3.79% | 5.64% | 3.83% | 3.83% |
| large-literal | 1.730 | 1.870 | 7.50% | 5.32% | -1.83% | 5.32% |
| large-no-match | 1.436 | 1.787 | 19.62% | 12.71% | 20.17% | 19.62% |
| large-literals | 1.905 | 2.186 | 12.86% | 9.18% | 9.93% | 9.93% |
| large-regex | 1.920 | 2.193 | 12.44% | 18.32% | 11.96% | 12.44% |
| common-count-lines | 1.880 | 5.313 | 64.61% | 59.83% | 60.46% | 60.46% |
| common-output | 65.933 | 69.943 | 5.73% | 5.14% | 5.28% | 5.28% |
| common-prefixed-output | 129.607 | 136.664 | 5.16% | 5.45% | 7.06% | 5.45% |
| standard-input | 1.649 | 1.973 | 16.42% | 8.00% | 20.68% | 16.42% |
| tree-one-thread | 1.036 | 1.116 | 7.18% | 8.85% | 7.38% | 7.38% |
| tree-four-threads | 1.074 | 1.139 | 5.77% | 9.26% | 5.77% | 5.77% |
| tree-sparse-one-thread | 2.427 | 2.748 | 11.68% | 10.54% | 11.38% | 11.38% |
| tree-sparse-four-threads | 1.590 | 1.798 | 11.59% | 9.65% | 11.49% | 11.49% |
| tree-sparse-line-count | 1.709 | 2.006 | 14.82% | 9.94% | 10.94% | 10.94% |
| tree-sparse-file-list | 1.120 | 1.231 | 9.04% | 5.15% | 3.67% | 5.15% |
| tree-dense-one-thread | 58.458 | 57.468 | -1.72% | -3.61% | -0.71% | -1.72% |
| tree-dense-four-threads | 58.343 | 59.437 | 1.84% | 4.47% | 4.84% | 4.47% |
| repo-fn-output | 1.982 | 2.177 | 8.98% | 9.32% | 10.22% | 9.32% |
| repo-fn-file-list | 1.395 | 1.521 | 8.27% | 4.36% | 6.10% | 6.10% |
| repo-fn-line-count | 1.628 | 1.853 | 12.16% | 12.17% | 14.97% | 12.17% |
| kujo-source-tree | 1.691 | 1.925 | 12.18% | 5.77% | 6.02% | 6.02% |
| tree-compressed-gzip | 1.413 | 2.193 | 35.56% | 33.35% | 34.12% | 34.12% |
| tree-compressed-zstd | 1.235 | 1.318 | 6.25% | 9.03% | 6.72% | 6.72% |
| fixed-pattern-file-1000 | 0.840 | 2.536 | 66.89% | 66.45% | 66.30% | 66.45% |
| fixed-pattern-file-10000 | 1.574 | 6.658 | 76.36% | 75.91% | 76.85% | 76.36% |
| source-tree-file-list | 1.245 | 1.386 | 10.17% | 10.44% | 11.06% | 10.44% |

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-four-threads. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 59 / 5 | 72 / 5 | 4 / 70 |
| large-no-match | 59 / 5 | 72 / 5 | 4 / 70 |
| large-regex | 59 / 11 | 72 / 11 | 4 / 70 |
| repo-fn-output | 390 / 17 | 390 / 17 | 4 / 205 |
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
| startup | 0.469 | 0.488 | 3.79% | 1.04× | -4.37% | 0.958–1.091 |
| large-literal | 1.730 | 1.870 | 7.50% | 1.08× | 4.65% | 0.884–1.036 |
| large-no-match | 1.436 | 1.787 | 19.62% | 1.24× | 8.82% | 0.899–0.976 |
| large-literals | 1.905 | 2.186 | 12.86% | 1.15× | 4.54% | 0.905–1.004 |
| large-regex | 1.920 | 2.193 | 12.44% | 1.14× | 4.56% | 0.893–0.976 |
| common-count-lines | 1.880 | 5.313 | 64.61% | 2.83× | 3.52% | 0.913–1.088 |
| common-output | 65.933 | 69.943 | 5.73% | 1.06× | 0.29% | 0.976–1.033 |
| common-prefixed-output | 129.607 | 136.664 | 5.16% | 1.05× | -0.04% | 0.998–1.022 |
| standard-input | 1.649 | 1.973 | 16.42% | 1.20× | 1.96% | 0.930–1.060 |
| tree-one-thread | 1.036 | 1.116 | 7.18% | 1.08× | 0.36% | 0.972–1.021 |
| tree-four-threads | 1.074 | 1.139 | 5.77% | 1.06× | 0.89% | 0.959–1.027 |
| tree-sparse-one-thread | 2.427 | 2.748 | 11.68% | 1.13× | -0.63% | 0.969–1.028 |
| tree-sparse-four-threads | 1.590 | 1.798 | 11.59% | 1.13× | -0.95% | 0.989–1.030 |
| tree-sparse-line-count | 1.709 | 2.006 | 14.82% | 1.17× | 1.06% | 0.925–1.021 |
| tree-sparse-file-list | 1.120 | 1.231 | 9.04% | 1.10× | 2.58% | 0.928–1.008 |
| tree-dense-one-thread | 58.458 | 57.468 | -1.72% | 0.98× | -4.42% | 1.025–1.071 |
| tree-dense-four-threads | 58.343 | 59.437 | 1.84% | 1.02× | 0.79% | 0.960–1.007 |
| repo-fn-output | 1.982 | 2.177 | 8.98% | 1.10× | 0.67% | 0.937–1.015 |
| repo-fn-file-list | 1.395 | 1.521 | 8.27% | 1.09× | -0.65% | 0.915–1.074 |
| repo-fn-line-count | 1.628 | 1.853 | 12.16% | 1.14× | 2.70% | 0.898–1.219 |
| kujo-source-tree | 1.691 | 1.925 | 12.18% | 1.14× | 6.08% | 0.886–1.006 |
| tree-compressed-gzip | 1.413 | 2.193 | 35.56% | 1.55× | 8.16% | 0.843–0.960 |
| tree-compressed-zstd | 1.235 | 1.318 | 6.25% | 1.07× | -2.43% | 0.957–1.050 |
| fixed-pattern-file-1000 | 0.840 | 2.536 | 66.89% | 3.02× | -0.90% | 0.940–1.104 |
| fixed-pattern-file-10000 | 1.574 | 6.658 | 76.36% | 4.23× | -1.63% | 0.958–1.076 |
| source-tree-file-list | 1.245 | 1.386 | 10.17% | 1.11× | -0.65% | 0.961–1.047 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.057 | 0.981 | 1.084 | 0.899–0.959 |
| tree-sparse-one-thread | 2.792 | 2.381 | 2.703 | 0.836–0.895 |
| tree-sparse-four-threads | 1.729 | 1.563 | 1.839 | 0.885–0.927 |
| tree-sparse-line-count | 1.609 | 1.490 | 1.688 | 0.895–0.955 |
| kujo-source-tree | 1.636 | 1.531 | 1.682 | 0.901–0.978 |
| source-tree-file-list | 1.509 | 1.408 | 1.753 | 0.900–1.007 |
| tree-dense-four-threads | 56.046 | 57.025 | 59.566 | 0.930–1.105 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 119.683 | 17.560 |
| regular | kujo-rg | 119.460 | 17.735 |
| regular | bgrep | 127.863 | 22.992 |
| tmpfs | prior-kujo-rg | 11.218 | 11.137 |
| tmpfs | kujo-rg | 11.167 | 11.040 |
| tmpfs | bgrep | 16.533 | 16.457 |
| discard | prior-kujo-rg | 4.911 | 4.876 |
| discard | kujo-rg | 4.864 | 4.828 |
| discard | bgrep | 10.198 | 10.128 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.902 | 1.840 | 2.125 |
| large-no-match | 2.212 | 2.134 | 2.540 |
| large-regex | 2.668 | 2.598 | 2.937 |
| common-prefixed-output | 18.052 | 17.777 | 22.862 |
| tree-one-thread | 0.852 | 0.840 | 0.904 |
| tree-four-threads | 1.489 | 1.520 | 1.546 |
| tree-sparse-one-thread | 2.292 | 2.302 | 2.550 |
| tree-sparse-four-threads | 3.602 | 3.600 | 4.061 |
| tree-sparse-line-count | 3.811 | 3.728 | 4.303 |
| tree-dense-one-thread | 7.520 | 7.456 | 9.781 |
| tree-dense-four-threads | 11.798 | 11.436 | 9.985 |
| repo-fn-output | 2.996 | 2.994 | 2.992 |
| repo-fn-file-list | 1.802 | 1.783 | 1.761 |
| kujo-source-tree | 1.300 | 1.323 | 1.352 |
| tree-compressed-gzip | 2.349 | 2.363 | 1.701 |
| tree-compressed-zstd | 1.595 | 1.597 | 0.938 |
| source-tree-file-list | 1.081 | 1.089 | 1.225 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.450 | 0.469 | 0.871 | 0.850 | 0.488 | 1.044 | 0.335 |
| large-literal | 1.814 | 1.730 | 2.539 | 2.527 | 1.870 | 2.654 | 3.470 |
| large-no-match | 1.575 | 1.436 | 2.294 | 2.256 | 1.787 | 2.506 | 4.925 |
| large-literals | 1.996 | 1.905 | 2.668 | 2.725 | 2.186 | 3.348 | 4.787 |
| large-regex | 2.012 | 1.920 | 2.865 | 2.842 | 2.193 | 2.735 | 1.692 |
| common-count-lines | 1.949 | 1.880 | 2.685 | 2.667 | 5.313 | 10.812 | 6.202 |
| common-output | 66.127 | 65.933 | 66.728 | 63.985 | 69.943 | 79.405 | 73.385 |
| common-prefixed-output | 129.559 | 129.607 | 129.623 | 129.605 | 136.664 | 159.531 | 149.443 |
| standard-input | 1.682 | 1.649 | 2.414 | 2.487 | 1.973 | 2.870 | 3.484 |
| tree-one-thread | 1.040 | 1.036 | 1.510 | 1.532 | 1.116 | 2.072 | 0.930 |
| tree-four-threads | 1.083 | 1.074 | 1.648 | 1.643 | 1.139 | 2.680 | — |
| tree-sparse-one-thread | 2.412 | 2.427 | 3.047 | 3.054 | 2.748 | 3.543 | 2.438 |
| tree-sparse-four-threads | 1.575 | 1.590 | 2.173 | 2.186 | 1.798 | 4.539 | — |
| tree-sparse-line-count | 1.727 | 1.709 | 2.450 | 2.435 | 2.006 | 4.463 | — |
| tree-sparse-file-list | 1.149 | 1.120 | 1.739 | 1.748 | 1.231 | 2.701 | — |
| tree-dense-one-thread | 55.984 | 58.458 | 57.735 | 60.206 | 57.468 | 67.112 | 66.871 |
| tree-dense-four-threads | 58.806 | 58.343 | 58.962 | 59.075 | 59.437 | 61.431 | — |
| repo-fn-output | 1.995 | 1.982 | 2.726 | 2.838 | 2.177 | 6.881 | 8.873 |
| repo-fn-file-list | 1.386 | 1.395 | 2.217 | 2.268 | 1.521 | 6.392 | 1.260 |
| repo-fn-line-count | 1.673 | 1.628 | 2.523 | 2.532 | 1.853 | 7.663 | — |
| kujo-source-tree | 1.800 | 1.691 | 2.534 | 2.624 | 1.925 | 5.342 | — |
| tree-compressed-gzip | 1.539 | 1.413 | 2.204 | 2.349 | 2.193 | 9.529 | — |
| tree-compressed-zstd | 1.206 | 1.235 | 1.882 | 1.974 | 1.318 | 11.297 | — |
| fixed-pattern-file-1000 | 0.832 | 0.840 | 1.499 | 1.536 | 2.536 | 4.519 | 0.916 |
| fixed-pattern-file-10000 | 1.549 | 1.574 | 2.338 | 2.270 | 6.658 | 11.635 | 4.522 |
| source-tree-file-list | 1.237 | 1.245 | 1.787 | 1.739 | 1.386 | 1.756 | 1.425 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 356 local globset library tests passed. All 92 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-optimize-sparse-literal-probes-and-listing-overhead-001`.

- [Raw standard CI benchmark](evidence/literal-probe-windows-linux.json)
- [Raw controls and traces](evidence/literal-probe-windows-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
