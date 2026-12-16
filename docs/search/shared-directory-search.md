# Ignore-aware directory search and worker-local subtrees

[CI run 49820339759](https://github.com/kujolang/kujo/actions/runs/49820339759) compared
optimized `7eecc7f0af238b21500b567f6f80e774efa7d529` with `6aeec28b8515e651d489ed42c15146ab1eb31009` on one Linux x64 runner
(INTEL(R) XEON(R) PLATINUM 8573C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 22/26 | 26/26 | 11/17 |
| New Kujo rg | 23/26 | 26/26 | 12/17 |
| Prior kujo grep | 6/26 | 23/26 | 10/17 |
| New kujo grep | 6/26 | 23/26 | 10/17 |

Kujo rg gained `kujo-source-tree`, `tree-compressed-zstd` and lost `repo-fn-output` against Blood
on this runner. Blood led or tied on `large-literal`, `tree-one-thread`, `repo-fn-output`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 172.702 | 173.896 | 176.945 |
| repo-fn-output | 4.797 | 4.965 | 4.890 |
| repo-fn-file-list | 2.522 | 2.531 | 2.557 |
| source-tree-file-list | 2.681 | 2.640 | 2.818 |
| tree-sparse-one-thread | 4.827 | 4.718 | 5.089 |
| tree-sparse-four-threads | 3.733 | 3.361 | 3.770 |
| tree-dense-four-threads | 78.391 | 78.108 | 79.373 |
| kujo-source-tree | 3.195 | 3.044 | 3.156 |

## Changes under test

On Linux, eligible single-worker literal searches reuse the directory
descriptor for leaf opens even when ignore rules are active. They reuse
the existing ignore matcher. A packed preview holds up to 64 names.
Only a complete listing can rule out a missing ignore file. Otherwise,
the matcher performs its usual filesystem probes. Each preview entry
is replayed once. At depth four the general walker inherits the rule
chain and has a budget of six directory handles.

Wide, unfiltered trees with ignore processing disabled can distribute
whole subdirectories to workers. A sample of 64 entries must contain
at least two eligible directories per worker. Root files still go to
the existing queue. Workers check cancellation while descending and
retain the opened-file checks, stdout identity check and reads through
EOF. Worker EOF batching remains opt-in.

Redirected prefixed output uses a 512 KiB buffer in place of 256 KiB.
The pipe and terminal paths retain their previous buffering.

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.080 | 1.970 | 2.055 | 0.889–0.981 |
| tree-sparse-one-thread | 5.270 | 4.646 | 5.040 | 0.819–0.937 |
| tree-sparse-four-threads | 3.538 | 3.180 | 3.496 | 0.879–0.938 |
| tree-sparse-line-count | 3.524 | 3.250 | 3.569 | 0.894–0.965 |
| kujo-source-tree | 3.140 | 3.007 | 3.153 | 0.932–1.001 |
| source-tree-file-list | 2.723 | 2.630 | 2.886 | 0.902–1.058 |
| tree-dense-four-threads | 78.002 | 78.111 | 79.110 | 0.997–1.012 |

## What the controls show

The same executable with directory traversal enabled reduced the sparse
four-worker file selection median by 10.1% and line counting by 7.8%.
Serial selection with ignore rules was 5.3% faster. The source count
interval includes parity. The zstd win does not establish a codec change.

The numbered output trace went from 127 writes to 64 (Blood used 67).
The extra 256 KiB of buffering did not improve regular-file wall time
in either the scored sample or the independent sink replay. Do not
attribute the win against Blood to that buffer change.

### Remaining gaps

The columns below use the scored medians and a separate focused replay.
Intervals use the same paired bootstrap as above for Kujo rg divided by
Blood. Replay results never replace a scored loss.

| Workload | Gap in µs | Kujo/Blood interval | Replay Kujo ms | Replay Blood ms |
| --- | ---: | ---: | ---: | ---: |
| large-literal | 37.121 | 0.918–1.063 | 3.181 | 3.113 |
| tree-one-thread | 10.236 | 0.923–1.216 | 1.901 | 1.948 |
| repo-fn-output | 75.102 | 0.946–1.122 | 5.000 | 4.998 |

The serial tree ordering flipped in the replay. Repository output was
within 2 µs there. Its separate file trace recorded 222 payload reads
and 161 EOF checks for Kujo versus 192 and 4 for Blood. Retaining EOF
checks lets Kujo see appended data. The output path does not use the
new directory jobs. The large literal trace recorded 269 positioned
reads for Kujo and 70 reads for Blood. Earlier [wider read
experiments](wide-count-read-ahead.md) reduced the count but increased
elapsed time. A lower syscall count alone is insufficient evidence to
change the reader.

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 161.943 | 35.148 |
| regular | kujo-rg | 162.906 | 35.770 |
| regular | bgrep | 166.875 | 40.543 |
| tmpfs | prior-kujo-rg | 23.704 | 23.589 |
| tmpfs | kujo-rg | 23.868 | 23.678 |
| tmpfs | bgrep | 28.464 | 28.321 |
| discard | prior-kujo-rg | 11.633 | 11.541 |
| discard | kujo-rg | 11.388 | 11.297 |
| discard | bgrep | 15.549 | 15.410 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.865 | 2.930 | 2.815 |
| common-prefixed-output | 35.084 | 36.428 | 40.323 |
| tree-one-thread | 1.800 | 1.657 | 1.728 |
| tree-sparse-one-thread | 4.327 | 4.314 | 4.593 |
| tree-sparse-four-threads | 9.130 | 8.275 | 8.571 |
| tree-sparse-line-count | 9.144 | 7.988 | 8.558 |
| tree-dense-one-thread | 15.927 | 16.518 | 17.964 |
| tree-dense-four-threads | 26.022 | 25.691 | 17.661 |
| repo-fn-output | 6.666 | 6.675 | 6.309 |
| repo-fn-file-list | 3.754 | 3.733 | 3.568 |
| kujo-source-tree | 3.040 | 2.888 | 2.832 |
| source-tree-file-list | 2.277 | 2.278 | 2.516 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.972 | 0.984 | 1.932 | 1.946 | 1.000 | 1.968 | 0.678 |
| large-literal | 3.257 | 3.266 | 4.396 | 4.487 | 3.229 | 4.342 | 6.277 |
| large-no-match | 2.772 | 2.806 | 3.917 | 3.897 | 3.388 | 3.957 | 8.599 |
| large-literals | 3.624 | 3.455 | 4.866 | 4.782 | 3.942 | 5.760 | 9.236 |
| large-regex | 3.701 | 3.519 | 5.003 | 4.724 | 4.042 | 4.561 | 3.036 |
| common-count-lines | 6.014 | 6.010 | 7.164 | 7.171 | 9.747 | 18.259 | 10.334 |
| common-output | 85.094 | 84.725 | 85.937 | 86.556 | 89.109 | 101.826 | 94.935 |
| common-prefixed-output | 172.702 | 173.896 | 174.920 | 173.997 | 176.945 | 207.051 | 206.037 |
| standard-input | 3.083 | 2.998 | 4.239 | 4.243 | 3.905 | 4.947 | 6.083 |
| tree-one-thread | 2.277 | 2.153 | 3.436 | 3.378 | 2.143 | 4.175 | 1.864 |
| tree-four-threads | 2.186 | 2.116 | 3.324 | 3.327 | 2.211 | 5.375 | — |
| tree-sparse-one-thread | 4.827 | 4.718 | 5.931 | 5.888 | 5.089 | 6.692 | 4.769 |
| tree-sparse-four-threads | 3.733 | 3.361 | 4.933 | 4.774 | 3.770 | 5.959 | — |
| tree-sparse-line-count | 3.536 | 3.250 | 4.772 | 4.420 | 3.590 | 6.755 | — |
| tree-sparse-file-list | 2.163 | 2.133 | 3.254 | 3.340 | 2.215 | 4.041 | — |
| tree-dense-one-thread | 77.609 | 77.547 | 79.655 | 79.589 | 79.218 | 91.127 | 90.286 |
| tree-dense-four-threads | 78.391 | 78.108 | 78.903 | 79.347 | 79.373 | 82.238 | — |
| repo-fn-output | 4.797 | 4.965 | 6.313 | 6.145 | 4.890 | 11.992 | 16.487 |
| repo-fn-file-list | 2.522 | 2.531 | 3.796 | 3.802 | 2.557 | 9.937 | 2.393 |
| repo-fn-line-count | 2.907 | 2.816 | 4.128 | 4.082 | 3.179 | 10.412 | — |
| kujo-source-tree | 3.195 | 3.044 | 4.354 | 4.159 | 3.156 | 8.350 | — |
| tree-compressed-gzip | 2.735 | 2.666 | 3.902 | 3.876 | 3.683 | 15.403 | — |
| tree-compressed-zstd | 2.257 | 2.245 | 3.550 | 3.501 | 2.256 | 21.523 | — |
| fixed-pattern-file-1000 | 1.641 | 1.632 | 2.702 | 2.672 | 4.224 | 7.327 | 1.598 |
| fixed-pattern-file-10000 | 4.415 | 4.604 | 5.613 | 5.609 | 12.452 | 21.880 | 8.712 |
| source-tree-file-list | 2.681 | 2.640 | 3.776 | 3.797 | 2.818 | 3.642 | 2.869 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 245 | 0 | 0 | success |
| linux-x64 | 245 | 0 | 0 | success |
| macos-arm64 | 234 | 0 | 1 | success |
| macos-x64 | 234 | 0 | 1 | success |
| windows-x64 | 230 | 0 | 3 | success |

Six new Linux differential cases exercise wide trees, hidden files,
ignore precedence, preview overflow and deep traversal. The general
walker control passed 245 differential cases. Independent
review identified missing inherited rules and diagnostics and a symlink
check at the depth boundary. The revised path and regression test were
reviewed again before qualification finished.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-qualify-shared-directory-search-paths-against-blood-001`.

- [Raw standard CI benchmark](evidence/shared-directory-search-linux.json)
- [Raw controls and traces](evidence/shared-directory-search-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
