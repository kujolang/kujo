# Bulk reads with stable search boundaries

[CI run 49948120450](https://github.com/kujolang/kujo/actions/runs/49948120450) compared
optimized `2af48c8b695ae50bcd2a183f812d201b3c0006ca` with `b5c4fd8c3c3ac856caf989ed75f027221cb10ab0` on one Linux x64 runner
(INTEL(R) XEON(R) PLATINUM 8573C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 13/17 |
| New Kujo rg | 23/26 | 26/26 | 12/17 |
| Prior kujo grep | 7/26 | 23/26 | 10/17 |
| New kujo grep | 6/26 | 21/26 | 10/17 |

Kujo rg gained none and lost `large-literal`, `repo-fn-file-list`, `tree-compressed-zstd` against Blood
on this runner. Blood led or tied on `large-literal`, `repo-fn-file-list`, `tree-compressed-zstd`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.311 | 3.374 | 3.330 |
| large-no-match | 3.051 | 3.126 | 3.601 |
| large-regex | 3.745 | 3.711 | 4.202 |
| common-count-lines | 3.950 | 3.992 | 9.882 |
| repo-fn-output | 4.467 | 4.610 | 4.813 |
| repo-fn-file-list | 2.521 | 2.561 | 2.523 |

## Changes under test

The [previous run](sparse-anchor-offsets.md) showed 269 positioned
reads for large literal and regex counts. The [earlier wide-read
trial](wide-count-read-ahead.md) reduced calls but increased wall time.
This run uses the current interruptible rustix reader from the first
read. The scanner still sees 64 KiB logical windows. The original
three-byte probe remains intact. Subsequent full reads overlap three bytes
to align the physical offset. The scanner skips the overlap. Reading just
those bytes triggers a read at the real offset to check EOF. BOM inputs
still use the decoder.

Unix automatic file inputs of at least 1 MiB can fetch five windows
per read. Size only selects the buffer. A short read that includes part
of a future window leaves that part for the next read. An append can
therefore complete it. Wide read errors retry at the ordinary size,
cancellation is checked between windows and EOF still requires an actual
read. A complete prefetched window may reflect an earlier concurrent
rewrite. Early exits can fetch up to 256 KiB extra. Each participating
worker reuses a single scan buffer of up to 320 KiB plus three bytes
and only allocates the 8 KiB decoder buffer when needed.
No new unsafe code, public API, external dependency or permission changes.

The [four-window trial](https://github.com/kujolang/kujo/actions/runs/49934875597)
reduced positioned calls from 269 to 72 but repository output took 7.36%
longer than prior Kujo. This version reserves the larger allocation for
sustained input and uses a zeroed allocation on first use. Unnumbered
literal output can now skip short nonmatching gaps and look for the next
record terminator starting at the known hit. The tests cover NUL and LF
records, match limits, byte offsets, split hits and unterminated input.

The [five-window trial](https://github.com/kujolang/kujo/actions/runs/49939432769)
made 59 positioned calls but large literal took 5.39% longer than prior
Kujo. The [count-only alignment trial](https://github.com/kujolang/kujo/actions/runs/49944131309)
showed the problem on AMD EPYC 9V74. No-match took 7.481 ms versus
2.861 ms before. Its replay spent a median 6.920 ms in the kernel versus
2.459 ms before. Only output still had a three-byte shift in that trial.
The final build applies physical alignment to all sustained reads. Do not compare absolute medians across runners.

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
large-no-match with exit status 1. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 269 / 5 | 59 / 5 | 4 / 70 |
| large-no-match | 269 / 5 | 59 / 5 | 4 / 70 |
| large-regex | 269 / 11 | 59 / 11 | 4 / 70 |
| repo-fn-output | 389 / 18 | 389 / 18 | 4 / 204 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |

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

Kujo rg won 23/26 against Blood. The prior build won 26/26 on this
runner. The three previous losses all beat Blood here, but prior Kujo
also beat Blood on those workloads. Relative to prior Kujo, regex saved
0.92%, no-match took 2.44% longer and repository match output took 3.21%
longer. Their paired intervals all include parity. The new losses against
Blood were large literal, repository file listing and Zstandard. None of
the 26 paired intervals against prior Kujo exclude parity.

The large-input trace fell from 269 to 59 positioned reads, a 78.1%
reduction. Including ordinary reads, the literal and no-match traces
show 64 read calls for Kujo and 74 for Blood. Regex shows 70 and 74.
This is a syscall reduction, with no established overall wall-time gain.
The final Intel runner cannot confirm the effect on the earlier AMD
machine. Repository payload and EOF counts are unchanged by the sustained
threshold. The output replay used 6.284 ms CPU, down from 6.603 ms but
above Blood's 6.112 ms. The geometric mean of the candidate/Blood wall
ratios was 0.818. Three workloads saved at least 50%.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.941 | 1.039 | 9.48% | 1.10× | 0.52% | 0.960–1.028 |
| large-literal | 3.374 | 3.330 | -1.31% | 0.99× | -1.89% | 0.985–1.050 |
| large-no-match | 3.126 | 3.601 | 13.19% | 1.15× | -2.44% | 0.969–1.074 |
| large-literals | 3.989 | 4.436 | 10.07% | 1.11× | 0.98% | 0.932–1.034 |
| large-regex | 3.711 | 4.202 | 11.71% | 1.13× | 0.92% | 0.973–1.048 |
| common-count-lines | 3.992 | 9.882 | 59.60% | 2.48× | -1.06% | 0.912–1.123 |
| common-output | 82.365 | 87.319 | 5.67% | 1.06× | -2.44% | 0.983–1.033 |
| common-prefixed-output | 165.889 | 173.960 | 4.64% | 1.05× | 0.13% | 0.975–1.014 |
| standard-input | 2.992 | 3.935 | 23.96% | 1.32× | 1.26% | 0.951–1.011 |
| tree-one-thread | 2.008 | 2.065 | 2.78% | 1.03× | 0.10% | 0.956–1.011 |
| tree-four-threads | 2.147 | 2.204 | 2.60% | 1.03× | 1.67% | 0.922–1.100 |
| tree-sparse-one-thread | 4.709 | 5.078 | 7.27% | 1.08× | -1.72% | 0.976–1.081 |
| tree-sparse-four-threads | 3.396 | 3.545 | 4.20% | 1.04× | -0.29% | 0.973–1.052 |
| tree-sparse-line-count | 3.368 | 3.613 | 6.78% | 1.07× | -1.93% | 0.974–1.049 |
| tree-sparse-file-list | 2.152 | 2.259 | 4.73% | 1.05× | -0.38% | 0.989–1.046 |
| tree-dense-one-thread | 72.850 | 77.945 | 6.54% | 1.07× | 0.32% | 0.976–1.036 |
| tree-dense-four-threads | 74.739 | 76.901 | 2.81% | 1.03× | 1.29% | 0.963–1.016 |
| repo-fn-output | 4.610 | 4.813 | 4.22% | 1.04× | -3.21% | 0.855–1.166 |
| repo-fn-file-list | 2.561 | 2.523 | -1.53% | 0.98× | -1.59% | 0.986–1.047 |
| repo-fn-line-count | 2.913 | 3.194 | 8.80% | 1.10× | 0.62% | 0.968–1.117 |
| kujo-source-tree | 3.056 | 3.157 | 3.19% | 1.03× | 0.01% | 0.947–1.027 |
| tree-compressed-gzip | 2.790 | 3.639 | 23.34% | 1.30× | -1.01% | 0.918–1.090 |
| tree-compressed-zstd | 2.278 | 2.263 | -0.64% | 0.99× | -2.77% | 0.961–1.079 |
| fixed-pattern-file-1000 | 1.489 | 4.452 | 66.55% | 2.99× | -1.76% | 0.980–1.071 |
| fixed-pattern-file-10000 | 2.842 | 12.712 | 77.64% | 4.47× | -1.57% | 0.977–1.043 |
| source-tree-file-list | 2.634 | 2.859 | 7.87% | 1.09× | -1.27% | 0.964–1.034 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.104 | 1.993 | 2.137 | 0.913–0.984 |
| tree-sparse-one-thread | 5.508 | 4.725 | 5.083 | 0.822–0.893 |
| tree-sparse-four-threads | 3.506 | 3.203 | 3.474 | 0.883–0.949 |
| tree-sparse-line-count | 3.640 | 3.242 | 3.614 | 0.875–0.929 |
| kujo-source-tree | 3.053 | 2.938 | 3.151 | 0.938–1.000 |
| source-tree-file-list | 2.685 | 2.652 | 2.873 | 0.938–0.996 |
| tree-dense-four-threads | 75.477 | 75.145 | 77.731 | 0.976–1.021 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 155.954 | 30.531 |
| regular | kujo-rg | 155.745 | 30.455 |
| regular | bgrep | 164.040 | 39.583 |
| tmpfs | prior-kujo-rg | 19.305 | 19.142 |
| tmpfs | kujo-rg | 19.505 | 19.377 |
| tmpfs | bgrep | 28.034 | 27.696 |
| discard | prior-kujo-rg | 6.893 | 6.808 |
| discard | kujo-rg | 6.984 | 6.878 |
| discard | bgrep | 15.372 | 15.235 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.839 | 2.924 | 2.688 |
| large-no-match | 2.716 | 2.779 | 3.277 |
| large-regex | 3.318 | 3.292 | 3.714 |
| common-prefixed-output | 30.527 | 30.441 | 39.368 |
| tree-one-thread | 1.688 | 1.702 | 1.747 |
| tree-sparse-one-thread | 4.472 | 4.478 | 4.653 |
| tree-sparse-four-threads | 8.041 | 8.056 | 8.511 |
| tree-sparse-line-count | 8.148 | 8.092 | 8.512 |
| tree-dense-one-thread | 13.953 | 14.040 | 17.766 |
| tree-dense-four-threads | 21.965 | 22.173 | 17.673 |
| repo-fn-output | 6.603 | 6.284 | 6.112 |
| repo-fn-file-list | 3.900 | 3.827 | 3.605 |
| kujo-source-tree | 2.583 | 2.640 | 2.728 |
| source-tree-file-list | 2.310 | 2.320 | 2.478 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.946 | 0.941 | 2.023 | 1.985 | 1.039 | 1.944 | 0.674 |
| large-literal | 3.311 | 3.374 | 4.570 | 4.716 | 3.330 | 4.603 | 6.206 |
| large-no-match | 3.051 | 3.126 | 4.303 | 4.421 | 3.601 | 4.353 | 8.823 |
| large-literals | 4.029 | 3.989 | 5.281 | 5.187 | 4.436 | 6.393 | 9.534 |
| large-regex | 3.745 | 3.711 | 5.065 | 5.067 | 4.202 | 4.794 | 2.850 |
| common-count-lines | 3.950 | 3.992 | 5.057 | 5.015 | 9.882 | 17.665 | 10.343 |
| common-output | 80.406 | 82.365 | 81.557 | 81.931 | 87.319 | 100.701 | 93.043 |
| common-prefixed-output | 166.096 | 165.889 | 165.620 | 167.771 | 173.960 | 203.768 | 203.970 |
| standard-input | 3.030 | 2.992 | 4.294 | 4.204 | 3.935 | 4.968 | 6.180 |
| tree-one-thread | 2.010 | 2.008 | 3.026 | 3.089 | 2.065 | 3.947 | 1.812 |
| tree-four-threads | 2.183 | 2.147 | 3.219 | 3.342 | 2.204 | 5.352 | — |
| tree-sparse-one-thread | 4.629 | 4.709 | 5.859 | 5.943 | 5.078 | 6.768 | 4.707 |
| tree-sparse-four-threads | 3.386 | 3.396 | 4.594 | 4.542 | 3.545 | 6.818 | — |
| tree-sparse-line-count | 3.305 | 3.368 | 4.454 | 4.507 | 3.613 | 6.767 | — |
| tree-sparse-file-list | 2.144 | 2.152 | 3.227 | 3.249 | 2.259 | 4.008 | — |
| tree-dense-one-thread | 73.083 | 72.850 | 73.838 | 75.349 | 77.945 | 89.081 | 89.449 |
| tree-dense-four-threads | 75.716 | 74.739 | 75.525 | 77.150 | 76.901 | 79.797 | — |
| repo-fn-output | 4.467 | 4.610 | 5.625 | 5.628 | 4.813 | 11.602 | 15.867 |
| repo-fn-file-list | 2.521 | 2.561 | 3.752 | 3.713 | 2.523 | 9.879 | 2.361 |
| repo-fn-line-count | 2.931 | 2.913 | 4.274 | 4.140 | 3.194 | 10.464 | — |
| kujo-source-tree | 3.056 | 3.056 | 4.174 | 4.237 | 3.157 | 8.246 | — |
| tree-compressed-gzip | 2.762 | 2.790 | 3.975 | 3.942 | 3.639 | 15.760 | — |
| tree-compressed-zstd | 2.216 | 2.278 | 3.558 | 3.451 | 2.263 | 20.706 | — |
| fixed-pattern-file-1000 | 1.464 | 1.489 | 2.636 | 2.656 | 4.452 | 7.483 | 1.612 |
| fixed-pattern-file-10000 | 2.798 | 2.842 | 4.011 | 4.027 | 12.712 | 21.848 | 9.024 |
| source-tree-file-list | 2.601 | 2.634 | 3.789 | 3.889 | 2.859 | 3.617 | 2.797 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 81 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-qualify-bulk-positioned-reads-on-large-search-inputs-001`.

- [Raw standard CI benchmark](evidence/bulk-search-windows-linux.json)
- [Raw controls and traces](evidence/bulk-search-windows-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
