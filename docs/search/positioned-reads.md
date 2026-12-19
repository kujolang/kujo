# Shared positioned reads for regular and compressed input

[CI run 49884452696](https://github.com/kujolang/kujo/actions/runs/49884452696) compared
optimized `9c4de77cfe9e48446de3ff4042a903185329143d` with `a23d4665a32e051721b0eb567f0c977127a4e314` on one Linux x64 runner
(Intel(R) Xeon(R) 6973P-C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 12/17 |
| New Kujo rg | 25/26 | 26/26 | 12/17 |
| Prior kujo grep | 7/26 | 21/26 | 10/17 |
| New kujo grep | 7/26 | 21/26 | 10/17 |

Kujo rg gained none and lost `large-literal` against Blood
on this runner. Blood led or tied on `large-literal`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.156 | 3.185 | 3.164 |
| tree-compressed-zstd | 1.940 | 1.975 | 1.976 |
| tree-one-thread | 1.959 | 1.921 | 2.067 |
| common-prefixed-output | 140.271 | 143.332 | 149.448 |
| repo-fn-output | 3.475 | 3.480 | 3.553 |
| repo-fn-file-list | 2.391 | 2.406 | 2.464 |
| source-tree-file-list | 2.440 | 2.473 | 2.704 |
| tree-sparse-one-thread | 4.117 | 4.029 | 4.317 |
| tree-sparse-four-threads | 3.120 | 3.268 | 3.396 |
| tree-dense-four-threads | 61.426 | 59.706 | 65.042 |
| kujo-source-tree | 2.905 | 2.909 | 2.998 |

## Changes under test

The [previous run](compact-patterns.md) suggested slowdowns of 2.15%
for Zstd and 1.23% for filtered source listing. This comparison retests
both against that implementation on one runner. It keeps the full result
checks, opened-file validation, EOF reads and logical binary boundaries.
No benchmark commands, fixtures or timing parameters changed.

Native gzip and Zstd decoding already reject NUL-containing results.
The scanner reuses that check only for direct, BOM-free, untranscoded
slices with no byte limit. This avoids a second pass over the same data.
Binary payloads still fall back to the ordinary helper path.

The [wide probe trial](wide-probes.md) and [worker startup trial](root-start.md)
used the same baseline. Their host CPUs and output throughput differed.
The headline scores here include only this run. This revision uses
rustix pread on Unix, sharing one cancellation and interrupt retry loop
between the regular reader and the native decoder. It keeps the original
offsets, read sizes, EOF checks, byte limits and fallback handling. The
workflow also runs the probe and append regression test explicitly.
The worker startup change and original AVX2 byte probe are retained.

For binary files encountered during recursive --files-without-match,
a rejected file contributes to the inverted exit status without printing
its name. Four new differential tests exercise serial, parallel, regex
and quiet searches against pinned ripgrep.

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.

The standalone executable won 25/26 against Blood. The prior build won
26 on this same runner. Three workloads saved at least half the time.
The geometric mean of Kujo/Blood elapsed time ratios was 0.827, or
17.31% lower time with equal weighting per workload.

The earlier Zstd and filtered source listing concerns remain open.
They took 1.80% and 1.33% longer than prior Kujo here. All 26 nominal
intervals for new/prior Kujo include parity. This run does not establish
a general performance gain or rule out regressions.

The separate replay also put large literal behind (3.003 ms vs 2.949 ms)
and repository output and listing ahead (3.283 vs 3.320 ms and 2.255 vs
2.367 ms). The large literal trace still has 269 pread64 calls. Changing
the syscall implementation alone did not remove the gap. The earlier
[wide read experiment](wide-count-read-ahead.md) reduced calls but cost
time, so its larger buffers were not restored.

Destination cost is material. Prefixed output to a regular file took
130.283 ms against 139.450 ms on replay. Kujo used 29.022 ms of CPU.
With a discard sink wall time fell to 8.525 ms against 14.398 ms.
Neither the discard results nor any replay contributes to the score.
The measurements give no evidence that optimizing only the scanner
could halve elapsed time for the same regular-file workload.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.873 | 0.899 | 2.89% | 1.03× | -0.23% | 0.965–1.037 |
| large-literal | 3.185 | 3.164 | -0.65% | 0.99× | -0.90% | 0.965–1.058 |
| large-no-match | 2.877 | 3.318 | 13.27% | 1.15× | -0.51% | 0.922–1.050 |
| large-literals | 3.575 | 3.962 | 9.77% | 1.11× | 3.24% | 0.938–1.060 |
| large-regex | 3.415 | 3.774 | 9.50% | 1.11× | 0.67% | 0.932–1.038 |
| common-count-lines | 3.934 | 8.816 | 55.38% | 2.24× | -5.94% | 0.995–1.089 |
| common-output | 71.277 | 76.718 | 7.09% | 1.08× | -3.21% | 0.976–1.061 |
| common-prefixed-output | 143.332 | 149.448 | 4.09% | 1.04× | -2.18% | 0.983–1.055 |
| standard-input | 2.786 | 3.741 | 25.54% | 1.34× | -0.48% | 0.960–1.033 |
| tree-one-thread | 1.921 | 2.067 | 7.08% | 1.08× | 1.97% | 0.928–1.031 |
| tree-four-threads | 2.081 | 2.094 | 0.63% | 1.01× | -1.72% | 0.958–1.067 |
| tree-sparse-one-thread | 4.029 | 4.317 | 6.67% | 1.07× | 2.15% | 0.935–1.023 |
| tree-sparse-four-threads | 3.268 | 3.396 | 3.78% | 1.04× | -4.75% | 0.975–1.097 |
| tree-sparse-line-count | 3.020 | 3.227 | 6.42% | 1.07× | -3.15% | 0.998–1.044 |
| tree-sparse-file-list | 1.949 | 2.031 | 4.01% | 1.04× | -0.26% | 0.980–1.040 |
| tree-dense-one-thread | 58.585 | 60.913 | 3.82% | 1.04× | 2.66% | 0.953–1.018 |
| tree-dense-four-threads | 59.706 | 65.042 | 8.20% | 1.09× | 2.80% | 0.919–1.011 |
| repo-fn-output | 3.480 | 3.553 | 2.05% | 1.02× | -0.14% | 0.953–1.069 |
| repo-fn-file-list | 2.406 | 2.464 | 2.39% | 1.02× | -0.61% | 0.983–1.101 |
| repo-fn-line-count | 2.903 | 3.336 | 12.99% | 1.15× | 5.49% | 0.891–1.034 |
| kujo-source-tree | 2.909 | 2.998 | 2.96% | 1.03× | -0.14% | 0.971–1.038 |
| tree-compressed-gzip | 2.507 | 3.195 | 21.52% | 1.27× | -5.04% | 0.939–1.067 |
| tree-compressed-zstd | 1.975 | 1.976 | 0.05% | 1.00× | -1.80% | 0.968–1.059 |
| fixed-pattern-file-1000 | 1.485 | 3.881 | 61.74% | 2.61× | -5.39% | 0.989–1.093 |
| fixed-pattern-file-10000 | 2.684 | 11.230 | 76.10% | 4.18× | -1.74% | 0.965–1.069 |
| source-tree-file-list | 2.473 | 2.704 | 8.55% | 1.09× | -1.33% | 0.985–1.095 |

## Local correctness checks

On Intel macOS the module harness matched pinned ripgrep across seven
command variants over 200 files with varied NUL placement, BOMs, partial
records and literals at buffer boundaries. The previous build differed
on the binary inverse listing exit code. Local timing was excluded due
to heavy concurrent machine load. Only CI wall medians determine wins.

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.901 | 1.772 | 1.856 | 0.905–0.983 |
| tree-sparse-one-thread | 4.437 | 3.884 | 4.251 | 0.863–0.908 |
| tree-sparse-four-threads | 3.061 | 2.878 | 3.092 | 0.922–0.960 |
| tree-sparse-line-count | 3.137 | 2.917 | 3.236 | 0.873–0.969 |
| kujo-source-tree | 2.829 | 2.780 | 2.920 | 0.954–1.014 |
| source-tree-file-list | 2.594 | 2.436 | 2.732 | 0.903–0.962 |
| tree-dense-four-threads | 59.677 | 59.731 | 61.627 | 0.944–1.034 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 129.746 | 29.105 |
| regular | kujo-rg | 130.283 | 29.022 |
| regular | bgrep | 139.450 | 35.156 |
| tmpfs | prior-kujo-rg | 20.043 | 19.901 |
| tmpfs | kujo-rg | 20.000 | 19.836 |
| tmpfs | bgrep | 25.944 | 25.800 |
| discard | prior-kujo-rg | 8.879 | 8.658 |
| discard | kujo-rg | 8.525 | 8.448 |
| discard | bgrep | 14.398 | 14.309 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.587 | 2.589 | 2.506 |
| common-prefixed-output | 30.398 | 29.196 | 35.597 |
| tree-one-thread | 1.415 | 1.408 | 1.472 |
| tree-sparse-one-thread | 3.563 | 3.569 | 3.780 |
| tree-sparse-four-threads | 6.544 | 6.549 | 7.044 |
| tree-sparse-line-count | 6.534 | 6.540 | 7.002 |
| tree-dense-one-thread | 13.050 | 12.992 | 15.363 |
| tree-dense-four-threads | 21.983 | 22.322 | 16.198 |
| repo-fn-output | 5.886 | 5.798 | 5.533 |
| repo-fn-file-list | 3.237 | 3.311 | 3.245 |
| kujo-source-tree | 2.304 | 2.333 | 2.377 |
| source-tree-file-list | 1.902 | 1.890 | 2.068 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.871 | 0.873 | 1.793 | 1.823 | 0.899 | 1.729 | 0.587 |
| large-literal | 3.156 | 3.185 | 4.314 | 4.341 | 3.164 | 4.148 | 5.518 |
| large-no-match | 2.863 | 2.877 | 4.098 | 4.123 | 3.318 | 3.926 | 7.617 |
| large-literals | 3.694 | 3.575 | 4.836 | 4.839 | 3.962 | 6.369 | 7.972 |
| large-regex | 3.438 | 3.415 | 4.639 | 4.692 | 3.774 | 4.190 | 2.665 |
| common-count-lines | 3.713 | 3.934 | 5.089 | 5.204 | 8.816 | 16.080 | 9.091 |
| common-output | 69.060 | 71.277 | 72.754 | 71.489 | 76.718 | 87.611 | 79.877 |
| common-prefixed-output | 140.271 | 143.332 | 143.092 | 145.497 | 149.448 | 169.406 | 169.972 |
| standard-input | 2.772 | 2.786 | 4.030 | 4.071 | 3.741 | 4.642 | 5.389 |
| tree-one-thread | 1.959 | 1.921 | 3.113 | 3.100 | 2.067 | 3.582 | 1.704 |
| tree-four-threads | 2.046 | 2.081 | 3.312 | 3.252 | 2.094 | 5.165 | — |
| tree-sparse-one-thread | 4.117 | 4.029 | 5.100 | 5.125 | 4.317 | 5.703 | 4.008 |
| tree-sparse-four-threads | 3.120 | 3.268 | 4.451 | 4.425 | 3.396 | 6.317 | — |
| tree-sparse-line-count | 2.928 | 3.020 | 4.302 | 4.269 | 3.227 | 6.377 | — |
| tree-sparse-file-list | 1.944 | 1.949 | 3.132 | 3.134 | 2.031 | 3.892 | — |
| tree-dense-one-thread | 60.185 | 58.585 | 60.777 | 59.662 | 60.913 | 69.268 | 70.573 |
| tree-dense-four-threads | 61.426 | 59.706 | 63.980 | 63.667 | 65.042 | 64.129 | — |
| repo-fn-output | 3.475 | 3.480 | 4.883 | 4.857 | 3.553 | 9.795 | 13.082 |
| repo-fn-file-list | 2.391 | 2.406 | 3.744 | 3.712 | 2.464 | 9.598 | 2.251 |
| repo-fn-line-count | 3.071 | 2.903 | 4.722 | 4.723 | 3.336 | 9.573 | — |
| kujo-source-tree | 2.905 | 2.909 | 4.147 | 4.223 | 2.998 | 7.505 | — |
| tree-compressed-gzip | 2.387 | 2.507 | 3.603 | 3.790 | 3.195 | 13.708 | — |
| tree-compressed-zstd | 1.940 | 1.975 | 3.207 | 3.088 | 1.976 | 18.078 | — |
| fixed-pattern-file-1000 | 1.409 | 1.485 | 2.603 | 2.520 | 3.881 | 6.491 | 1.520 |
| fixed-pattern-file-10000 | 2.638 | 2.684 | 3.726 | 3.904 | 11.230 | 18.459 | 8.512 |
| source-tree-file-list | 2.440 | 2.473 | 3.609 | 3.606 | 2.704 | 3.366 | 2.643 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review checked worker startup, stealing, cancellation and
the single-worker case. The general walker control passed 255
cases. The local search module harness passed 72 tests.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-qualify-native-search-sparse-probes-and-filtered-listing-002`.

- [Raw standard CI benchmark](evidence/positioned-reads-linux.json)
- [Raw controls and traces](evidence/positioned-reads-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
