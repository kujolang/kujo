# Bulk input alignment and directory allocation reuse

[CI run 49958607792](https://github.com/kujolang/kujo/actions/runs/49958607792) compared
optimized `fdcdf16a613fa7ad27b1b19d7c0a4e99798ece38` with `68f23cf10b6c106e8d021a78d11fdd4572e51b85` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 21/26 | 26/26 | 14/17 |
| New Kujo rg | 24/26 | 26/26 | 14/17 |
| Prior kujo grep | 7/26 | 21/26 | 10/17 |
| New kujo grep | 6/26 | 21/26 | 10/17 |

Kujo rg gained `large-literal`, `large-literals`, `large-regex` and lost none against Blood
on this runner. Blood led or tied on `tree-sparse-one-thread`, `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.569 | 3.194 | 3.342 |
| large-no-match | 3.399 | 3.069 | 3.443 |
| large-regex | 3.799 | 3.570 | 3.760 |
| common-count-lines | 3.919 | 3.818 | 7.442 |
| repo-fn-output | 3.775 | 3.763 | 3.775 |
| repo-fn-file-list | 2.733 | 2.722 | 2.721 |
| tree-compressed-zstd | 2.314 | 2.382 | 2.418 |
| tree-four-threads | 2.330 | 2.302 | 2.399 |

## Changes under test

The [previous qualification](aligned-anchor-probes.md) lost large literal
and four-thread tree searches by less than 20 microseconds each.
This run tests two allocation changes against that build.

The Unix bulk reader reserves up to 4095 extra bytes per participating
worker. It selects a 4096-aligned destination inside the initialized
allocation. Ordinary reads still get exactly their original capacity.
The input offset, overlap, EOF reads, logical chunks and decoder fallback
are unchanged. Alignment does not depend on the operating system page size.

Parallel traversal drains the directory entries used to discover ignore
rules and retains only the empty vector for the worker's next directory.
Allocations above 256 slots are released. Entries, errors and ignore rules
are never reused. The no-ignore streaming path is unchanged.
Tests cover switching buffer sizes and conflicting ignore rules across
siblings with one and four workers. No new unsafe code or dependencies.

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
| repo-fn-output | 389 / 18 | 389 / 17 | 4 / 204 |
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

Large literal, negative and regex searches saved 10.50%, 9.71% and 6.03% against prior Kujo on this runner. The four-thread tree interval includes parity. Single-thread sparse search and repository filename search trail Blood by under 0.5%. The four-thread sparse case took 1.72% longer than prior Kujo. Only the two pattern-file cases saved at least 50% against Blood.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.139 | 1.192 | 4.41% | 1.05× | 1.73% | 0.949–1.043 |
| large-literal | 3.194 | 3.342 | 4.43% | 1.05× | 10.50% | 0.841–0.941 |
| large-no-match | 3.069 | 3.443 | 10.86% | 1.12× | 9.71% | 0.849–0.983 |
| large-literals | 3.511 | 3.604 | 2.59% | 1.03× | 5.19% | 0.887–1.012 |
| large-regex | 3.570 | 3.760 | 5.05% | 1.05× | 6.03% | 0.893–0.965 |
| common-count-lines | 3.818 | 7.442 | 48.70% | 1.95× | 2.59% | 0.935–1.004 |
| common-output | 76.047 | 80.799 | 5.88% | 1.06× | -1.13% | 0.961–1.039 |
| common-prefixed-output | 148.935 | 158.987 | 6.32% | 1.07× | 0.08% | 0.997–1.066 |
| standard-input | 4.095 | 4.429 | 7.55% | 1.08× | 0.10% | 0.972–1.028 |
| tree-one-thread | 2.701 | 2.791 | 3.24% | 1.03× | -0.14% | 0.990–1.059 |
| tree-four-threads | 2.302 | 2.399 | 4.05% | 1.04× | 1.22% | 0.974–1.029 |
| tree-sparse-one-thread | 9.885 | 9.839 | -0.46% | 1.00× | -0.12% | 0.981–1.017 |
| tree-sparse-four-threads | 4.565 | 4.639 | 1.58% | 1.02× | -1.72% | 1.001–1.031 |
| tree-sparse-line-count | 4.418 | 4.566 | 3.23% | 1.03× | 1.15% | 0.945–1.014 |
| tree-sparse-file-list | 2.206 | 2.257 | 2.25% | 1.02× | 0.13% | 0.957–1.023 |
| tree-dense-one-thread | 61.068 | 67.100 | 8.99% | 1.10× | 2.59% | 0.949–1.046 |
| tree-dense-four-threads | 65.757 | 66.662 | 1.36% | 1.01× | -0.93% | 0.977–1.072 |
| repo-fn-output | 3.763 | 3.775 | 0.34% | 1.00× | 0.33% | 0.985–1.035 |
| repo-fn-file-list | 2.722 | 2.721 | -0.05% | 1.00× | 0.38% | 0.975–1.039 |
| repo-fn-line-count | 3.027 | 3.234 | 6.40% | 1.07× | -1.37% | 0.976–1.038 |
| kujo-source-tree | 3.628 | 3.741 | 3.02% | 1.03× | 0.21% | 0.975–1.013 |
| tree-compressed-gzip | 2.848 | 3.494 | 18.48% | 1.23× | 2.32% | 0.916–1.010 |
| tree-compressed-zstd | 2.382 | 2.418 | 1.47% | 1.01× | -2.95% | 0.930–1.075 |
| fixed-pattern-file-1000 | 1.651 | 4.986 | 66.89% | 3.02× | -4.77% | 0.996–1.077 |
| fixed-pattern-file-10000 | 2.941 | 13.210 | 77.74% | 4.49× | 0.58% | 0.955–1.047 |
| source-tree-file-list | 3.148 | 3.367 | 6.49% | 1.07× | 0.36% | 0.967–1.028 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 3.027 | 2.816 | 2.920 | 0.882–0.970 |
| tree-sparse-one-thread | 10.792 | 9.777 | 9.602 | 0.886–0.918 |
| tree-sparse-four-threads | 4.740 | 4.359 | 4.568 | 0.904–0.947 |
| tree-sparse-line-count | 4.715 | 4.466 | 4.628 | 0.925–0.969 |
| kujo-source-tree | 4.028 | 3.881 | 3.970 | 0.946–1.009 |
| source-tree-file-list | 3.320 | 3.124 | 3.265 | 0.904–0.968 |
| tree-dense-four-threads | 63.579 | 64.097 | 67.061 | 0.982–1.027 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 138.883 | 40.329 |
| regular | kujo-rg | 139.062 | 39.806 |
| regular | bgrep | 148.373 | 47.027 |
| tmpfs | prior-kujo-rg | 24.410 | 24.181 |
| tmpfs | kujo-rg | 24.148 | 23.896 |
| tmpfs | bgrep | 31.279 | 31.063 |
| discard | prior-kujo-rg | 8.097 | 7.993 |
| discard | kujo-rg | 7.831 | 7.690 |
| discard | bgrep | 15.244 | 15.080 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 4.189 | 3.641 | 3.886 |
| large-no-match | 3.997 | 3.737 | 3.993 |
| large-regex | 4.465 | 4.258 | 4.403 |
| common-prefixed-output | 38.432 | 38.507 | 45.546 |
| tree-one-thread | 2.366 | 2.370 | 2.444 |
| tree-four-threads | 3.787 | 3.747 | 3.595 |
| tree-sparse-one-thread | 9.470 | 9.461 | 9.467 |
| tree-sparse-four-threads | 12.355 | 12.425 | 12.354 |
| tree-sparse-line-count | 12.579 | 12.623 | 12.474 |
| tree-dense-one-thread | 17.817 | 17.836 | 20.802 |
| tree-dense-four-threads | 25.618 | 25.498 | 21.224 |
| repo-fn-output | 6.784 | 6.829 | 6.510 |
| repo-fn-file-list | 4.335 | 4.432 | 4.142 |
| kujo-source-tree | 3.606 | 3.578 | 3.667 |
| tree-compressed-zstd | 3.496 | 3.439 | 2.134 |
| source-tree-file-list | 2.868 | 2.919 | 3.103 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.159 | 1.139 | 2.244 | 2.311 | 1.192 | 2.077 | 0.789 |
| large-literal | 3.569 | 3.194 | 5.037 | 4.815 | 3.342 | 4.502 | 5.293 |
| large-no-match | 3.399 | 3.069 | 4.962 | 4.636 | 3.443 | 4.411 | 7.150 |
| large-literals | 3.703 | 3.511 | 5.163 | 5.078 | 3.604 | 5.395 | 8.060 |
| large-regex | 3.799 | 3.570 | 5.401 | 5.053 | 3.760 | 4.652 | 3.031 |
| common-count-lines | 3.919 | 3.818 | 5.513 | 5.179 | 7.442 | 15.725 | 9.141 |
| common-output | 75.200 | 76.047 | 76.701 | 74.066 | 80.799 | 94.844 | 90.894 |
| common-prefixed-output | 149.059 | 148.935 | 149.171 | 149.088 | 158.987 | 188.935 | 185.890 |
| standard-input | 4.099 | 4.095 | 5.562 | 5.640 | 4.429 | 5.701 | 6.011 |
| tree-one-thread | 2.697 | 2.701 | 4.080 | 4.168 | 2.791 | 5.769 | 2.455 |
| tree-four-threads | 2.330 | 2.302 | 3.697 | 3.742 | 2.399 | 6.106 | — |
| tree-sparse-one-thread | 9.872 | 9.885 | 11.255 | 11.346 | 9.839 | 13.139 | 10.072 |
| tree-sparse-four-threads | 4.488 | 4.565 | 5.929 | 5.998 | 4.639 | 8.423 | — |
| tree-sparse-line-count | 4.470 | 4.418 | 5.854 | 5.826 | 4.566 | 8.092 | — |
| tree-sparse-file-list | 2.209 | 2.206 | 3.452 | 3.485 | 2.257 | 4.225 | — |
| tree-dense-one-thread | 62.694 | 61.068 | 65.930 | 61.170 | 67.100 | 80.273 | 76.746 |
| tree-dense-four-threads | 65.150 | 65.757 | 64.358 | 67.318 | 66.662 | 68.699 | — |
| repo-fn-output | 3.775 | 3.763 | 5.242 | 5.265 | 3.775 | 10.622 | 12.282 |
| repo-fn-file-list | 2.733 | 2.722 | 4.159 | 4.170 | 2.721 | 10.022 | 2.895 |
| repo-fn-line-count | 2.986 | 3.027 | 4.526 | 4.487 | 3.234 | 10.350 | — |
| kujo-source-tree | 3.635 | 3.628 | 5.020 | 5.113 | 3.741 | 8.780 | — |
| tree-compressed-gzip | 2.916 | 2.848 | 4.293 | 4.356 | 3.494 | 17.356 | — |
| tree-compressed-zstd | 2.314 | 2.382 | 3.779 | 3.671 | 2.418 | 24.028 | — |
| fixed-pattern-file-1000 | 1.576 | 1.651 | 2.953 | 2.952 | 4.986 | 7.828 | 1.730 |
| fixed-pattern-file-10000 | 2.958 | 2.941 | 4.277 | 4.329 | 13.210 | 20.665 | 9.033 |
| source-tree-file-list | 3.160 | 3.148 | 4.599 | 4.577 | 3.367 | 4.331 | 3.239 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 83 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-qualify-bulk-alignment-and-directory-scratch-reuse-001`.

- [Raw standard CI benchmark](evidence/aligned-bulk-buffers-linux.json)
- [Raw controls and traces](evidence/aligned-bulk-buffers-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
