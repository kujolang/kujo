# Sparse literal and binary byte probe

[CI run 49839462130](https://github.com/kujolang/kujo/actions/runs/49839462130) compared
optimized `91a1ecd462b34aad2b8499b37727d97bea9bb8a8` with `1e9327a3d9b7f5d4beb17240682749f256ac66f4` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 24/26 | 26/26 | 13/17 |
| New Kujo rg | 23/26 | 26/26 | 11/17 |
| Prior kujo grep | 5/26 | 23/26 | 10/17 |
| New kujo grep | 5/26 | 23/26 | 10/17 |

Kujo rg gained `tree-dense-four-threads` and lost `large-literal`, `common-prefixed-output` against Blood
on this runner. Blood led or tied on `large-literal`, `common-output`, `common-prefixed-output`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.502 | 3.514 | 3.509 |
| tree-one-thread | 3.019 | 3.042 | 3.080 |
| common-prefixed-output | 63.468 | 90.934 | 75.178 |
| repo-fn-output | 4.381 | 4.388 | 4.584 |
| repo-fn-file-list | 3.044 | 3.107 | 3.133 |
| source-tree-file-list | 3.362 | 3.409 | 3.508 |
| tree-sparse-one-thread | 9.763 | 9.850 | 9.991 |
| tree-sparse-four-threads | 5.062 | 5.050 | 5.275 |
| tree-dense-four-threads | 44.853 | 24.966 | 26.424 |
| kujo-source-tree | 3.914 | 4.000 | 4.147 |

## Changes under test

The [first candidate](aligned-search-windows.md) lost three wins on its
own runner. This build restores the previous scan allocation and publication
thresholds and retains file-rule pruning. Both candidates compare against
the same previous commit. Scores always use a single runner.

For an x86-64 CPU with AVX2, a long binary/literal scan checks 256 bytes
at a time. An unsigned byte minimum of x and x XOR anchor is zero exactly
when x is zero or the anchor. A reduction across eight 32-byte vectors
rejects negative blocks. The first positive block and the tail use
memchr2 for exact order. The runtime feature check, bounded lane loads
and ordering received independent review. All other CPUs and inputs
under 4 KiB retain memchr2. The file read size, EOF semantics, binary
handling and matching rules are unchanged.

## Isolated probe measurements

Local Intel macOS, Rust 1.96 release and memchr 2.8.3. Each entry is the
median nanoseconds per search of a 65,536-byte buffer across six
alternating batches of 50,000 searches. The negative case fell by 23%.
An immediate hit costs about nine extra nanoseconds because the first
positive block must be searched again. These microbenchmarks measure
only the probe, separately from the scored CI workloads.

| First anchor offset | memchr2 ns | New probe ns |
| --- | ---: | ---: |
| 0 | 7.83 | 16.71 |
| 4095 | 88.47 | 79.72 |
| 32768 | 738.41 | 574.62 |
| 65535 | 1716.12 | 1343.24 |
| Absent | 1694.45 | 1297.97 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 3.180 | 2.929 | 2.973 | 0.906–0.930 |
| tree-sparse-one-thread | 11.937 | 10.470 | 10.834 | 0.866–0.881 |
| tree-sparse-four-threads | 5.497 | 5.067 | 5.314 | 0.911–0.937 |
| tree-sparse-line-count | 5.692 | 5.326 | 5.572 | 0.918–0.952 |
| kujo-source-tree | 4.115 | 3.924 | 4.045 | 0.933–0.966 |
| source-tree-file-list | 3.680 | 3.397 | 3.611 | 0.911–0.937 |
| tree-dense-four-threads | 29.151 | 43.018 | 26.626 | 0.879–1.888 |

## Interpretation

The local probe gain did not translate into an end-to-end large literal
win. The gap was about 5 µs. The separate replay also placed Kujo behind
by about 3 µs. Serial tree and repository output beat Blood, but the
prior executable also beat Blood on both. There is no isolated causal
claim for these wins.

The regular-file prefixed result had a median of 90.934 ms against
75.178 ms for Blood. Median CPU time was lower at 53.407 vs 57.035 ms.
The sink replay also shows the different ranking for tmpfs and discard.
The [next trial](repeated-records.md) targets dense line processing
while retaining the same scored output sink.

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 84.128 | 50.878 |
| regular | kujo-rg | 86.992 | 50.621 |
| regular | bgrep | 54.993 | 54.643 |
| tmpfs | prior-kujo-rg | 32.811 | 32.535 |
| tmpfs | kujo-rg | 32.858 | 32.582 |
| tmpfs | bgrep | 37.229 | 37.014 |
| discard | prior-kujo-rg | 13.576 | 13.415 |
| discard | kujo-rg | 13.594 | 13.464 |
| discard | bgrep | 18.024 | 17.871 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.483 | 3.544 | 3.500 |
| common-prefixed-output | 50.381 | 50.994 | 54.675 |
| tree-one-thread | 2.830 | 2.768 | 2.844 |
| tree-sparse-one-thread | 10.113 | 10.166 | 10.278 |
| tree-sparse-four-threads | 14.535 | 14.482 | 14.791 |
| tree-sparse-line-count | 14.873 | 14.834 | 15.110 |
| tree-dense-one-thread | 22.721 | 22.625 | 24.591 |
| tree-dense-four-threads | 34.017 | 33.805 | 24.654 |
| repo-fn-output | 8.706 | 8.722 | 8.218 |
| repo-fn-file-list | 5.168 | 5.192 | 4.823 |
| kujo-source-tree | 3.714 | 3.734 | 3.906 |
| source-tree-file-list | 3.138 | 3.135 | 3.312 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.387 | 1.395 | 2.688 | 2.680 | 1.426 | 2.493 | 0.964 |
| large-literal | 3.502 | 3.514 | 4.959 | 4.998 | 3.509 | 5.266 | 5.527 |
| large-no-match | 3.425 | 3.444 | 4.925 | 4.903 | 3.683 | 5.162 | 7.684 |
| large-literals | 3.786 | 3.788 | 5.402 | 5.394 | 3.957 | 6.111 | 9.144 |
| large-regex | 3.882 | 3.969 | 5.486 | 5.471 | 4.114 | 5.431 | 3.085 |
| common-count-lines | 6.180 | 6.223 | 7.746 | 7.764 | 8.192 | 22.677 | 11.279 |
| common-output | 36.086 | 32.294 | 30.369 | 29.608 | 31.368 | 50.810 | 41.708 |
| common-prefixed-output | 63.468 | 90.934 | 89.197 | 73.797 | 75.178 | 132.825 | 90.531 |
| standard-input | 3.691 | 3.705 | 5.223 | 5.231 | 4.107 | 5.417 | 5.786 |
| tree-one-thread | 3.019 | 3.042 | 4.445 | 4.492 | 3.080 | 6.471 | 2.693 |
| tree-four-threads | 2.632 | 2.648 | 4.041 | 4.005 | 2.688 | 6.983 | — |
| tree-sparse-one-thread | 9.763 | 9.850 | 11.208 | 11.205 | 9.991 | 13.184 | 10.084 |
| tree-sparse-four-threads | 5.062 | 5.050 | 6.468 | 6.477 | 5.275 | 9.169 | — |
| tree-sparse-line-count | 5.103 | 5.147 | 6.509 | 6.499 | 5.280 | 9.061 | — |
| tree-sparse-file-list | 2.565 | 2.647 | 3.948 | 3.937 | 2.716 | 5.475 | — |
| tree-dense-one-thread | 24.938 | 24.965 | 27.424 | 32.000 | 27.408 | 48.565 | 40.510 |
| tree-dense-four-threads | 44.853 | 24.966 | 26.302 | 26.583 | 26.424 | 47.980 | — |
| repo-fn-output | 4.381 | 4.388 | 5.907 | 5.913 | 4.584 | 12.282 | 13.580 |
| repo-fn-file-list | 3.044 | 3.107 | 4.687 | 4.634 | 3.133 | 11.338 | 3.091 |
| repo-fn-line-count | 3.342 | 3.389 | 4.907 | 4.940 | 3.803 | 11.670 | — |
| kujo-source-tree | 3.914 | 4.000 | 5.418 | 5.440 | 4.147 | 9.859 | — |
| tree-compressed-gzip | 3.374 | 3.280 | 4.868 | 4.714 | 3.912 | 19.606 | — |
| tree-compressed-zstd | 2.624 | 2.759 | 4.167 | 4.187 | 2.761 | 28.934 | — |
| fixed-pattern-file-1000 | 1.926 | 1.980 | 3.330 | 3.342 | 5.742 | 9.040 | 1.898 |
| fixed-pattern-file-10000 | 5.771 | 5.798 | 7.348 | 7.314 | 16.516 | 25.276 | 10.617 |
| source-tree-file-list | 3.362 | 3.409 | 4.704 | 4.749 | 3.508 | 4.573 | 3.472 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 247 | 0 | 0 | success |
| linux-x64 | 247 | 0 | 0 | success |
| macos-arm64 | 234 | 0 | 1 | success |
| macos-x64 | 234 | 0 | 1 | success |
| windows-x64 | 230 | 0 | 3 | success |

Two new Linux cases cover mixed directory-only and nested file rules
and parallel output sizes around the batch boundaries. The general
walker control passed 247 cases. The unit gate checks
all 256 anchor values, unaligned starts, block tails, first-hit order, decoder chunks,
append visibility, BOM detection, spilling and count behavior.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-qualify-aligned-search-buffers-and-file-rule-pruning-against-blood-001`.

- [Raw standard CI benchmark](evidence/sparse-byte-probe-linux.json)
- [Raw controls and traces](evidence/sparse-byte-probe-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
