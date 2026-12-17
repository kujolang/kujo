# Retained search changes and repeatability

[CI run 49981846769](https://github.com/kujolang/kujo/actions/runs/49981846769) compared
optimized `99f23b8f282231914c27bb0959c27bfbb433c000` with `fce4e84394b2b396097b2016e4797df70039dd5b` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 13/17 |
| New Kujo rg | 25/26 | 26/26 | 12/17 |
| Prior kujo grep | 8/26 | 25/26 | 10/17 |
| New kujo grep | 8/26 | 25/26 | 10/17 |

Kujo rg gained none and lost `repo-fn-file-list` against Blood
on this runner. Blood led or tied on `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.546 | 1.526 | 1.596 |
| large-no-match | 1.370 | 1.403 | 1.625 |
| large-regex | 1.916 | 1.832 | 2.045 |
| common-count-lines | 1.757 | 1.709 | 5.076 |
| repo-fn-output | 1.822 | 1.845 | 1.915 |
| repo-fn-file-list | 1.206 | 1.245 | 1.221 |
| tree-compressed-zstd | 1.153 | 1.169 | 1.213 |
| tree-four-threads | 0.984 | 0.977 | 1.033 |

## Changes under test

The [worker notification experiment](worker-notifications.md) reduced
futex calls but hurt elapsed time. The [numbered run and ignore
trial](numbered-groups.md) also failed to improve overall performance.
Both production changes were removed. Their tests remain, including
exact sibling selection, cancellation, non-dot rule files and digit carries.

The retained production change is [bounded frame sizing](zstd-frame-sizing.md).
Two isolated trials reduced fresh-buffer decode time by 35–36% for a
known-size 98,296-byte frame. Warm buffers had mixed results. The CI
compression fixture is streamed and does not establish that isolated
speedup. The general search engine, safety checks and benchmark
workloads are unchanged. Non-search APIs, model calls and network
behavior were outside this focused audit.

The same production code previously scored 24/26 in the primary suite
and 26/26 as the default side of a separate control. A control win is
not credited to a primary run. The target of halving elapsed time is
applied to each workload separately. See the raw measurements below
for process CPU time, resident memory and the output-sink controls.
Run the linked workflow on the tested revision to reproduce these checks.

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

The primary run won 25/26 against Blood versus 26 for the prior build.
Repository match listing took 1.245 ms versus 1.221 ms for Blood.
Both the current and prior code use the same listing implementation.
The current binary also won 26/26 against Blood in a separate control
with default settings. This variation does not establish consistent
wins. Three primary scores saved at least half the time. The geometric
mean Kujo/Blood time ratio was 0.807. Dense prefix output took 120.224
ms in the regular-file replay versus 10.214 ms on tmpfs. This difference
includes the output destination and is not a measure of formatter cost
alone. The primary workload retains its original regular-file destination.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.471 | 0.498 | 5.33% | 1.06× | 0.61% | 0.919–1.057 |
| large-literal | 1.526 | 1.596 | 4.36% | 1.05× | 1.29% | 0.960–1.045 |
| large-no-match | 1.403 | 1.625 | 13.64% | 1.16× | -2.42% | 0.990–1.071 |
| large-literals | 1.753 | 1.877 | 6.61% | 1.07× | 2.78% | 0.547–1.059 |
| large-regex | 1.832 | 2.045 | 10.45% | 1.12× | 4.41% | 0.917–0.990 |
| common-count-lines | 1.709 | 5.076 | 66.32% | 2.97× | 2.69% | 0.949–1.017 |
| common-output | 62.407 | 66.359 | 5.96% | 1.06× | -3.42% | 0.995–1.089 |
| common-prefixed-output | 130.130 | 136.737 | 4.83% | 1.05× | -0.03% | 0.930–1.073 |
| standard-input | 1.485 | 1.773 | 16.29% | 1.19× | -1.45% | 0.958–1.048 |
| tree-one-thread | 0.988 | 1.091 | 9.44% | 1.10× | 4.72% | 0.900–1.038 |
| tree-four-threads | 0.977 | 1.033 | 5.46% | 1.06× | 0.75% | 0.968–1.015 |
| tree-sparse-one-thread | 2.397 | 2.636 | 9.07% | 1.10× | -1.73% | 1.005–1.038 |
| tree-sparse-four-threads | 1.551 | 1.734 | 10.51% | 1.12× | -1.40% | 0.994–1.042 |
| tree-sparse-line-count | 1.563 | 1.731 | 9.71% | 1.11× | -0.92% | 0.987–1.041 |
| tree-sparse-file-list | 1.060 | 1.101 | 3.69% | 1.04× | 0.00% | 0.958–1.028 |
| tree-dense-one-thread | 57.662 | 61.132 | 5.68% | 1.06× | -7.58% | 0.930–1.164 |
| tree-dense-four-threads | 56.115 | 60.735 | 7.61% | 1.08× | 0.10% | 0.936–1.080 |
| repo-fn-output | 1.845 | 1.915 | 3.66% | 1.04× | -1.27% | 0.952–1.063 |
| repo-fn-file-list | 1.245 | 1.221 | -1.96% | 0.98× | -3.27% | 0.999–1.042 |
| repo-fn-line-count | 1.419 | 1.530 | 7.25% | 1.08× | 1.57% | 0.459–1.027 |
| kujo-source-tree | 1.445 | 1.522 | 5.03% | 1.05× | 2.17% | 0.908–1.009 |
| tree-compressed-gzip | 1.426 | 1.992 | 28.44% | 1.40× | 0.22% | 0.980–1.030 |
| tree-compressed-zstd | 1.169 | 1.213 | 3.64% | 1.04× | -1.41% | 0.961–1.079 |
| fixed-pattern-file-1000 | 0.754 | 2.207 | 65.84% | 2.93× | -1.60% | 0.968–1.071 |
| fixed-pattern-file-10000 | 1.533 | 6.356 | 75.87% | 4.14× | 0.50% | 0.963–1.066 |
| source-tree-file-list | 1.205 | 1.367 | 11.82% | 1.13× | -0.77% | 0.973–1.040 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.014 | 0.952 | 1.031 | 0.893–0.960 |
| tree-sparse-one-thread | 2.714 | 2.309 | 2.618 | 0.820–0.862 |
| tree-sparse-four-threads | 1.572 | 1.453 | 1.619 | 0.868–0.943 |
| tree-sparse-line-count | 1.596 | 1.449 | 1.634 | 0.895–0.925 |
| kujo-source-tree | 1.428 | 1.401 | 1.454 | 0.942–0.992 |
| source-tree-file-list | 1.206 | 1.121 | 1.298 | 0.917–0.965 |
| tree-dense-four-threads | 56.093 | 56.512 | 60.671 | 0.949–1.050 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 120.263 | 15.478 |
| regular | kujo-rg | 120.224 | 15.592 |
| regular | bgrep | 126.002 | 19.947 |
| tmpfs | prior-kujo-rg | 10.214 | 10.162 |
| tmpfs | kujo-rg | 10.245 | 10.172 |
| tmpfs | bgrep | 15.096 | 14.997 |
| discard | prior-kujo-rg | 4.285 | 4.256 |
| discard | kujo-rg | 4.329 | 4.296 |
| discard | bgrep | 9.284 | 9.214 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.667 | 1.682 | 1.685 |
| large-no-match | 1.654 | 1.633 | 1.936 |
| large-regex | 1.907 | 1.941 | 2.143 |
| common-prefixed-output | 17.179 | 16.249 | 21.681 |
| tree-one-thread | 0.782 | 0.786 | 0.866 |
| tree-four-threads | 1.395 | 1.392 | 1.431 |
| tree-sparse-one-thread | 2.092 | 2.127 | 2.372 |
| tree-sparse-four-threads | 3.376 | 3.397 | 3.802 |
| tree-sparse-line-count | 3.446 | 3.447 | 3.895 |
| tree-dense-one-thread | 6.644 | 6.696 | 8.772 |
| tree-dense-four-threads | 10.809 | 10.796 | 9.350 |
| repo-fn-output | 2.946 | 2.981 | 2.944 |
| repo-fn-file-list | 1.720 | 1.700 | 1.709 |
| kujo-source-tree | 1.190 | 1.179 | 1.234 |
| tree-compressed-zstd | 1.552 | 1.511 | 0.918 |
| source-tree-file-list | 1.031 | 1.044 | 1.186 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.474 | 0.471 | 0.892 | 0.864 | 0.498 | 1.036 | 0.342 |
| large-literal | 1.546 | 1.526 | 2.352 | 2.337 | 1.596 | 2.454 | 3.382 |
| large-no-match | 1.370 | 1.403 | 2.133 | 2.112 | 1.625 | 2.216 | 4.763 |
| large-literals | 1.803 | 1.753 | 2.628 | 2.588 | 1.877 | 3.199 | 4.661 |
| large-regex | 1.916 | 1.832 | 2.744 | 2.647 | 2.045 | 2.576 | 1.570 |
| common-count-lines | 1.757 | 1.709 | 2.453 | 2.493 | 5.076 | 10.972 | 6.230 |
| common-output | 60.344 | 62.407 | 61.793 | 62.960 | 66.359 | 78.227 | 70.789 |
| common-prefixed-output | 130.090 | 130.130 | 135.330 | 130.104 | 136.737 | 157.651 | 150.412 |
| standard-input | 1.463 | 1.485 | 2.258 | 2.286 | 1.773 | 2.547 | 3.306 |
| tree-one-thread | 1.037 | 0.988 | 1.522 | 1.481 | 1.091 | 2.049 | 0.931 |
| tree-four-threads | 0.984 | 0.977 | 1.413 | 1.408 | 1.033 | 2.468 | — |
| tree-sparse-one-thread | 2.356 | 2.397 | 2.760 | 2.801 | 2.636 | 3.337 | 2.393 |
| tree-sparse-four-threads | 1.530 | 1.551 | 2.034 | 1.988 | 1.734 | 4.353 | — |
| tree-sparse-line-count | 1.549 | 1.563 | 2.001 | 1.986 | 1.731 | 4.451 | — |
| tree-sparse-file-list | 1.060 | 1.060 | 1.495 | 1.488 | 1.101 | 2.537 | — |
| tree-dense-one-thread | 53.601 | 57.662 | 52.887 | 54.442 | 61.132 | 67.086 | 63.487 |
| tree-dense-four-threads | 56.171 | 56.115 | 56.630 | 59.108 | 60.735 | 60.696 | — |
| repo-fn-output | 1.822 | 1.845 | 2.458 | 2.455 | 1.915 | 6.478 | 9.111 |
| repo-fn-file-list | 1.206 | 1.245 | 1.805 | 1.783 | 1.221 | 6.227 | 1.163 |
| repo-fn-line-count | 1.442 | 1.419 | 2.003 | 2.024 | 1.530 | 6.231 | — |
| kujo-source-tree | 1.477 | 1.445 | 1.914 | 1.919 | 1.522 | 4.483 | — |
| tree-compressed-gzip | 1.429 | 1.426 | 1.964 | 1.956 | 1.992 | 8.868 | — |
| tree-compressed-zstd | 1.153 | 1.169 | 1.751 | 1.749 | 1.213 | 10.879 | — |
| fixed-pattern-file-1000 | 0.742 | 0.754 | 1.194 | 1.223 | 2.207 | 4.044 | 0.851 |
| fixed-pattern-file-10000 | 1.541 | 1.533 | 2.028 | 2.024 | 6.356 | 11.431 | 4.452 |
| source-tree-file-list | 1.196 | 1.205 | 1.652 | 1.652 | 1.367 | 1.697 | 1.389 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 85 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-verify-retained-bounded-decoder-and-search-regressions-001`.

- [Raw standard CI benchmark](evidence/retained-decoder-linux.json)
- [Raw controls and traces](evidence/retained-decoder-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
