# Overlapping root discovery with parallel worker startup

[CI run 49879672532](https://github.com/kujolang/kujo/actions/runs/49879672532) compared
optimized `319ecd0611d1e96554784025a3a079bfbf8fe37e` with `a23d4665a32e051721b0eb567f0c977127a4e314` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 24/26 | 26/26 | 13/17 |
| New Kujo rg | 23/26 | 26/26 | 12/17 |
| Prior kujo grep | 7/26 | 23/26 | 10/17 |
| New kujo grep | 7/26 | 24/26 | 10/17 |

Kujo rg gained none and lost `repo-fn-output` against Blood
on this runner. Blood led or tied on `tree-dense-one-thread`, `repo-fn-output`, `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.937 | 1.945 | 1.974 |
| tree-compressed-zstd | 1.217 | 1.181 | 1.304 |
| tree-one-thread | 1.032 | 1.057 | 1.111 |
| common-prefixed-output | 130.029 | 132.474 | 136.195 |
| repo-fn-output | 2.148 | 2.202 | 2.200 |
| repo-fn-file-list | 1.353 | 1.360 | 1.327 |
| source-tree-file-list | 1.249 | 1.282 | 1.402 |
| tree-sparse-one-thread | 2.501 | 2.767 | 2.845 |
| tree-sparse-four-threads | 1.583 | 1.567 | 1.749 |
| tree-dense-four-threads | 56.924 | 57.134 | 59.926 |
| kujo-source-tree | 1.574 | 1.563 | 1.610 |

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

The [wide probe experiment](wide-probes.md) lost two cases on its
runner. This build restores the earlier byte probes, including file
selection. The concurrent walker previously reserved the first queue for
the caller, which only ran after spawning every other worker. Those
workers could steal the root. Now the first worker started owns that
queue directly. The caller takes the last queue. Work stealing, regular
file checks, ignore resolution, EOF reads, wakeups, cancellation and
thread counts are unchanged.

An experimental comparison of shifted repeated records was rejected
before CI. Local CPU trials showed extra work on late mismatches.
Neither that change nor the wider vector scan is in this build.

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

Standalone Kujo won 23 of 26 against Blood. The prior build won 24 on
this same runner. Three scenarios saved at least 50% and the geometric
mean of the 26 time ratios was 0.821. The 2.97% Zstd improvement and
2.63% filtered listing slowdown both have intervals crossing parity.

The independent replay reversed two of the losses. Repository listing
took 1.313 ms versus Blood's 1.359 ms and dense serial output took
50.531 ms versus 51.881 ms. Repository match output remained behind
at 2.071 ms versus 2.047 ms. Replays do not replace primary timings.

Output destination materially affected the dense parallel comparison.
With a 14,759,152-byte result, regular files took 50.919 ms for Kujo
and 51.185 ms for Blood. The discard sink took 2.285 and 4.273 ms
respectively. The discard measurement isolates some formatting costs
but cannot stand in for delivering output. The main benchmark retains
the regular file sink.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.475 | 0.498 | 4.49% | 1.05× | -2.99% | 0.983–1.074 |
| large-literal | 1.945 | 1.974 | 1.45% | 1.01× | -0.41% | 0.941–1.054 |
| large-no-match | 1.976 | 2.220 | 11.01% | 1.12× | 6.52% | 0.904–1.012 |
| large-literals | 1.850 | 1.923 | 3.80% | 1.04× | -1.31% | 0.885–1.087 |
| large-regex | 1.859 | 2.028 | 8.34% | 1.09× | 2.48% | 0.948–1.040 |
| common-count-lines | 1.804 | 5.203 | 65.33% | 2.88× | -2.12% | 0.951–1.122 |
| common-output | 64.274 | 68.678 | 6.41% | 1.07× | -2.58% | 0.975–1.065 |
| common-prefixed-output | 132.474 | 136.195 | 2.73% | 1.03× | -1.88% | 0.972–1.029 |
| standard-input | 1.978 | 2.494 | 20.69% | 1.26× | 3.37% | 0.918–1.023 |
| tree-one-thread | 1.057 | 1.111 | 4.86% | 1.05× | -2.44% | 0.970–1.081 |
| tree-four-threads | 1.131 | 1.209 | 6.46% | 1.07× | 1.06% | 0.955–1.000 |
| tree-sparse-one-thread | 2.767 | 2.845 | 2.75% | 1.03× | -10.62% | 0.791–1.250 |
| tree-sparse-four-threads | 1.567 | 1.749 | 10.39% | 1.12× | 0.99% | 0.963–1.051 |
| tree-sparse-line-count | 1.594 | 1.781 | 10.53% | 1.12× | -0.08% | 0.970–1.018 |
| tree-sparse-file-list | 1.092 | 1.145 | 4.67% | 1.05× | 0.45% | 0.978–1.040 |
| tree-dense-one-thread | 57.874 | 57.278 | -1.04% | 0.99× | 0.41% | 0.873–1.089 |
| tree-dense-four-threads | 57.134 | 59.926 | 4.66% | 1.05× | -0.37% | 0.966–1.047 |
| repo-fn-output | 2.202 | 2.200 | -0.10% | 1.00× | -2.53% | 0.986–1.106 |
| repo-fn-file-list | 1.360 | 1.327 | -2.46% | 0.98× | -0.54% | 0.961–1.066 |
| repo-fn-line-count | 1.479 | 1.542 | 4.07% | 1.04× | -2.45% | 0.948–1.057 |
| kujo-source-tree | 1.563 | 1.610 | 2.91% | 1.03× | 0.71% | 0.870–1.088 |
| tree-compressed-gzip | 1.578 | 2.129 | 25.85% | 1.35× | -1.97% | 0.956–1.098 |
| tree-compressed-zstd | 1.181 | 1.304 | 9.42% | 1.10× | 2.97% | 0.920–1.042 |
| fixed-pattern-file-1000 | 0.877 | 2.610 | 66.42% | 2.98× | -0.63% | 0.577–1.071 |
| fixed-pattern-file-10000 | 1.721 | 6.761 | 74.55% | 3.93× | -4.38% | 1.000–1.071 |
| source-tree-file-list | 1.282 | 1.402 | 8.58% | 1.09× | -2.63% | 0.980–1.070 |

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
| tree-one-thread | 1.177 | 1.046 | 1.275 | 0.865–0.990 |
| tree-sparse-one-thread | 3.233 | 2.703 | 3.062 | 0.784–0.896 |
| tree-sparse-four-threads | 1.786 | 1.631 | 1.909 | 0.847–0.945 |
| tree-sparse-line-count | 1.864 | 1.715 | 1.956 | 0.882–0.990 |
| kujo-source-tree | 1.602 | 1.488 | 1.633 | 0.920–1.006 |
| source-tree-file-list | 1.452 | 1.334 | 1.635 | 0.870–1.047 |
| tree-dense-four-threads | 58.698 | 58.179 | 59.793 | 0.951–1.023 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 120.254 | 18.907 |
| regular | kujo-rg | 120.660 | 18.831 |
| regular | bgrep | 129.020 | 22.504 |
| tmpfs | prior-kujo-rg | 12.814 | 12.703 |
| tmpfs | kujo-rg | 12.812 | 12.737 |
| tmpfs | bgrep | 16.742 | 16.650 |
| discard | prior-kujo-rg | 6.387 | 6.331 |
| discard | kujo-rg | 6.398 | 6.357 |
| discard | bgrep | 10.338 | 10.266 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.078 | 2.026 | 2.060 |
| common-prefixed-output | 18.519 | 18.529 | 22.062 |
| tree-one-thread | 0.822 | 0.813 | 0.865 |
| tree-sparse-one-thread | 2.188 | 2.199 | 2.436 |
| tree-sparse-four-threads | 3.500 | 3.483 | 3.952 |
| tree-sparse-line-count | 3.499 | 3.452 | 3.921 |
| tree-dense-one-thread | 8.009 | 8.127 | 9.523 |
| tree-dense-four-threads | 12.857 | 13.180 | 9.856 |
| repo-fn-output | 3.462 | 3.519 | 3.179 |
| repo-fn-file-list | 1.942 | 1.930 | 1.927 |
| kujo-source-tree | 1.457 | 1.512 | 1.555 |
| source-tree-file-list | 1.069 | 1.072 | 1.195 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.462 | 0.475 | 0.887 | 0.902 | 0.498 | 1.025 | 0.337 |
| large-literal | 1.937 | 1.945 | 2.794 | 2.754 | 1.974 | 2.757 | 3.592 |
| large-no-match | 2.114 | 1.976 | 2.855 | 2.811 | 2.220 | 2.921 | 5.290 |
| large-literals | 1.826 | 1.850 | 2.532 | 2.577 | 1.923 | 3.231 | 4.806 |
| large-regex | 1.906 | 1.859 | 2.776 | 2.701 | 2.028 | 2.566 | 1.540 |
| common-count-lines | 1.766 | 1.804 | 2.599 | 2.738 | 5.203 | 11.088 | 6.259 |
| common-output | 62.660 | 64.274 | 63.661 | 66.237 | 68.678 | 77.942 | 72.477 |
| common-prefixed-output | 130.029 | 132.474 | 133.475 | 130.018 | 136.195 | 157.302 | 149.870 |
| standard-input | 2.047 | 1.978 | 2.970 | 3.063 | 2.494 | 3.352 | 3.823 |
| tree-one-thread | 1.032 | 1.057 | 1.428 | 1.462 | 1.111 | 2.082 | 0.924 |
| tree-four-threads | 1.143 | 1.131 | 1.753 | 1.736 | 1.209 | 2.739 | — |
| tree-sparse-one-thread | 2.501 | 2.767 | 3.162 | 3.084 | 2.845 | 3.509 | 2.514 |
| tree-sparse-four-threads | 1.583 | 1.567 | 2.126 | 2.124 | 1.749 | 4.509 | — |
| tree-sparse-line-count | 1.592 | 1.594 | 2.164 | 2.113 | 1.781 | 4.367 | — |
| tree-sparse-file-list | 1.097 | 1.092 | 1.569 | 1.583 | 1.145 | 2.639 | — |
| tree-dense-one-thread | 58.111 | 57.874 | 56.871 | 55.530 | 57.278 | 66.927 | 64.671 |
| tree-dense-four-threads | 56.924 | 57.134 | 58.902 | 59.734 | 59.926 | 61.421 | — |
| repo-fn-output | 2.148 | 2.202 | 2.923 | 2.998 | 2.200 | 7.066 | 9.172 |
| repo-fn-file-list | 1.353 | 1.360 | 2.014 | 2.097 | 1.327 | 6.306 | 1.209 |
| repo-fn-line-count | 1.444 | 1.479 | 2.045 | 2.005 | 1.542 | 6.224 | — |
| kujo-source-tree | 1.574 | 1.563 | 2.191 | 2.234 | 1.610 | 4.640 | — |
| tree-compressed-gzip | 1.548 | 1.578 | 2.223 | 2.264 | 2.129 | 9.494 | — |
| tree-compressed-zstd | 1.217 | 1.181 | 1.839 | 1.844 | 1.304 | 10.708 | — |
| fixed-pattern-file-1000 | 0.871 | 0.877 | 1.702 | 1.649 | 2.610 | 4.626 | 0.913 |
| fixed-pattern-file-10000 | 1.648 | 1.721 | 2.427 | 2.458 | 6.761 | 11.707 | 4.581 |
| source-tree-file-list | 1.249 | 1.282 | 1.863 | 1.873 | 1.402 | 1.838 | 1.415 |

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

- [Raw standard CI benchmark](evidence/root-start-linux.json)
- [Raw controls and traces](evidence/root-start-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
