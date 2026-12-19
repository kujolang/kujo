# Reusing literal matches across repeated records

[CI run 49846384496](https://github.com/kujolang/kujo/actions/runs/49846384496) compared
optimized `c395972b29cfc7507a3c2c29a02129732d3f6235` with `1e9327a3d9b7f5d4beb17240682749f256ac66f4` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 13/17 |
| New Kujo rg | 26/26 | 26/26 | 13/17 |
| Prior kujo grep | 8/26 | 25/26 | 10/17 |
| New kujo grep | 5/26 | 25/26 | 10/17 |

Kujo rg gained `large-regex` and lost none against Blood
on this runner. Blood led or tied on none.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.658 | 1.622 | 1.682 |
| tree-one-thread | 1.034 | 1.046 | 1.097 |
| common-prefixed-output | 129.951 | 132.033 | 137.865 |
| repo-fn-output | 1.937 | 1.924 | 2.009 |
| repo-fn-file-list | 1.327 | 1.315 | 1.349 |
| source-tree-file-list | 1.208 | 1.196 | 1.361 |
| tree-sparse-one-thread | 2.492 | 2.516 | 2.937 |
| tree-sparse-four-threads | 1.720 | 1.718 | 1.922 |
| tree-dense-four-threads | 59.331 | 56.679 | 59.994 |
| kujo-source-tree | 1.523 | 1.501 | 1.551 |

## Changes under test

The earlier [buffer trial](aligned-search-windows.md) scored 22/26
and the [AVX2 byte probe](sparse-byte-probe.md) scored 23/26 against
Blood on their respective runners. This trial retains file-rule pruning
and the runtime-dispatched byte probe. It also checks whether a matched
record starts a sequence of identical complete records, as in repetitive
logs. These builds share a baseline. Compare each candidate against
the prior executable on its own runner.

The scanner checks each extension of the run by comparing bytes against
an already verified prefix. A mismatch resumes ordinary matching. Count
mode can add the number of complete copies directly. Plain output
respects the maximum output group length. Numbered output still visits
each record with its own line and byte offset. Partial tails, gaps, binary
detection, transform cleanup and EOF checks stay on the existing paths.
Unique lines and sparse input cannot assume a gain from this change.

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.080 | 1.009 | 1.081 | 0.881–0.989 |
| tree-sparse-one-thread | 2.648 | 2.254 | 2.563 | 0.837–0.868 |
| tree-sparse-four-threads | 1.683 | 1.622 | 1.800 | 0.918–0.993 |
| tree-sparse-line-count | 1.602 | 1.456 | 1.638 | 0.888–0.938 |
| kujo-source-tree | 1.574 | 1.466 | 1.522 | 0.889–1.390 |
| source-tree-file-list | 1.281 | 1.188 | 1.386 | 0.893–0.958 |
| tree-dense-four-threads | 58.488 | 57.216 | 60.689 | 0.907–1.003 |

## How strong is the sweep?

The scored standalone executable won all 26 wall-clock medians. We
recomputed each median directly from the raw trials. The geometric mean
of Kujo/Blood wall ratios was 0.824. This result is specific to this
Linux runner and workload mix. Built-in kujo grep scored 5/26 against
Blood and has substantially higher startup costs.

The candidate was faster than the prior Kujo rg on 20 of 26 cases.
Repeated matching lines were the clearest gain. Dense count time fell
from 3.650 to 1.801 ms. The synthetic input contains thousands of
identical adjacent lines. Unique text cannot reuse those matches.
Prefixed output and single-threaded dense tree wall time regressed
versus prior Kujo even though the candidate beat Blood on both.
Prefixed output CPU time improved in the discard and tmpfs replays.

For each scored case we also resampled the 11 interleaved rounds
10,000 times with replacement (Python random.Random seed 36120 per
case). The central 95% interval for the ratio of wall medians was
strictly below one on 18 cases. These are descriptive intervals without
a multiple-comparison adjustment. The walker control separately timed
the production executable in its baseline slot. It won 25/26 there,
losing large literal by about 31 µs. That run is excluded from scoring.
Neither a repeatable sweep on every machine nor a general speedup for
every type of data has been established.

| Workload | Scored time saving vs Blood | Kujo/Blood interval | Control default ms | Control Blood ms |
| --- | ---: | ---: | ---: | ---: |
| startup | 8.61% | 0.864–0.982 | 0.467 | 0.479 |
| large-literal | 3.58% | 0.692–1.035 | 1.677 | 1.646 |
| large-no-match | 11.58% | 0.839–0.923 | 1.415 | 1.655 |
| large-literals | 10.97% | 0.871–0.945 | 1.769 | 1.881 |
| large-regex | 6.73% | 0.878–1.008 | 1.846 | 1.986 |
| common-count-lines | 65.85% | 0.337–0.362 | 1.719 | 5.145 |
| common-output | 12.60% | 0.831–1.048 | 60.226 | 64.369 |
| common-prefixed-output | 4.23% | 0.944–0.961 | 129.961 | 130.910 |
| standard-input | 16.01% | 0.803–0.876 | 1.746 | 1.974 |
| tree-one-thread | 4.60% | 0.912–0.981 | 1.009 | 1.081 |
| tree-four-threads | 5.28% | 0.917–0.976 | 1.016 | 1.103 |
| tree-sparse-one-thread | 14.32% | 0.749–1.025 | 2.254 | 2.563 |
| tree-sparse-four-threads | 10.58% | 0.881–0.922 | 1.622 | 1.800 |
| tree-sparse-line-count | 11.86% | 0.862–0.904 | 1.456 | 1.638 |
| tree-sparse-file-list | 4.07% | 0.937–0.997 | 1.054 | 1.132 |
| tree-dense-one-thread | 1.28% | 0.968–1.069 | 55.861 | 59.815 |
| tree-dense-four-threads | 5.52% | 0.913–1.010 | 57.216 | 60.689 |
| repo-fn-output | 4.24% | 0.916–0.995 | 1.915 | 2.108 |
| repo-fn-file-list | 2.49% | 0.917–1.029 | 1.237 | 1.318 |
| repo-fn-line-count | 8.84% | 0.874–0.934 | 1.498 | 1.748 |
| kujo-source-tree | 3.27% | 0.936–0.991 | 1.466 | 1.522 |
| tree-compressed-gzip | 28.30% | 0.650–0.743 | 1.462 | 1.982 |
| tree-compressed-zstd | 4.17% | 0.908–1.075 | 1.148 | 1.315 |
| fixed-pattern-file-1000 | 61.73% | 0.371–0.419 | 0.840 | 2.257 |
| fixed-pattern-file-10000 | 59.93% | 0.383–0.411 | 2.616 | 6.611 |
| source-tree-file-list | 12.15% | 0.862–0.942 | 1.188 | 1.386 |

An independent review of c395972b checked record widths, progression,
partial tails, line numbering, offsets and early visitor stops. The
reviewer also recomputed all scored medians from the raw samples and
confirmed both sweeps with zero recorded output deviations.

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 120.023 | 18.997 |
| regular | kujo-rg | 120.048 | 18.260 |
| regular | bgrep | 128.210 | 20.687 |
| tmpfs | prior-kujo-rg | 12.767 | 12.662 |
| tmpfs | kujo-rg | 11.588 | 11.504 |
| tmpfs | bgrep | 15.219 | 15.099 |
| discard | prior-kujo-rg | 6.745 | 6.710 |
| discard | kujo-rg | 5.436 | 5.406 |
| discard | bgrep | 9.117 | 9.068 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.311 | 1.291 | 1.283 |
| common-prefixed-output | 18.774 | 17.448 | 20.772 |
| tree-one-thread | 0.815 | 0.802 | 0.875 |
| tree-sparse-one-thread | 2.139 | 2.136 | 2.410 |
| tree-sparse-four-threads | 3.517 | 3.507 | 3.976 |
| tree-sparse-line-count | 3.590 | 3.584 | 4.035 |
| tree-dense-one-thread | 8.056 | 7.564 | 9.492 |
| tree-dense-four-threads | 12.747 | 11.539 | 9.136 |
| repo-fn-output | 3.160 | 3.124 | 2.902 |
| repo-fn-file-list | 1.757 | 1.761 | 1.706 |
| kujo-source-tree | 1.258 | 1.256 | 1.324 |
| source-tree-file-list | 1.008 | 1.000 | 1.164 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.476 | 0.472 | 0.871 | 0.866 | 0.517 | 1.031 | 0.342 |
| large-literal | 1.658 | 1.622 | 2.534 | 2.537 | 1.682 | 2.623 | 3.431 |
| large-no-match | 1.431 | 1.452 | 2.208 | 2.210 | 1.642 | 2.330 | 4.796 |
| large-literals | 1.865 | 1.834 | 2.721 | 2.750 | 2.060 | 3.277 | 4.787 |
| large-regex | 2.136 | 1.980 | 3.015 | 2.931 | 2.123 | 2.862 | 1.655 |
| common-count-lines | 3.650 | 1.801 | 4.436 | 2.635 | 5.273 | 11.270 | 6.352 |
| common-output | 63.736 | 61.700 | 62.945 | 66.118 | 70.595 | 78.813 | 74.670 |
| common-prefixed-output | 129.951 | 132.033 | 132.522 | 129.936 | 137.865 | 159.634 | 152.107 |
| standard-input | 1.685 | 1.625 | 2.477 | 2.501 | 1.934 | 2.780 | 3.481 |
| tree-one-thread | 1.034 | 1.046 | 1.471 | 1.462 | 1.097 | 2.095 | 0.942 |
| tree-four-threads | 1.094 | 1.059 | 1.594 | 1.538 | 1.118 | 2.575 | — |
| tree-sparse-one-thread | 2.492 | 2.516 | 3.022 | 3.072 | 2.937 | 3.711 | 2.717 |
| tree-sparse-four-threads | 1.720 | 1.718 | 2.199 | 2.201 | 1.922 | 4.207 | — |
| tree-sparse-line-count | 1.692 | 1.687 | 2.210 | 2.253 | 1.914 | 4.591 | — |
| tree-sparse-file-list | 1.157 | 1.137 | 1.634 | 1.618 | 1.185 | 3.591 | — |
| tree-dense-one-thread | 55.845 | 58.848 | 57.185 | 60.326 | 59.612 | 67.518 | 65.665 |
| tree-dense-four-threads | 59.331 | 56.679 | 57.559 | 60.151 | 59.994 | 62.347 | — |
| repo-fn-output | 1.937 | 1.924 | 2.526 | 2.554 | 2.009 | 6.645 | 9.258 |
| repo-fn-file-list | 1.327 | 1.315 | 1.894 | 1.879 | 1.349 | 6.064 | 1.255 |
| repo-fn-line-count | 1.467 | 1.438 | 2.016 | 2.011 | 1.577 | 6.265 | — |
| kujo-source-tree | 1.523 | 1.501 | 1.979 | 1.961 | 1.551 | 4.587 | — |
| tree-compressed-gzip | 1.463 | 1.469 | 2.023 | 2.066 | 2.049 | 9.345 | — |
| tree-compressed-zstd | 1.152 | 1.124 | 1.692 | 1.662 | 1.173 | 10.929 | — |
| fixed-pattern-file-1000 | 0.904 | 0.881 | 1.310 | 1.345 | 2.303 | 4.095 | 0.906 |
| fixed-pattern-file-10000 | 2.684 | 2.556 | 3.169 | 3.108 | 6.380 | 11.156 | 4.509 |
| source-tree-file-list | 1.208 | 1.196 | 1.621 | 1.614 | 1.361 | 1.704 | 1.425 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 247 | 0 | 0 | success |
| linux-x64 | 247 | 0 | 0 | success |
| macos-arm64 | 234 | 0 | 1 | success |
| macos-x64 | 234 | 0 | 1 | success |
| windows-x64 | 230 | 0 | 3 | success |

An isolated Intel macOS search module harness passed all 68 tests. The new
regression compares counts, emitted bytes, line numbers and offsets with
ordinary scanning across gaps, partial tails and different capacities.
Two new Linux cases cover mixed directory-only and nested file rules
and parallel output sizes around the batch boundaries. The general
walker control passed 247 cases. The unit gate checks
all 256 anchor values, unaligned starts, block tails, first-hit order, decoder chunks,
append visibility, BOM detection, spilling and count behavior.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-qualify-aligned-search-buffers-and-file-rule-pruning-against-blood-001`.

- [Raw standard CI benchmark](evidence/repeated-records-linux.json)
- [Raw controls and traces](evidence/repeated-records-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
