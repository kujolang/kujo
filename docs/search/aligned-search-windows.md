# Scan window alignment, file rule pruning and output batches

[CI run 49832685628](https://github.com/kujolang/kujo/actions/runs/49832685628) compared
optimized `38ab66d28de3b7f88c5ab293a529275102ccf350` with `1e9327a3d9b7f5d4beb17240682749f256ac66f4` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 13/17 |
| New Kujo rg | 22/26 | 25/26 | 13/17 |
| Prior kujo grep | 6/26 | 24/26 | 9/17 |
| New kujo grep | 7/26 | 23/26 | 10/17 |

Kujo rg gained none and lost `common-prefixed-output`, `tree-dense-one-thread`, `tree-compressed-zstd` against Blood
on this runner. Blood led or tied on `large-literal`, `common-prefixed-output`, `tree-dense-one-thread`, `tree-compressed-zstd`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.627 | 3.661 | 3.589 |
| tree-one-thread | 2.959 | 2.963 | 3.011 |
| common-prefixed-output | 66.676 | 87.524 | 73.468 |
| repo-fn-output | 4.300 | 4.465 | 4.519 |
| repo-fn-file-list | 3.022 | 3.004 | 3.091 |
| source-tree-file-list | 3.249 | 3.271 | 3.478 |
| tree-sparse-one-thread | 10.100 | 10.047 | 10.248 |
| tree-sparse-four-threads | 5.130 | 5.069 | 5.302 |
| tree-dense-four-threads | 24.835 | 39.217 | 40.576 |
| kujo-source-tree | 3.883 | 3.909 | 4.045 |

## Changes under test

* Linux workers align the reusable input window on a 4 KiB boundary.
  Padding costs at most 4,095 bytes per worker. The reader retains the
  original 64 KiB payload and BOM probe, binary boundaries and EOF reads.
* The ignore chain remembers whether any inherited, explicit, local or
  global rule can match a file. Directory-only rules still prune directories.
  File types and override globs still apply.
* Parallel normal output groups complete small file results up to a
  64 KiB publication threshold. Large files retain the spill path.
  Counts and filename lists keep their previous threshold.

These changes are measured as one candidate. The walker control below
does not isolate the cost of alignment or output publication.

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 3.212 | 2.942 | 3.083 | 0.899–0.938 |
| tree-sparse-one-thread | 11.518 | 10.119 | 10.341 | 0.864–0.913 |
| tree-sparse-four-threads | 5.404 | 4.979 | 5.174 | 0.912–0.929 |
| tree-sparse-line-count | 5.552 | 5.103 | 5.307 | 0.886–0.944 |
| kujo-source-tree | 4.062 | 3.839 | 4.036 | 0.932–0.963 |
| source-tree-file-list | 3.563 | 3.339 | 3.559 | 0.917–0.948 |
| tree-dense-four-threads | 24.796 | 39.895 | 28.639 | 0.735–1.806 |

## Decision

The combined candidate fell from 25 wins to 22. Large literal time
increased from 3.627 to 3.661 ms. Repository output slowed from 4.300 to
4.465 ms even though both beat Blood. Prefixed output and dense tree
wall times were particularly variable. The separate prefixed replay
reversed the ordering. These results do not isolate a cause for those
swings. The [follow-up](sparse-byte-probe.md) restores the previous
buffer allocation and publication policy in ee615a79. It retains the
directory-only rule shortcut and both regression fixtures.

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 66.685 | 49.795 |
| regular | kujo-rg | 54.696 | 50.557 |
| regular | bgrep | 91.422 | 54.741 |
| tmpfs | prior-kujo-rg | 32.497 | 32.303 |
| tmpfs | kujo-rg | 32.699 | 32.531 |
| tmpfs | bgrep | 36.901 | 36.615 |
| discard | prior-kujo-rg | 13.383 | 13.258 |
| discard | kujo-rg | 13.526 | 13.382 |
| discard | bgrep | 17.897 | 17.773 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.538 | 3.558 | 3.481 |
| common-prefixed-output | 49.793 | 49.407 | 54.347 |
| tree-one-thread | 2.674 | 2.655 | 2.724 |
| tree-sparse-one-thread | 9.837 | 9.681 | 9.851 |
| tree-sparse-four-threads | 14.282 | 14.266 | 14.430 |
| tree-sparse-line-count | 14.428 | 14.462 | 14.656 |
| tree-dense-one-thread | 22.828 | 22.691 | 24.652 |
| tree-dense-four-threads | 34.034 | 34.298 | 25.136 |
| repo-fn-output | 8.646 | 9.090 | 8.074 |
| repo-fn-file-list | 5.142 | 5.188 | 4.808 |
| kujo-source-tree | 3.601 | 3.617 | 3.830 |
| source-tree-file-list | 3.140 | 3.136 | 3.302 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.342 | 1.357 | 2.598 | 2.522 | 1.377 | 2.445 | 0.951 |
| large-literal | 3.627 | 3.661 | 5.100 | 5.277 | 3.589 | 5.322 | 5.672 |
| large-no-match | 3.343 | 3.389 | 4.802 | 4.857 | 3.627 | 5.058 | 7.580 |
| large-literals | 3.947 | 3.936 | 5.465 | 5.475 | 4.094 | 6.160 | 9.354 |
| large-regex | 4.167 | 4.127 | 5.620 | 5.686 | 4.299 | 5.665 | 3.284 |
| common-count-lines | 6.546 | 6.544 | 7.972 | 8.201 | 8.399 | 23.091 | 11.574 |
| common-output | 29.989 | 30.669 | 31.026 | 31.191 | 32.615 | 52.064 | 45.291 |
| common-prefixed-output | 66.676 | 87.524 | 89.743 | 56.474 | 73.468 | 133.040 | 89.577 |
| standard-input | 3.608 | 3.619 | 5.052 | 5.100 | 3.964 | 5.220 | 5.737 |
| tree-one-thread | 2.959 | 2.963 | 4.326 | 4.330 | 3.011 | 6.344 | 2.627 |
| tree-four-threads | 2.649 | 2.617 | 4.037 | 4.129 | 2.681 | 6.083 | — |
| tree-sparse-one-thread | 10.100 | 10.047 | 11.400 | 11.547 | 10.248 | 13.658 | 10.370 |
| tree-sparse-four-threads | 5.130 | 5.069 | 6.532 | 6.452 | 5.302 | 9.320 | — |
| tree-sparse-line-count | 5.068 | 5.096 | 6.378 | 6.366 | 5.289 | 9.235 | — |
| tree-sparse-file-list | 2.582 | 2.541 | 3.892 | 3.940 | 2.693 | 4.704 | — |
| tree-dense-one-thread | 25.870 | 34.537 | 28.821 | 27.465 | 29.543 | 40.875 | 40.533 |
| tree-dense-four-threads | 24.835 | 39.217 | 27.022 | 27.529 | 40.576 | 29.675 | — |
| repo-fn-output | 4.300 | 4.465 | 5.805 | 5.976 | 4.519 | 12.150 | 13.539 |
| repo-fn-file-list | 3.022 | 3.004 | 4.588 | 4.591 | 3.091 | 11.402 | 3.048 |
| repo-fn-line-count | 3.316 | 3.320 | 4.838 | 4.709 | 3.729 | 11.605 | — |
| kujo-source-tree | 3.883 | 3.909 | 5.379 | 5.412 | 4.045 | 9.877 | — |
| tree-compressed-gzip | 3.494 | 3.251 | 4.827 | 4.687 | 3.904 | 19.881 | — |
| tree-compressed-zstd | 2.603 | 2.682 | 4.097 | 4.003 | 2.674 | 28.656 | — |
| fixed-pattern-file-1000 | 1.968 | 1.995 | 3.357 | 3.319 | 5.728 | 8.984 | 1.907 |
| fixed-pattern-file-10000 | 5.735 | 5.674 | 7.157 | 7.165 | 15.971 | 24.949 | 9.617 |
| source-tree-file-list | 3.249 | 3.271 | 4.571 | 4.604 | 3.478 | 4.431 | 3.380 |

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
aligned window length and reuse, byte-for-byte decoder chunk boundaries,
append visibility, BOM detection, spilling and count behavior.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-qualify-aligned-search-buffers-and-file-rule-pruning-against-blood-001`.

- [Raw standard CI benchmark](evidence/aligned-search-windows-linux.json)
- [Raw controls and traces](evidence/aligned-search-windows-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
