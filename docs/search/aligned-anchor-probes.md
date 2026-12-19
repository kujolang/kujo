# Aligned anchor scans

[CI run 49953957834](https://github.com/kujolang/kujo/actions/runs/49953957834) compared
optimized `dc033474517f7fb7fa19962aeacc98b8727f66f2` with `0ee6f7d0463a2700c621f972f9fd0d4c328f637c` on one Linux x64 runner
(INTEL(R) XEON(R) PLATINUM 8573C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 23/26 | 26/26 | 13/17 |
| New Kujo rg | 24/26 | 26/26 | 13/17 |
| Prior kujo grep | 7/26 | 22/26 | 10/17 |
| New kujo grep | 6/26 | 22/26 | 10/17 |

Kujo rg gained `repo-fn-file-list` and lost none against Blood
on this runner. Blood led or tied on `large-literal`, `tree-four-threads`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.304 | 3.077 | 3.058 |
| large-no-match | 2.765 | 2.672 | 3.198 |
| large-regex | 3.396 | 3.285 | 3.657 |
| common-count-lines | 3.297 | 3.269 | 8.973 |
| repo-fn-output | 3.981 | 4.666 | 4.822 |
| repo-fn-file-list | 2.426 | 2.413 | 2.417 |
| tree-compressed-zstd | 2.123 | 2.169 | 2.174 |

## Changes under test

The [previous run](bulk-search-windows.md) aligned file reads. The search
slice can still start three bytes into a buffer after the encoding probe.
On x86-64 with AVX2, the scanner checks up to 31 initial bytes for NUL
or the anchor before scanning aligned 256-byte blocks. It adds the prefix
length back to block and tail offsets. The 4096-byte threshold, file
reads, EOF checks, and portable path stay the same. No new unsafe
operations or dependencies were added.

The local Intel Mac probe test used Rust 1.96 release mode and memchr
2.8.3. Each of 14 rounds alternated the order of two 10,000-call batches.
For absent anchors in 64 KiB, median ns per call over the last 12 rounds
went from 1642 to 1521.5 at offset 3 and 1656.5 to 1473.5 at offset 19
relative to a 32-byte boundary. These are isolated measurements.
The controls include the harness and raw CSV (shift, hit or input length
for absence, round, variant 0 prior or 1 new, ns per call). To replay,
use the two revisions' src/search/probe.rs as original.rs and probe.rs
beside main.rs in a Rust 2021 binary with the indicated memchr version.

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-compressed-zstd when zstd is available. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 59 / 5 | 59 / 5 | 4 / 70 |
| large-no-match | 59 / 5 | 59 / 5 | 4 / 70 |
| large-regex | 59 / 11 | 59 / 11 | 4 / 70 |
| repo-fn-output | 389 / 18 | 389 / 18 | 4 / 204 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |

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

The standalone candidate won 24 of 26 against Blood. Only common line counts and the two pattern files reached 50% savings. Large literal and four-thread tree medians trailed by less than 20 microseconds. The repository output median rose 17.20% versus the prior build, with a wide interval spanning parity. These near ties need replication.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.915 | 0.939 | 2.65% | 1.03× | 0.03% | 0.966–1.044 |
| large-literal | 3.077 | 3.058 | -0.65% | 0.99× | 6.87% | 0.908–1.023 |
| large-no-match | 2.672 | 3.198 | 16.44% | 1.20× | 3.36% | 0.945–0.985 |
| large-literals | 3.366 | 3.705 | 9.16% | 1.10× | -0.24% | 0.973–1.019 |
| large-regex | 3.285 | 3.657 | 10.15% | 1.11× | 3.27% | 0.948–0.989 |
| common-count-lines | 3.269 | 8.973 | 63.57% | 2.75× | 0.85% | 0.967–1.049 |
| common-output | 80.627 | 87.444 | 7.80% | 1.08× | -1.29% | 0.999–1.019 |
| common-prefixed-output | 166.037 | 174.096 | 4.63% | 1.05× | -1.28% | 0.986–1.034 |
| standard-input | 2.915 | 3.809 | 23.47% | 1.31× | 0.77% | 0.947–1.023 |
| tree-one-thread | 1.964 | 2.039 | 3.69% | 1.04× | 3.60% | 0.946–1.008 |
| tree-four-threads | 2.102 | 2.086 | -0.76% | 0.99× | -0.66% | 0.963–1.025 |
| tree-sparse-one-thread | 4.525 | 4.817 | 6.07% | 1.06× | 0.89% | 0.975–1.028 |
| tree-sparse-four-threads | 3.226 | 3.457 | 6.68% | 1.07× | 0.04% | 0.982–1.028 |
| tree-sparse-line-count | 3.274 | 3.492 | 6.25% | 1.07× | -1.64% | 0.984–1.066 |
| tree-sparse-file-list | 2.129 | 2.130 | 0.04% | 1.00× | -1.45% | 0.994–1.063 |
| tree-dense-one-thread | 73.851 | 76.056 | 2.90% | 1.03× | -2.03% | 0.985–1.029 |
| tree-dense-four-threads | 74.786 | 76.426 | 2.15% | 1.02× | -0.71% | 0.977–1.036 |
| repo-fn-output | 4.666 | 4.822 | 3.24% | 1.03× | -17.20% | 0.863–1.279 |
| repo-fn-file-list | 2.413 | 2.417 | 0.18% | 1.00× | 0.54% | 0.966–1.021 |
| repo-fn-line-count | 2.840 | 2.988 | 4.96% | 1.05× | -1.15% | 0.977–1.047 |
| kujo-source-tree | 2.877 | 2.887 | 0.33% | 1.00× | -0.95% | 0.987–1.021 |
| tree-compressed-gzip | 2.650 | 3.520 | 24.72% | 1.33× | 0.26% | 0.936–1.014 |
| tree-compressed-zstd | 2.169 | 2.174 | 0.21% | 1.00× | -2.15% | 0.978–1.076 |
| fixed-pattern-file-1000 | 1.424 | 4.178 | 65.92% | 2.93× | -1.33% | 0.991–1.072 |
| fixed-pattern-file-10000 | 2.723 | 12.085 | 77.47% | 4.44× | -0.46% | 0.975–1.033 |
| source-tree-file-list | 2.492 | 2.687 | 7.23% | 1.08× | 0.82% | 0.948–1.032 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.059 | 1.876 | 1.969 | 0.874–0.939 |
| tree-sparse-one-thread | 5.142 | 4.427 | 4.773 | 0.841–0.868 |
| tree-sparse-four-threads | 3.507 | 3.107 | 3.386 | 0.875–0.934 |
| tree-sparse-line-count | 3.489 | 3.149 | 3.395 | 0.878–0.931 |
| kujo-source-tree | 2.906 | 2.758 | 2.898 | 0.932–0.972 |
| source-tree-file-list | 2.565 | 2.450 | 2.617 | 0.933–0.971 |
| tree-dense-four-threads | 178.511 | 75.481 | 76.151 | 0.318–1.569 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 156.004 | 29.910 |
| regular | kujo-rg | 154.200 | 30.109 |
| regular | bgrep | 163.943 | 38.127 |
| tmpfs | prior-kujo-rg | 18.038 | 17.951 |
| tmpfs | kujo-rg | 17.630 | 17.512 |
| tmpfs | bgrep | 26.120 | 25.997 |
| discard | prior-kujo-rg | 6.333 | 6.258 |
| discard | kujo-rg | 6.264 | 6.186 |
| discard | bgrep | 14.356 | 14.262 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.679 | 2.577 | 2.536 |
| large-no-match | 2.632 | 2.542 | 3.024 |
| large-regex | 3.069 | 2.979 | 3.417 |
| common-prefixed-output | 30.027 | 29.725 | 38.290 |
| tree-one-thread | 1.611 | 1.626 | 1.676 |
| tree-sparse-one-thread | 4.260 | 4.242 | 4.481 |
| tree-sparse-four-threads | 7.755 | 7.822 | 8.260 |
| tree-sparse-line-count | 7.768 | 7.768 | 8.262 |
| tree-dense-one-thread | 13.734 | 13.807 | 17.371 |
| tree-dense-four-threads | 21.624 | 21.638 | 17.504 |
| repo-fn-output | 6.084 | 6.098 | 5.905 |
| repo-fn-file-list | 3.654 | 3.690 | 3.564 |
| kujo-source-tree | 2.563 | 2.578 | 2.643 |
| tree-compressed-zstd | 3.192 | 3.178 | 1.827 |
| source-tree-file-list | 2.206 | 2.217 | 2.374 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.915 | 0.915 | 1.820 | 1.782 | 0.939 | 1.830 | 0.657 |
| large-literal | 3.304 | 3.077 | 4.317 | 4.264 | 3.058 | 4.215 | 6.034 |
| large-no-match | 2.765 | 2.672 | 3.748 | 3.715 | 3.198 | 3.690 | 8.271 |
| large-literals | 3.358 | 3.366 | 4.492 | 4.472 | 3.705 | 5.270 | 8.782 |
| large-regex | 3.396 | 3.285 | 4.452 | 4.333 | 3.657 | 4.206 | 2.680 |
| common-count-lines | 3.297 | 3.269 | 4.525 | 4.549 | 8.973 | 16.776 | 9.873 |
| common-output | 79.599 | 80.627 | 80.710 | 80.837 | 87.444 | 98.020 | 91.997 |
| common-prefixed-output | 163.937 | 166.037 | 165.956 | 166.248 | 174.096 | 201.925 | 200.306 |
| standard-input | 2.938 | 2.915 | 4.149 | 4.061 | 3.809 | 4.882 | 6.065 |
| tree-one-thread | 2.037 | 1.964 | 3.008 | 3.027 | 2.039 | 3.890 | 1.798 |
| tree-four-threads | 2.088 | 2.102 | 3.182 | 3.167 | 2.086 | 5.225 | — |
| tree-sparse-one-thread | 4.565 | 4.525 | 5.711 | 5.648 | 4.817 | 6.527 | 4.579 |
| tree-sparse-four-threads | 3.227 | 3.226 | 4.380 | 4.362 | 3.457 | 6.823 | — |
| tree-sparse-line-count | 3.221 | 3.274 | 4.463 | 4.379 | 3.492 | 6.949 | — |
| tree-sparse-file-list | 2.099 | 2.129 | 3.125 | 3.199 | 2.130 | 3.999 | — |
| tree-dense-one-thread | 72.380 | 73.851 | 74.127 | 75.453 | 76.056 | 88.028 | 87.222 |
| tree-dense-four-threads | 74.262 | 74.786 | 75.545 | 77.013 | 76.426 | 79.952 | — |
| repo-fn-output | 3.981 | 4.666 | 5.313 | 5.379 | 4.822 | 11.327 | 15.153 |
| repo-fn-file-list | 2.426 | 2.413 | 3.622 | 3.624 | 2.417 | 9.740 | 2.285 |
| repo-fn-line-count | 2.808 | 2.840 | 3.952 | 3.938 | 2.988 | 9.805 | — |
| kujo-source-tree | 2.850 | 2.877 | 3.834 | 3.904 | 2.887 | 7.686 | — |
| tree-compressed-gzip | 2.657 | 2.650 | 3.751 | 3.792 | 3.520 | 14.546 | — |
| tree-compressed-zstd | 2.123 | 2.169 | 3.304 | 3.228 | 2.174 | 19.902 | — |
| fixed-pattern-file-1000 | 1.405 | 1.424 | 2.381 | 2.378 | 4.178 | 6.940 | 1.553 |
| fixed-pattern-file-10000 | 2.711 | 2.723 | 3.850 | 3.871 | 12.085 | 21.056 | 8.380 |
| source-tree-file-list | 2.513 | 2.492 | 3.522 | 3.508 | 2.687 | 3.358 | 2.733 |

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
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-qualify-aligned-probes-and-worker-publication-001`.

- [Raw standard CI benchmark](evidence/aligned-anchor-probes-linux.json)
- [Raw controls and traces](evidence/aligned-anchor-probes-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
