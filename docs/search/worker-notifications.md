# Worker notifications after releasing the idle lock

[CI run 49971755641](https://github.com/kujolang/kujo/actions/runs/49971755641) compared
optimized `3943eba341c626abd2a40dc6e7232972fc059b9f` with `fce4e84394b2b396097b2016e4797df70039dd5b` on one Linux x64 runner
(INTEL(R) XEON(R) PLATINUM 8573C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 13/17 |
| New Kujo rg | 25/26 | 26/26 | 12/17 |
| Prior kujo grep | 7/26 | 25/26 | 10/17 |
| New kujo grep | 7/26 | 26/26 | 10/17 |

Kujo rg gained none and lost `tree-compressed-zstd` against Blood
on this runner. Blood led or tied on `tree-compressed-zstd`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.307 | 2.382 | 2.509 |
| large-no-match | 2.127 | 2.169 | 2.758 |
| large-regex | 2.567 | 2.534 | 3.061 |
| common-count-lines | 2.512 | 2.549 | 7.748 |
| repo-fn-output | 4.400 | 4.448 | 4.653 |
| repo-fn-file-list | 2.088 | 2.140 | 2.146 |
| tree-compressed-zstd | 1.749 | 1.852 | 1.818 |
| tree-four-threads | 1.671 | 1.686 | 1.741 |

## Changes under test

The [previous primary run](https://github.com/kujolang/kujo/actions/runs/49965761233)
won 24 of 26 against Blood. Repository match listing and Zstandard
search lost. The process-wide traces recorded 44 and 31 futex calls,
respectively. These counts include unrelated locks and thread joins.

This change releases the worker idle mutex before condition-variable
notifications. The last queue check, waiter registration, publication
handshake and stop decision remain synchronized. No timeouts, new
dependencies, unsafe operations, read shortcuts or changes to CLI
semantics were introduced. The test checks full sibling paths and early
termination on two, four and eight workers. It passed 150 consecutive
local repetitions, each with a ten-second timeout. The baseline passed
83 local tests. Run the new test with cargo +1.96.0 test --locked
--features search-rg,search-pcre2 --lib parallel_wake_drains.

| Workload | Prior Kujo futex calls | New Kujo | Blood |
| --- | ---: | ---: | ---: |
| repo-fn-file-list | 34 | 23 | 26 |
| tree-compressed-zstd | 34 | 24 | 3 |
| tree-four-threads | 23 | 18 | 25 |
| tree-dense-four-threads | 32 | 27 | 0 |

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
| repo-fn-output | 389 / 17 | 389 / 18 | 4 / 204 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |
| tree-four-threads | 4 / 201 | 4 / 201 | 4 / 198 |

| Build | Repository payload | EOF | End seeks |
| --- | ---: | ---: | ---: |
| kujo-rg | 223 | 162 | 0 |
| bgrep | 193 | 4 | 0 |

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.

Rejected this change. Process-wide futex call counts fell in the four traces, but Zstandard wall time increased 5.88% against the baseline, sparse line count 3.28% and filtered source listing 3.41%. The candidate won 25 of 26 against Blood versus 26 for the baseline. Retain the exact-set and cancellation regression test only.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.819 | 0.820 | 0.13% | 1.00× | -5.35% | 1.002–1.087 |
| large-literal | 2.382 | 2.509 | 5.03% | 1.05× | -3.27% | 0.988–1.051 |
| large-no-match | 2.169 | 2.758 | 21.35% | 1.27× | -1.98% | 0.985–1.034 |
| large-literals | 2.648 | 3.148 | 15.87% | 1.19× | -0.13% | 0.980–1.027 |
| large-regex | 2.534 | 3.061 | 17.22% | 1.21× | 1.28% | 0.976–1.015 |
| common-count-lines | 2.549 | 7.748 | 67.11% | 3.04× | -1.46% | 0.988–1.045 |
| common-output | 72.941 | 79.377 | 8.11% | 1.09× | -0.46% | 0.993–1.011 |
| common-prefixed-output | 149.746 | 156.167 | 4.11% | 1.04× | -1.05% | 0.997–1.021 |
| standard-input | 2.286 | 3.073 | 25.59% | 1.34× | -0.54% | 0.994–1.030 |
| tree-one-thread | 1.560 | 1.722 | 9.43% | 1.10× | -0.42% | 0.978–1.059 |
| tree-four-threads | 1.686 | 1.741 | 3.17% | 1.03× | -0.91% | 0.975–1.025 |
| tree-sparse-one-thread | 3.789 | 4.033 | 6.05% | 1.06× | -2.44% | 0.992–1.052 |
| tree-sparse-four-threads | 2.651 | 2.892 | 8.34% | 1.09× | -1.58% | 1.005–1.044 |
| tree-sparse-line-count | 2.677 | 2.939 | 8.93% | 1.10× | -3.28% | 1.017–1.051 |
| tree-sparse-file-list | 1.678 | 1.781 | 5.77% | 1.06× | -1.54% | 0.945–1.035 |
| tree-dense-one-thread | 66.626 | 70.370 | 5.32% | 1.06× | 0.71% | 0.991–1.011 |
| tree-dense-four-threads | 70.060 | 71.983 | 2.67% | 1.03× | -0.17% | 0.994–1.012 |
| repo-fn-output | 4.448 | 4.653 | 4.40% | 1.05× | -1.10% | 0.954–1.043 |
| repo-fn-file-list | 2.140 | 2.146 | 0.28% | 1.00× | -2.49% | 0.987–1.036 |
| repo-fn-line-count | 2.357 | 2.620 | 10.06% | 1.11× | 0.31% | 0.970–1.033 |
| kujo-source-tree | 2.480 | 2.560 | 3.10% | 1.03× | -1.53% | 0.992–1.048 |
| tree-compressed-gzip | 2.278 | 3.037 | 24.97% | 1.33× | -1.63% | 0.969–1.052 |
| tree-compressed-zstd | 1.852 | 1.818 | -1.83% | 0.98× | -5.88% | 1.010–1.100 |
| fixed-pattern-file-1000 | 1.144 | 3.585 | 68.07% | 3.13× | -0.30% | 0.971–1.045 |
| fixed-pattern-file-10000 | 2.223 | 10.055 | 77.89% | 4.52× | 0.16% | 0.982–1.017 |
| source-tree-file-list | 2.047 | 2.247 | 8.90% | 1.10× | -3.41% | 1.012–1.058 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.636 | 1.529 | 1.694 | 0.895–0.954 |
| tree-sparse-one-thread | 4.234 | 3.618 | 4.049 | 0.831–0.870 |
| tree-sparse-four-threads | 2.874 | 2.588 | 2.898 | 0.873–0.923 |
| tree-sparse-line-count | 2.878 | 2.627 | 2.873 | 0.892–0.930 |
| kujo-source-tree | 2.409 | 2.316 | 2.494 | 0.930–0.999 |
| source-tree-file-list | 2.117 | 2.018 | 2.281 | 0.857–0.962 |
| tree-dense-four-threads | 67.218 | 67.555 | 69.711 | 0.997–1.010 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 139.612 | 25.183 |
| regular | kujo-rg | 140.020 | 25.211 |
| regular | bgrep | 146.998 | 32.564 |
| tmpfs | prior-kujo-rg | 13.640 | 13.521 |
| tmpfs | kujo-rg | 13.829 | 13.727 |
| tmpfs | bgrep | 21.429 | 21.317 |
| discard | prior-kujo-rg | 5.183 | 5.112 |
| discard | kujo-rg | 5.173 | 5.116 |
| discard | bgrep | 12.474 | 12.388 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.066 | 2.098 | 2.220 |
| large-no-match | 2.046 | 2.057 | 2.634 |
| large-regex | 2.314 | 2.344 | 2.862 |
| common-prefixed-output | 25.568 | 25.739 | 33.274 |
| tree-one-thread | 1.324 | 1.334 | 1.414 |
| tree-four-threads | 2.546 | 2.587 | 2.482 |
| tree-sparse-one-thread | 3.450 | 3.495 | 3.726 |
| tree-sparse-four-threads | 6.653 | 6.520 | 7.068 |
| tree-sparse-line-count | 6.666 | 6.717 | 7.212 |
| tree-dense-one-thread | 11.584 | 11.594 | 14.800 |
| tree-dense-four-threads | 17.868 | 17.690 | 14.485 |
| repo-fn-output | 5.157 | 5.171 | 5.166 |
| repo-fn-file-list | 3.108 | 3.133 | 2.985 |
| kujo-source-tree | 2.150 | 2.132 | 2.283 |
| tree-compressed-zstd | 2.648 | 2.671 | 1.479 |
| source-tree-file-list | 1.776 | 1.785 | 2.086 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.777 | 0.819 | 1.494 | 1.533 | 0.820 | 1.568 | 0.560 |
| large-literal | 2.307 | 2.382 | 3.122 | 3.160 | 2.509 | 3.398 | 5.062 |
| large-no-match | 2.127 | 2.169 | 2.945 | 2.940 | 2.758 | 3.113 | 7.214 |
| large-literals | 2.645 | 2.648 | 3.466 | 3.558 | 3.148 | 4.409 | 7.544 |
| large-regex | 2.567 | 2.534 | 3.374 | 3.367 | 3.061 | 3.458 | 2.231 |
| common-count-lines | 2.512 | 2.549 | 3.469 | 3.472 | 7.748 | 14.289 | 8.312 |
| common-output | 72.607 | 72.941 | 74.224 | 73.605 | 79.377 | 90.168 | 84.038 |
| common-prefixed-output | 148.195 | 149.746 | 150.640 | 150.131 | 156.167 | 181.656 | 180.839 |
| standard-input | 2.274 | 2.286 | 3.227 | 3.109 | 3.073 | 3.715 | 4.954 |
| tree-one-thread | 1.553 | 1.560 | 2.268 | 2.341 | 1.722 | 3.083 | 1.459 |
| tree-four-threads | 1.671 | 1.686 | 2.501 | 2.446 | 1.741 | 4.475 | — |
| tree-sparse-one-thread | 3.699 | 3.789 | 4.561 | 4.561 | 4.033 | 5.349 | 3.760 |
| tree-sparse-four-threads | 2.610 | 2.651 | 3.405 | 3.335 | 2.892 | 5.872 | — |
| tree-sparse-line-count | 2.592 | 2.677 | 3.463 | 3.468 | 2.939 | 5.859 | — |
| tree-sparse-file-list | 1.652 | 1.678 | 2.424 | 2.503 | 1.781 | 3.477 | — |
| tree-dense-one-thread | 67.104 | 66.626 | 68.191 | 68.135 | 70.370 | 79.831 | 79.370 |
| tree-dense-four-threads | 69.944 | 70.060 | 71.051 | 71.149 | 71.983 | 74.183 | — |
| repo-fn-output | 4.400 | 4.448 | 5.337 | 5.586 | 4.653 | 10.686 | 14.120 |
| repo-fn-file-list | 2.088 | 2.140 | 3.198 | 3.158 | 2.146 | 8.452 | 1.943 |
| repo-fn-line-count | 2.364 | 2.357 | 3.470 | 3.441 | 2.620 | 8.712 | — |
| kujo-source-tree | 2.443 | 2.480 | 3.369 | 3.459 | 2.560 | 6.902 | — |
| tree-compressed-gzip | 2.242 | 2.278 | 3.336 | 3.354 | 3.037 | 13.661 | — |
| tree-compressed-zstd | 1.749 | 1.852 | 2.762 | 2.793 | 1.818 | 18.317 | — |
| fixed-pattern-file-1000 | 1.141 | 1.144 | 1.879 | 1.924 | 3.585 | 6.001 | 1.292 |
| fixed-pattern-file-10000 | 2.227 | 2.223 | 3.070 | 3.134 | 10.055 | 17.678 | 7.068 |
| source-tree-file-list | 1.980 | 2.047 | 2.761 | 2.709 | 2.247 | 2.728 | 2.227 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 84 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-qualify-search-worker-notifications-outside-idle-lock-001`.

- [Raw standard CI benchmark](evidence/worker-notifications-linux.json)
- [Raw controls and traces](evidence/worker-notifications-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
