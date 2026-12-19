# Dense serial output and large literal reads

[CI run 50172224844](https://github.com/kujolang/kujo/actions/runs/50172224844) compared
optimized `6d64da3ce47c6a0752ee79bbf1c3c68803c1c228` with `06aed8a07a7a8807512012d1d8d196ecf6232259` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 24/26 | 26/26 | 14/17 |
| Restored Kujo rg | 25/26 | 26/26 | 14/17 |
| Prior kujo grep | 7/26 | 21/26 | 10/17 |
| Restored kujo grep | 7/26 | 22/26 | 10/17 |

Kujo rg gained `tree-sparse-one-thread` and lost none against Blood
on this runner. Blood led or tied on `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | Restored Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| tree-dense-one-thread | 70.571 | 70.596 | 73.856 |
| tree-dense-four-threads | 72.472 | 72.341 | 74.090 |
| startup | 1.181 | 1.211 | 1.222 |
| large-literal | 3.585 | 3.543 | 3.630 |
| large-no-match | 3.677 | 3.676 | 3.853 |
| large-regex | 4.177 | 4.105 | 4.333 |
| common-count-lines | 4.213 | 4.156 | 7.814 |
| repo-fn-output | 5.111 | 4.772 | 5.129 |
| repo-fn-file-list | 2.534 | 2.522 | 2.504 |
| tree-compressed-gzip | 2.520 | 2.511 | 3.377 |
| tree-compressed-zstd | 2.216 | 2.197 | 2.290 |
| tree-sparse-one-thread | 9.081 | 9.054 | 9.059 |

## Implementation and scope

The [previous build](literal-probe-windows.md) runs alongside the candidate.
The final build restores the original runtime code, including 256 KiB
bulk reads for files at least 1 MiB long and a 256 KiB regular-file buffer
for numbered output. The source under src is identical to the baseline.
Timing differences in this last comparison show measurement variability.
The new single-thread profiling step runs after all scored comparisons.
It changes neither the corpus nor the scoring.

## Rejected trials

| CI run | Candidate wins | Original wins | Large literal savings against original | Dense serial savings against original |
| --- | --- | --- | --- | --- |
| [384 KiB reads and writes](https://github.com/kujolang/kujo/actions/runs/50161279241) | 24, 24, 23 | 25, 25, 23 | −4.89%, −3.78%, −1.57% | −10.90%, 1.68%, 0.36% |
| [192 KiB reads and original writes](https://github.com/kujolang/kujo/actions/runs/50167266721) | 26, 25, 26 | 26, 26, 26 | −0.02%, 1.89%, 2.15% | −3.50%, −0.06%, −10.27% |

Both experiments started bulk reads at 768 KiB and retained 64 KiB
logical chunks, BOM handling, descriptor checks and live EOF reads.
The first reduced dense positioned reads from 124 to 44 and writes
from 57 to 38. Large literal dropped from 72 to 50 positioned reads,
yet lost every pass to Blood. Prefixed output also lost three times.
The second cut dense reads to 60 and kept 57 writes. It beat Blood
on both targeted workloads in all three passes but trailed the original
build by 2.47%, 2.73% and 2.19% on the geometric mean of wall time
ratios. It raised large literal reads to 94. The paired results favor
keeping the original settings. Fewer calls alone did not predict speed.

## Dense single-thread controls

These unscored replays use the original single-worker arguments. The
profiler compares each tool's sorted records before timing, checks status
and retained file size during timing, then hashes the last retained output
per sink. Discarded output cannot be read back. The parallel profile
remains separate. All times below are medians in milliseconds.

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 66.014 | 17.644 |
| regular | kujo-rg | 66.085 | 17.786 |
| regular | bgrep | 69.281 | 20.716 |
| tmpfs | prior-kujo-rg | 11.346 | 11.156 |
| tmpfs | kujo-rg | 11.216 | 11.046 |
| tmpfs | bgrep | 14.461 | 14.274 |
| discard | prior-kujo-rg | 3.839 | 3.741 |
| discard | kujo-rg | 3.811 | 3.698 |
| discard | bgrep | 6.889 | 6.742 |

With the same serial arguments, Kujo took 66.085 ms to a regular file,
11.216 ms on tmpfs and 3.811 ms to discard. Blood took 69.281, 14.461
and 6.889 ms respectively. These are independent full-command timings.
They show sensitivity to the destination. They do not isolate kernel
time, nor do they replace any scored trial.

Half of Blood's primary dense serial time is 36.928 ms. Even cutting the
entire 3.811 ms discard replay from 70.596 ms would leave 66.785 ms.
That subtraction illustrates scale, not a prediction. The large literal
target was 1.815 ms. An independent dd read of that input took 3.552 ms.
A /usr/bin/true launch took 0.787 ms against a 0.611 ms startup target.
The controls are context, not lower bounds. No overhead was subtracted.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Standalone Kujo rg won 25, 25 and 24 cases against Blood. Dense serial
output and large literal won in every pass. The previous regression did
not reproduce against Blood on this host. That is not evidence of a
production fix. The same runtime source scored 26, 26 and 26 as the
paired baseline in the preceding job. Here the paired build scored
24, 25 and 25. Runner variation matters even when sources are identical.

Geometric mean time savings against Blood were 15.68%, 16.22% and
16.17%. Only the two pattern-file cases cleared half in all three runs.
Repository filename matches lost twice. Sparse single-thread and the
four-worker tree each lost once. All 26 beat pinned ripgrep each time.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.211 | 1.222 | 0.93% | 2.19% | 2.69% | 2.19% |
| large-literal | 3.543 | 3.630 | 2.41% | 2.34% | 1.26% | 2.34% |
| large-no-match | 3.676 | 3.853 | 4.58% | 9.05% | 9.46% | 9.05% |
| large-literals | 3.807 | 3.927 | 3.04% | 4.96% | 8.41% | 4.96% |
| large-regex | 4.105 | 4.333 | 5.27% | 6.04% | 7.62% | 6.04% |
| common-count-lines | 4.156 | 7.814 | 46.82% | 50.57% | 50.21% | 50.21% |
| common-output | 78.496 | 83.274 | 5.74% | 5.66% | 6.58% | 5.74% |
| common-prefixed-output | 157.832 | 166.896 | 5.43% | 3.58% | 4.42% | 4.42% |
| standard-input | 3.751 | 4.164 | 9.91% | 10.80% | 10.92% | 10.80% |
| tree-one-thread | 2.715 | 2.829 | 4.01% | 2.45% | 2.62% | 2.62% |
| tree-four-threads | 2.272 | 2.344 | 3.05% | 0.66% | -1.50% | 0.66% |
| tree-sparse-one-thread | 9.054 | 9.059 | 0.05% | -0.05% | 0.34% | 0.05% |
| tree-sparse-four-threads | 4.460 | 4.577 | 2.57% | 2.64% | 2.18% | 2.57% |
| tree-sparse-line-count | 4.370 | 4.499 | 2.86% | 1.30% | 1.41% | 1.41% |
| tree-sparse-file-list | 2.139 | 2.240 | 4.52% | 4.11% | 2.72% | 4.11% |
| tree-dense-one-thread | 70.596 | 73.856 | 4.41% | 4.39% | 4.11% | 4.39% |
| tree-dense-four-threads | 72.341 | 74.090 | 2.36% | 3.21% | 3.53% | 3.21% |
| repo-fn-output | 4.772 | 5.129 | 6.97% | 4.78% | 1.21% | 4.78% |
| repo-fn-file-list | 2.522 | 2.504 | -0.74% | 0.64% | -0.10% | -0.10% |
| repo-fn-line-count | 2.773 | 3.018 | 8.13% | 8.18% | 8.32% | 8.18% |
| kujo-source-tree | 3.359 | 3.386 | 0.80% | 1.25% | 4.86% | 1.25% |
| tree-compressed-gzip | 2.511 | 3.377 | 25.64% | 26.95% | 25.50% | 25.64% |
| tree-compressed-zstd | 2.197 | 2.290 | 4.07% | 5.50% | 3.63% | 4.07% |
| fixed-pattern-file-1000 | 1.522 | 4.726 | 67.79% | 68.44% | 67.99% | 67.99% |
| fixed-pattern-file-10000 | 2.843 | 12.478 | 77.21% | 78.12% | 77.58% | 77.58% |
| source-tree-file-list | 2.916 | 3.123 | 6.62% | 4.64% | 8.06% | 6.62% |

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-four-threads. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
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
| startup | 1.211 | 1.222 | 0.93% | 1.01× | -2.51% | 0.958–1.044 |
| large-literal | 3.543 | 3.630 | 2.41% | 1.02× | 1.17% | 0.973–1.010 |
| large-no-match | 3.676 | 3.853 | 4.58% | 1.05× | 0.04% | 0.946–1.014 |
| large-literals | 3.807 | 3.927 | 3.04% | 1.03× | 1.09% | 0.948–1.031 |
| large-regex | 4.105 | 4.333 | 5.27% | 1.06× | 1.74% | 0.955–1.006 |
| common-count-lines | 4.156 | 7.814 | 46.82% | 1.88× | 1.36% | 0.943–1.070 |
| common-output | 78.496 | 83.274 | 5.74% | 1.06× | -0.68% | 0.997–1.013 |
| common-prefixed-output | 157.832 | 166.896 | 5.43% | 1.06× | -0.72% | 0.991–1.024 |
| standard-input | 3.751 | 4.164 | 9.91% | 1.11× | 1.47% | 0.940–1.000 |
| tree-one-thread | 2.715 | 2.829 | 4.01% | 1.04× | 1.95% | 0.964–1.014 |
| tree-four-threads | 2.272 | 2.344 | 3.05% | 1.03× | 1.00% | 0.963–1.005 |
| tree-sparse-one-thread | 9.054 | 9.059 | 0.05% | 1.00× | 0.30% | 0.988–1.012 |
| tree-sparse-four-threads | 4.460 | 4.577 | 2.57% | 1.03× | 0.32% | 0.974–1.015 |
| tree-sparse-line-count | 4.370 | 4.499 | 2.86% | 1.03× | -1.01% | 0.984–1.017 |
| tree-sparse-file-list | 2.139 | 2.240 | 4.52% | 1.05× | 0.42% | 0.978–1.007 |
| tree-dense-one-thread | 70.596 | 73.856 | 4.41% | 1.05× | -0.04% | 0.994–1.007 |
| tree-dense-four-threads | 72.341 | 74.090 | 2.36% | 1.02× | 0.18% | 0.992–1.008 |
| repo-fn-output | 4.772 | 5.129 | 6.97% | 1.07× | 6.63% | 0.859–1.062 |
| repo-fn-file-list | 2.522 | 2.504 | -0.74% | 0.99× | 0.47% | 0.981–1.015 |
| repo-fn-line-count | 2.773 | 3.018 | 8.13% | 1.09× | 0.89% | 0.982–1.013 |
| kujo-source-tree | 3.359 | 3.386 | 0.80% | 1.01× | -1.02% | 0.983–1.036 |
| tree-compressed-gzip | 2.511 | 3.377 | 25.64% | 1.34× | 0.37% | 0.944–1.018 |
| tree-compressed-zstd | 2.197 | 2.290 | 4.07% | 1.04× | 0.88% | 0.954–1.060 |
| fixed-pattern-file-1000 | 1.522 | 4.726 | 67.79% | 3.11× | -1.86% | 0.984–1.039 |
| fixed-pattern-file-10000 | 2.843 | 12.478 | 77.21% | 4.39× | -0.16% | 0.971–1.037 |
| source-tree-file-list | 2.916 | 3.123 | 6.62% | 1.07× | 1.01% | 0.977–0.997 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.854 | 2.630 | 2.724 | 0.907–0.930 |
| tree-sparse-one-thread | 10.681 | 9.695 | 9.440 | 0.882–0.954 |
| tree-sparse-four-threads | 4.819 | 4.385 | 4.586 | 0.898–0.944 |
| tree-sparse-line-count | 4.869 | 4.503 | 4.643 | 0.909–0.940 |
| kujo-source-tree | 3.938 | 3.781 | 3.823 | 0.931–1.016 |
| source-tree-file-list | 3.392 | 3.144 | 3.370 | 0.897–0.965 |
| tree-dense-four-threads | 72.419 | 72.236 | 74.446 | 0.991–1.003 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 148.223 | 38.095 |
| regular | kujo-rg | 148.055 | 38.100 |
| regular | bgrep | 155.545 | 45.448 |
| tmpfs | prior-kujo-rg | 24.177 | 23.944 |
| tmpfs | kujo-rg | 24.104 | 23.866 |
| tmpfs | bgrep | 31.469 | 31.243 |
| discard | prior-kujo-rg | 7.722 | 7.592 |
| discard | kujo-rg | 7.629 | 7.528 |
| discard | bgrep | 15.079 | 14.953 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Restored Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 4.072 | 4.056 | 4.081 |
| large-no-match | 3.860 | 3.791 | 4.080 |
| large-regex | 4.381 | 4.233 | 4.464 |
| common-prefixed-output | 37.922 | 37.838 | 45.659 |
| tree-one-thread | 2.341 | 2.338 | 2.389 |
| tree-four-threads | 3.676 | 3.727 | 3.532 |
| tree-sparse-one-thread | 9.301 | 9.351 | 9.388 |
| tree-sparse-four-threads | 12.363 | 12.372 | 12.387 |
| tree-sparse-line-count | 12.933 | 13.046 | 12.909 |
| tree-dense-one-thread | 17.529 | 17.512 | 20.733 |
| tree-dense-four-threads | 25.311 | 25.199 | 20.863 |
| repo-fn-output | 6.870 | 6.877 | 6.718 |
| repo-fn-file-list | 4.237 | 4.185 | 3.958 |
| kujo-source-tree | 3.322 | 3.342 | 3.450 |
| tree-compressed-gzip | 4.622 | 4.619 | 3.107 |
| tree-compressed-zstd | 3.406 | 3.364 | 2.048 |
| source-tree-file-list | 2.985 | 3.018 | 3.235 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Restored Kujo rg | Prior kujo grep | Restored kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.181 | 1.211 | 2.302 | 2.342 | 1.222 | 2.180 | 0.833 |
| large-literal | 3.585 | 3.543 | 4.952 | 4.932 | 3.630 | 4.900 | 5.534 |
| large-no-match | 3.677 | 3.676 | 5.048 | 5.006 | 3.853 | 5.022 | 7.459 |
| large-literals | 3.849 | 3.807 | 5.289 | 5.391 | 3.927 | 5.825 | 8.568 |
| large-regex | 4.177 | 4.105 | 5.576 | 5.629 | 4.333 | 5.241 | 3.505 |
| common-count-lines | 4.213 | 4.156 | 5.493 | 5.561 | 7.814 | 16.483 | 9.566 |
| common-output | 77.969 | 78.496 | 79.739 | 79.080 | 83.274 | 99.042 | 91.588 |
| common-prefixed-output | 156.696 | 157.832 | 157.954 | 159.051 | 166.896 | 198.869 | 191.070 |
| standard-input | 3.807 | 3.751 | 5.193 | 5.281 | 4.164 | 5.418 | 5.671 |
| tree-one-thread | 2.769 | 2.715 | 4.044 | 4.079 | 2.829 | 5.773 | 2.455 |
| tree-four-threads | 2.295 | 2.272 | 3.532 | 3.575 | 2.344 | 6.204 | — |
| tree-sparse-one-thread | 9.081 | 9.054 | 10.377 | 10.332 | 9.059 | 12.050 | 9.309 |
| tree-sparse-four-threads | 4.474 | 4.460 | 5.752 | 5.720 | 4.577 | 8.069 | — |
| tree-sparse-line-count | 4.327 | 4.370 | 5.601 | 5.562 | 4.499 | 7.311 | — |
| tree-sparse-file-list | 2.148 | 2.139 | 3.249 | 3.281 | 2.240 | 3.929 | — |
| tree-dense-one-thread | 70.571 | 70.596 | 72.048 | 72.318 | 73.856 | 86.518 | 84.706 |
| tree-dense-four-threads | 72.472 | 72.341 | 73.059 | 73.432 | 74.090 | 76.688 | — |
| repo-fn-output | 5.111 | 4.772 | 6.254 | 6.217 | 5.129 | 11.405 | 13.504 |
| repo-fn-file-list | 2.534 | 2.522 | 3.670 | 3.711 | 2.504 | 9.366 | 2.636 |
| repo-fn-line-count | 2.797 | 2.773 | 4.007 | 4.015 | 3.018 | 9.768 | — |
| kujo-source-tree | 3.325 | 3.359 | 4.535 | 4.601 | 3.386 | 8.292 | — |
| tree-compressed-gzip | 2.520 | 2.511 | 3.710 | 3.729 | 3.377 | 17.022 | — |
| tree-compressed-zstd | 2.216 | 2.197 | 3.501 | 3.465 | 2.290 | 22.807 | — |
| fixed-pattern-file-1000 | 1.494 | 1.522 | 2.688 | 2.682 | 4.726 | 7.378 | 1.658 |
| fixed-pattern-file-10000 | 2.839 | 2.843 | 4.184 | 4.130 | 12.478 | 19.485 | 8.321 |
| source-tree-file-list | 2.946 | 2.916 | 4.152 | 4.177 | 3.123 | 3.986 | 3.080 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 92 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-reduce-serial-numbered-output-and-large-literal-i-o-cost-001`.

- [Raw standard CI benchmark](evidence/serial-transfer-windows-linux.json)
- [Raw controls and traces](evidence/serial-transfer-windows-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
