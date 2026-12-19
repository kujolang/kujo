# Bounded directory-relative Linux search

[CI run 49811914837](https://github.com/kujolang/kujo/actions/runs/49811914837) compared
optimized `6354a4c4860022b178e1a2c153bf504460f4eb1e` with `56513362b07259870d0d8adda59c29ebdced5751` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 19/26 | 25/26 | 11/17 |
| New Kujo rg | 21/26 | 26/26 | 13/17 |
| Prior kujo grep | 4/26 | 23/26 | 10/17 |
| New kujo grep | 5/26 | 23/26 | 10/17 |

Kujo rg gained `tree-sparse-one-thread`, `tree-dense-four-threads`, `source-tree-file-list` and lost `common-prefixed-output` against Blood
on this runner. Blood led or tied on `common-prefixed-output`, `tree-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `kujo-source-tree`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 59.205 | 84.643 | 66.135 |
| repo-fn-output | 4.283 | 4.320 | 4.353 |
| repo-fn-file-list | 3.000 | 2.995 | 3.004 |
| source-tree-file-list | 3.767 | 3.494 | 3.651 |
| tree-sparse-one-thread | 11.534 | 9.997 | 10.352 |
| tree-sparse-four-threads | 5.608 | 5.615 | 5.368 |
| tree-dense-four-threads | 42.932 | 25.494 | 30.792 |
| kujo-source-tree | 4.073 | 4.142 | 4.030 |

## Decision

The [earlier trial](record-blocks-and-candidate-filtering.md) fell from
22 to 18 wins on its own runner. We removed the record packing, candidate
offset and glob automaton changes. We kept the root spelling correction.
Both runs used the same prior revision, allowing a within-run comparison.

The sparse listing trace had 1,280 descriptor checks absent in Blood.
Those checks prevent scanning non-regular inputs. Instead of dropping
them, the new Linux traversal reuses directory descriptors to open leaves
by name. It preserves the original path for output, checks the opened
device and inode against stdout, refuses swapped leaf links, and uses
the same reader for BOM detection, append visibility and EOF. The
default never enables worker EOF batching.

This path is limited to one absolute directory, one worker, disabled
ignore rules, and prepared literal filename selection or line counting.
Globs share the existing override builder. Hidden files, negation and
explicit glob inclusion retain the ordinary rules. Following links,
depth/size limits, filesystem boundaries, type filters, sorting, explicit
ignore files in use, and other ineligible modes retain the general walker.

Shallow files are opened relative to the directory being enumerated.
If its name is replaced concurrently, the open stays with the enumerated
parent. This does not give an atomic snapshot of the tree. At depth four
the general walker takes over with six directory handles available. The
boundary is a descendant, never an explicit root. The continuation neither
follows a replacement symlink nor searches a replacement file.

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-sparse-one-thread | 11.467 | 10.012 | 10.335 | 0.867–0.884 |
| source-tree-file-list | 3.578 | 3.279 | 3.581 | 0.899–0.942 |

The same-binary control reduced sparse serial listing time by 12.7%
and filtered source listing time by 8.4%. Both won against Blood in
the primary scored run. Their traces retained all regular-file checks
and EOF reads. The 19-to-21 change on this runner is the measured
comparison. A previous run scored 16 for the prior revision on another
runner, so attributing a five-win gain to this patch would be misleading.

The new walker is ineligible for dense parallel output, prefixed output
and the VCS-aware repository cases. Do not attribute their changed ranks
to faster traversal. Prefixed output took 84.643 ms versus 66.135 ms
for Blood. In the isolated replay, Kujo used less CPU than Blood to all
three sinks and won on tmpfs and discard, but lost wall time on a regular
file. The two sparse parallel losses still use the general worker queue.
Future work needs a bounded way to carry directory handles across work
stealing without keeping every parent open. The other losses are single
worker ignore-aware listing and the filtered Kujo source count.

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 86.174 | 51.960 |
| regular | kujo-rg | 91.282 | 50.746 |
| regular | bgrep | 66.691 | 54.910 |
| tmpfs | prior-kujo-rg | 33.110 | 32.889 |
| tmpfs | kujo-rg | 32.675 | 32.445 |
| tmpfs | bgrep | 36.839 | 36.658 |
| discard | prior-kujo-rg | 13.795 | 13.676 |
| discard | kujo-rg | 12.956 | 12.839 |
| discard | bgrep | 17.537 | 17.425 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.438 | 3.433 | 3.426 |
| common-prefixed-output | 53.899 | 52.706 | 56.118 |
| tree-one-thread | 3.001 | 2.986 | 2.782 |
| tree-sparse-one-thread | 11.135 | 9.791 | 10.090 |
| tree-sparse-four-threads | 16.204 | 16.246 | 14.898 |
| tree-sparse-line-count | 16.505 | 16.584 | 15.095 |
| tree-dense-one-thread | 23.910 | 23.419 | 25.402 |
| tree-dense-four-threads | 35.248 | 35.348 | 25.968 |
| repo-fn-output | 8.597 | 8.545 | 8.099 |
| repo-fn-file-list | 5.218 | 5.226 | 4.830 |
| kujo-source-tree | 3.926 | 3.904 | 3.822 |
| source-tree-file-list | 3.393 | 3.147 | 3.312 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.362 | 1.372 | 2.651 | 2.596 | 1.415 | 2.488 | 0.954 |
| large-literal | 3.489 | 3.514 | 5.010 | 5.025 | 3.545 | 5.279 | 5.568 |
| large-no-match | 3.304 | 3.257 | 4.749 | 4.765 | 3.547 | 5.012 | 7.554 |
| large-literals | 3.774 | 3.724 | 5.300 | 5.342 | 3.960 | 6.043 | 9.157 |
| large-regex | 3.906 | 3.881 | 5.442 | 5.471 | 4.088 | 5.262 | 3.097 |
| common-count-lines | 6.257 | 6.382 | 7.920 | 7.722 | 8.250 | 21.640 | 11.423 |
| common-output | 28.912 | 29.293 | 31.775 | 30.192 | 31.351 | 53.791 | 44.168 |
| common-prefixed-output | 59.205 | 84.643 | 65.887 | 70.735 | 66.135 | 134.749 | 94.097 |
| standard-input | 3.668 | 3.715 | 5.178 | 5.126 | 3.951 | 5.331 | 5.734 |
| tree-one-thread | 3.295 | 3.322 | 4.691 | 4.812 | 3.041 | 6.525 | 2.714 |
| tree-four-threads | 2.650 | 2.647 | 4.127 | 4.089 | 2.680 | 6.432 | — |
| tree-sparse-one-thread | 11.534 | 9.997 | 12.947 | 11.489 | 10.352 | 13.639 | 10.543 |
| tree-sparse-four-threads | 5.608 | 5.615 | 7.076 | 7.062 | 5.368 | 9.218 | — |
| tree-sparse-line-count | 5.522 | 5.585 | 6.963 | 6.959 | 5.352 | 9.235 | — |
| tree-sparse-file-list | 2.605 | 2.581 | 3.892 | 3.915 | 2.751 | 5.625 | — |
| tree-dense-one-thread | 26.659 | 25.748 | 28.635 | 28.433 | 27.241 | 42.711 | 40.857 |
| tree-dense-four-threads | 42.932 | 25.494 | 36.946 | 27.690 | 30.792 | 41.756 | — |
| repo-fn-output | 4.283 | 4.320 | 5.853 | 5.775 | 4.353 | 12.155 | 13.448 |
| repo-fn-file-list | 3.000 | 2.995 | 4.433 | 4.423 | 3.004 | 11.344 | 3.001 |
| repo-fn-line-count | 3.320 | 3.357 | 4.862 | 4.815 | 3.661 | 11.607 | — |
| kujo-source-tree | 4.073 | 4.142 | 5.548 | 5.490 | 4.030 | 9.639 | — |
| tree-compressed-gzip | 3.432 | 3.389 | 4.875 | 4.928 | 3.959 | 20.073 | — |
| tree-compressed-zstd | 2.696 | 2.703 | 4.198 | 4.182 | 2.727 | 28.309 | — |
| fixed-pattern-file-1000 | 1.980 | 1.987 | 3.449 | 3.327 | 5.909 | 9.122 | 1.962 |
| fixed-pattern-file-10000 | 5.763 | 5.776 | 7.261 | 7.258 | 16.173 | 25.271 | 9.764 |
| source-tree-file-list | 3.767 | 3.494 | 5.329 | 4.916 | 3.651 | 4.738 | 3.582 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 239 | 0 | 0 | success |
| linux-x64 | 239 | 0 | 0 | success |
| macos-arm64 | 234 | 0 | 1 | success |
| macos-x64 | 234 | 0 | 1 | success |
| windows-x64 | 230 | 0 | 3 | success |

The isolated macOS module harness passed 66 tests. Linux CI ran the
full locked build and added three oracle cases for serial path spelling,
hidden files, ordered glob filters and deep fallback. The Linux x64
unit gate covers renamed parents, swapped links, stdout hardlinks,
24-level traversal, adjacent siblings, spilling, appends and BOM handling.
The general-walker control passed 239 differential cases.
An independent review checked the descriptor and traversal changes.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-qualify-bounded-linux-directory-relative-search-against-blood-001`.

- [Raw standard CI benchmark](evidence/bounded-directory-relative-search-linux.json)
- [Raw controls and traces](evidence/bounded-directory-relative-search-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
