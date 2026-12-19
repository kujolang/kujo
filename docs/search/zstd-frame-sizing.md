# Bounded Zstandard frame sizing

[CI run 49975439921](https://github.com/kujolang/kujo/actions/runs/49975439921) compared
optimized `11b9e8ce4b375123efa97c1f4a7a96741859b105` with `fce4e84394b2b396097b2016e4797df70039dd5b` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 13/17 |
| New Kujo rg | 24/26 | 26/26 | 13/17 |
| Prior kujo grep | 7/26 | 25/26 | 10/17 |
| New kujo grep | 8/26 | 25/26 | 10/17 |

Kujo rg gained none and lost `common-prefixed-output`, `repo-fn-file-list` against Blood
on this runner. Blood led or tied on `common-prefixed-output`, `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.524 | 1.491 | 1.619 |
| large-no-match | 1.351 | 1.370 | 1.607 |
| large-regex | 1.927 | 1.860 | 2.019 |
| common-count-lines | 1.750 | 1.715 | 5.075 |
| repo-fn-output | 1.811 | 1.825 | 1.853 |
| repo-fn-file-list | 1.202 | 1.233 | 1.228 |
| tree-compressed-zstd | 1.102 | 1.108 | 1.121 |
| tree-four-threads | 0.959 | 0.957 | 1.012 |

## Changes under test

The [worker notification trial](worker-notifications.md) reduced
futex calls but regressed wall time. Its synchronization changes were
reverted. The retained test checks complete path sets and cancellation.

Native Zstandard decoding previously tried a 64 KiB destination and
could repeat a failed decode into a 1 MiB destination. The frame validation
pass now sums declared sizes with checked arithmetic before allocating.
Unknown-size streams keep the bounded retry. Mixed streams allow 64 KiB
in addition to the known length, up to the original limit. Per-frame
window limits, final byte and NUL checks, helper precedence, cancellation
and recovery through the original file descriptor are unchanged. No
dependency or public API changes. The CI fixture uses streaming compression
and does not specifically target the declared-size optimization.

## Isolated decoder measurement

Local Intel macOS, Rust 1.96.0 release, one process and one warm temporary
file per input. Each sample averages 500 decodes with full byte comparison,
alternating build order over 13 rounds and dropping the first two.
Fresh means clearing the output allocation before each call. All streams
reuse the decoder. These are not cold-cache or CLI times. The harness
extracts both decoder implementations from Git, substitutes a regular
positional read, and assumes an available system decoder with no
interruptions. The controls include source and raw measurements.

| Output bytes | Size declared | Fresh buffer | Before ns | New ns | Saved |
| --- | --- | --- | ---: | ---: | ---: |
| 35992 | true | true | 53557 | 54508 | -1.78% |
| 35992 | true | false | 15769 | 17285 | -9.61% |
| 35992 | false | true | 54376 | 55001 | -1.15% |
| 35992 | false | false | 14845 | 15704 | -5.79% |
| 98296 | true | true | 196627 | 126742 | 35.54% |
| 98296 | true | false | 36677 | 38979 | -6.28% |
| 98296 | false | true | 200329 | 203252 | -1.46% |
| 98296 | false | false | 38288 | 37720 | 1.48% |
| 524260 | true | true | 705983 | 637519 | 9.70% |
| 524260 | true | false | 182688 | 182973 | -0.16% |
| 524260 | false | true | 707299 | 702443 | 0.69% |
| 524260 | false | false | 182483 | 183683 | -0.66% |

Second run with the same binaries

| Output bytes | Size declared | Fresh buffer | Before ns | New ns | Saved |
| --- | --- | --- | ---: | ---: | ---: |
| 35992 | true | true | 49987 | 48952 | 2.07% |
| 35992 | true | false | 13290 | 13664 | -2.81% |
| 35992 | false | true | 50577 | 50925 | -0.69% |
| 35992 | false | false | 14154 | 12958 | 8.45% |
| 98296 | true | true | 183242 | 117012 | 36.14% |
| 98296 | true | false | 33265 | 34187 | -2.77% |
| 98296 | false | true | 188673 | 186859 | 0.96% |
| 98296 | false | false | 36188 | 34805 | 3.82% |
| 524260 | true | true | 708448 | 630027 | 11.07% |
| 524260 | true | false | 182267 | 182865 | -0.33% |
| 524260 | false | true | 699077 | 691829 | 1.04% |
| 524260 | false | false | 181295 | 184552 | -1.80% |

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

The candidate won 24 cases. Prefixed output and repository match listing trailed by 0.04% and 0.44%. The same executable won all cases as the default side of the separate traversal control. Zstandard led Blood by 1.11% but was 0.57% slower than prior Kujo. The isolated gain was specific to fresh destinations for larger frames of known size. Already allocated buffers had mixed results. The unchanged stream benchmark does not establish a decoder speedup.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.466 | 0.476 | 2.06% | 1.02× | -6.38% | 0.989–1.093 |
| large-literal | 1.491 | 1.619 | 7.92% | 1.09× | 2.16% | 0.909–1.108 |
| large-no-match | 1.370 | 1.607 | 14.73% | 1.17× | -1.42% | 0.968–1.060 |
| large-literals | 1.713 | 1.835 | 6.66% | 1.07× | 3.44% | 0.906–1.044 |
| large-regex | 1.860 | 2.019 | 7.87% | 1.09× | 3.50% | 0.933–1.016 |
| common-count-lines | 1.715 | 5.075 | 66.21% | 2.96× | 2.02% | 0.955–1.029 |
| common-output | 65.069 | 68.552 | 5.08% | 1.05× | -2.63% | 0.980–1.058 |
| common-prefixed-output | 130.328 | 130.276 | -0.04% | 1.00× | -0.19% | 0.999–1.003 |
| standard-input | 1.425 | 1.683 | 15.31% | 1.18× | 3.59% | 0.941–1.037 |
| tree-one-thread | 0.974 | 1.068 | 8.83% | 1.10× | -3.70% | 0.972–1.072 |
| tree-four-threads | 0.957 | 1.012 | 5.41% | 1.06× | 0.23% | 0.958–1.022 |
| tree-sparse-one-thread | 2.307 | 2.554 | 9.66% | 1.11× | -1.96% | 0.992–1.072 |
| tree-sparse-four-threads | 1.465 | 1.644 | 10.92% | 1.12× | -0.63% | 0.976–1.022 |
| tree-sparse-line-count | 1.561 | 1.742 | 10.35% | 1.12× | -1.17% | 0.982–1.035 |
| tree-sparse-file-list | 1.080 | 1.137 | 5.04% | 1.05× | -0.13% | 0.985–1.010 |
| tree-dense-one-thread | 56.853 | 60.873 | 6.60% | 1.07× | -4.80% | 0.881–1.135 |
| tree-dense-four-threads | 56.031 | 61.212 | 8.46% | 1.09× | 0.65% | 0.910–1.060 |
| repo-fn-output | 1.825 | 1.853 | 1.51% | 1.02× | -0.76% | 0.973–1.033 |
| repo-fn-file-list | 1.233 | 1.228 | -0.44% | 1.00× | -2.62% | 0.961–1.060 |
| repo-fn-line-count | 1.441 | 1.560 | 7.66% | 1.08× | -0.60% | 0.977–1.029 |
| kujo-source-tree | 1.469 | 1.522 | 3.48% | 1.04× | 0.27% | 0.988–1.006 |
| tree-compressed-gzip | 1.505 | 2.034 | 26.00% | 1.35× | -3.82% | 0.953–1.120 |
| tree-compressed-zstd | 1.108 | 1.121 | 1.11% | 1.01× | -0.57% | 0.959–1.054 |
| fixed-pattern-file-1000 | 0.758 | 2.250 | 66.30% | 2.97× | -1.52% | 0.964–1.087 |
| fixed-pattern-file-10000 | 1.515 | 6.312 | 76.01% | 4.17× | -1.41% | 0.967–1.071 |
| source-tree-file-list | 1.206 | 1.354 | 10.88% | 1.12× | -0.20% | 0.981–1.049 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.047 | 0.943 | 1.026 | 0.878–0.972 |
| tree-sparse-one-thread | 2.660 | 2.231 | 2.498 | 0.828–0.865 |
| tree-sparse-four-threads | 1.627 | 1.497 | 1.659 | 0.885–0.940 |
| tree-sparse-line-count | 1.639 | 1.514 | 1.662 | 0.895–0.941 |
| kujo-source-tree | 1.493 | 1.483 | 1.573 | 0.952–1.042 |
| source-tree-file-list | 1.275 | 1.220 | 1.421 | 0.914–1.017 |
| tree-dense-four-threads | 56.091 | 56.288 | 58.908 | 0.947–1.070 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 120.292 | 16.225 |
| regular | kujo-rg | 120.135 | 16.408 |
| regular | bgrep | 128.022 | 21.506 |
| tmpfs | prior-kujo-rg | 10.601 | 10.542 |
| tmpfs | kujo-rg | 10.659 | 10.594 |
| tmpfs | bgrep | 15.682 | 15.598 |
| discard | prior-kujo-rg | 4.254 | 4.215 |
| discard | kujo-rg | 4.476 | 4.414 |
| discard | bgrep | 9.670 | 9.600 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.836 | 1.850 | 1.958 |
| large-no-match | 1.815 | 1.802 | 2.066 |
| large-regex | 1.794 | 1.758 | 1.860 |
| common-prefixed-output | 17.872 | 17.817 | 22.406 |
| tree-one-thread | 0.820 | 0.839 | 0.887 |
| tree-four-threads | 1.466 | 1.485 | 1.513 |
| tree-sparse-one-thread | 2.239 | 2.224 | 2.500 |
| tree-sparse-four-threads | 3.715 | 3.706 | 4.183 |
| tree-sparse-line-count | 3.736 | 3.716 | 4.186 |
| tree-dense-one-thread | 7.510 | 7.526 | 9.188 |
| tree-dense-four-threads | 11.371 | 11.175 | 9.622 |
| repo-fn-output | 2.748 | 2.809 | 2.731 |
| repo-fn-file-list | 1.741 | 1.734 | 1.713 |
| kujo-source-tree | 1.184 | 1.178 | 1.235 |
| tree-compressed-zstd | 1.626 | 1.631 | 0.948 |
| source-tree-file-list | 1.031 | 1.038 | 1.169 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.438 | 0.466 | 0.831 | 0.813 | 0.476 | 0.999 | 0.322 |
| large-literal | 1.524 | 1.491 | 2.298 | 2.292 | 1.619 | 2.528 | 3.308 |
| large-no-match | 1.351 | 1.370 | 2.053 | 2.045 | 1.607 | 2.172 | 4.672 |
| large-literals | 1.774 | 1.713 | 2.518 | 2.501 | 1.835 | 3.147 | 4.735 |
| large-regex | 1.927 | 1.860 | 2.622 | 2.641 | 2.019 | 2.581 | 1.552 |
| common-count-lines | 1.750 | 1.715 | 2.438 | 2.476 | 5.075 | 11.036 | 6.154 |
| common-output | 63.404 | 65.069 | 62.463 | 64.987 | 68.552 | 79.017 | 70.190 |
| common-prefixed-output | 130.082 | 130.328 | 130.272 | 130.256 | 130.276 | 156.511 | 150.401 |
| standard-input | 1.478 | 1.425 | 2.184 | 2.195 | 1.683 | 2.435 | 3.169 |
| tree-one-thread | 0.939 | 0.974 | 1.401 | 1.401 | 1.068 | 1.974 | 0.887 |
| tree-four-threads | 0.959 | 0.957 | 1.378 | 1.363 | 1.012 | 2.451 | — |
| tree-sparse-one-thread | 2.263 | 2.307 | 2.610 | 2.678 | 2.554 | 3.182 | 2.315 |
| tree-sparse-four-threads | 1.455 | 1.465 | 1.878 | 1.908 | 1.644 | 4.322 | — |
| tree-sparse-line-count | 1.543 | 1.561 | 2.023 | 2.094 | 1.742 | 4.443 | — |
| tree-sparse-file-list | 1.078 | 1.080 | 1.518 | 1.535 | 1.137 | 2.595 | — |
| tree-dense-one-thread | 54.247 | 56.853 | 54.312 | 51.454 | 60.873 | 68.455 | 63.062 |
| tree-dense-four-threads | 56.396 | 56.031 | 58.466 | 58.909 | 61.212 | 62.024 | — |
| repo-fn-output | 1.811 | 1.825 | 2.400 | 2.391 | 1.853 | 6.443 | 8.907 |
| repo-fn-file-list | 1.202 | 1.233 | 1.720 | 1.728 | 1.228 | 5.938 | 1.149 |
| repo-fn-line-count | 1.432 | 1.441 | 2.024 | 2.005 | 1.560 | 6.284 | — |
| kujo-source-tree | 1.473 | 1.469 | 1.948 | 1.960 | 1.522 | 4.524 | — |
| tree-compressed-gzip | 1.450 | 1.505 | 2.060 | 2.009 | 2.034 | 9.006 | — |
| tree-compressed-zstd | 1.102 | 1.108 | 1.633 | 1.604 | 1.121 | 10.481 | — |
| fixed-pattern-file-1000 | 0.747 | 0.758 | 1.168 | 1.169 | 2.250 | 3.955 | 0.870 |
| fixed-pattern-file-10000 | 1.494 | 1.515 | 2.009 | 2.107 | 6.312 | 10.880 | 4.399 |
| source-tree-file-list | 1.204 | 1.206 | 1.632 | 1.622 | 1.354 | 1.654 | 1.417 |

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
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-size-validated-zstandard-frames-before-decompression-001`.

- [Raw standard CI benchmark](evidence/zstd-frame-sizing-linux.json)
- [Raw controls and traces](evidence/zstd-frame-sizing-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
