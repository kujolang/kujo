# Redirected record blocks and candidate filtering

[CI run 49806251786](https://github.com/kujolang/kujo/actions/runs/49806251786) compared
optimized `a590633f92a1a7c38fab6ffbca0d6817454b163b` with `56513362b07259870d0d8adda59c29ebdced5751` on one Linux x64 runner
(Intel(R) Xeon(R) 6973P-C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 22/26 | 26/26 | 12/17 |
| New Kujo rg | 18/26 | 26/26 | 11/17 |
| Prior kujo grep | 6/26 | 22/26 | 10/17 |
| New kujo grep | 6/26 | 22/26 | 10/17 |

Kujo rg gained none and lost `tree-four-threads`, `tree-sparse-line-count`, `tree-compressed-zstd`, `source-tree-file-list` against Blood
on this runner. Blood led or tied on `large-literal`, `tree-one-thread`, `tree-four-threads`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `tree-compressed-zstd`, `source-tree-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 152.873 | 152.076 | 154.936 |
| repo-fn-output | 4.524 | 4.445 | 4.585 |
| repo-fn-file-list | 2.006 | 2.046 | 2.054 |
| source-tree-file-list | 2.042 | 2.109 | 2.076 |
| tree-sparse-one-thread | 3.778 | 3.839 | 3.533 |
| tree-sparse-four-threads | 2.679 | 2.713 | 2.644 |
| tree-dense-four-threads | 69.409 | 68.847 | 69.713 |
| kujo-source-tree | 2.311 | 2.387 | 2.465 |

## Findings

The [previous run](prefixed-output-and-small-batches.md) had ten losses.
Sorting those by wall time alone overstates the CPU deficit. Kujo's
earlier serial prefixed output used 50.739 ms of CPU against 55.101 ms
for Blood in the focused replay. Sparse one-thread listing used 11.742 ms
against 10.653 ms. That trace included 1,280 opened-handle checks missing
from Blood. Kujo retains those checks to reject special files. It also
keeps EOF checks to see appended data. Neither experimental walker nor
EOF batching was enabled in the scored run.

- Redirected normal output finishes partial blocks across prefix and line
  boundaries. Pipes retain the previous flush behavior. Long records
  still use the standard writer's direct-write path.
- A literal count skips bytes already cleared by the binary probe, after
  handling a possible split line. Regex matches keep all their context.
- Small glob automata check whether the last byte can reach their required
  final transition. Optional tails remain unrestricted.
- Independent review of opt-in Linux traversal found that popping a path
  normalized the root spelling between siblings. The fix restores the
  original byte length. Deep fallback and descriptor pressure still need
  review before making this path the default.

**Decision.** Reject the output, count and glob changes for default use.
The small movement on large-literal and prefixed output did not justify
the added branches. The candidate lost four wins, with margins varying
from below a microsecond to 0.055 ms. The local and CI results do not
establish a general speedup. Keep the separate spelling correction.

In the unscored same-binary Linux traversal control, the serial sparse
median moved from 3.768 to 3.494 ms, versus 3.565 ms for Blood. The
experimental differential suite passed 236 cases. That is a separate
measurement, not an extra win. macOS ARM64 never acquired a hosted runner.

The isolated macOS harness also compared 64 seeded boundary inputs under
five combinations of count, text, binary and prefixed-output flags. All
320 exit statuses, stderr streams and regular-file output digests agreed
with the prior implementation. In 21 interleaved local trials after three
warmups, large literal count moved from 16.957 to 16.083 ms. Prefixed
output moved from 185.336 to 184.917 ms, repo filename listing from
17.844 to 18.038 ms, and repo match output from 20.544 to 21.100 ms.
These use locally cached dependencies and exclude the full interpreter.
Only the Linux CI suite below determines the score.

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 144.072 | 28.769 |
| regular | kujo-rg | 143.565 | 28.765 |
| regular | bgrep | 145.632 | 31.158 |
| tmpfs | prior-kujo-rg | 17.896 | 17.806 |
| tmpfs | kujo-rg | 18.201 | 18.109 |
| tmpfs | bgrep | 20.458 | 20.351 |
| discard | prior-kujo-rg | 8.920 | 8.848 |
| discard | kujo-rg | 8.965 | 8.881 |
| discard | bgrep | 11.451 | 11.365 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.160 | 2.162 | 2.094 |
| common-prefixed-output | 27.991 | 28.391 | 30.048 |
| tree-one-thread | 1.292 | 1.293 | 1.256 |
| tree-sparse-one-thread | 3.375 | 3.398 | 3.136 |
| tree-sparse-four-threads | 6.307 | 6.408 | 6.006 |
| tree-sparse-line-count | 6.342 | 6.410 | 6.198 |
| tree-dense-one-thread | 12.457 | 12.498 | 13.529 |
| tree-dense-four-threads | 21.018 | 20.798 | 14.134 |
| repo-fn-output | 4.828 | 4.871 | 4.641 |
| repo-fn-file-list | 2.781 | 2.810 | 2.682 |
| kujo-source-tree | 2.013 | 2.046 | 2.107 |
| source-tree-file-list | 1.688 | 1.702 | 1.760 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.686 | 0.711 | 1.337 | 1.278 | 0.720 | 1.384 | 0.491 |
| large-literal | 2.580 | 2.574 | 3.410 | 3.353 | 2.507 | 3.378 | 4.691 |
| large-no-match | 2.088 | 2.139 | 2.975 | 2.978 | 2.537 | 2.894 | 6.258 |
| large-literals | 2.617 | 2.615 | 3.702 | 3.566 | 2.912 | 4.624 | 6.491 |
| large-regex | 2.753 | 2.765 | 3.695 | 3.620 | 3.086 | 3.343 | 2.332 |
| common-count-lines | 4.348 | 4.492 | 5.348 | 5.342 | 6.957 | 12.425 | 7.346 |
| common-output | 75.720 | 76.382 | 77.410 | 77.236 | 79.309 | 90.809 | 83.231 |
| common-prefixed-output | 152.873 | 152.076 | 154.368 | 153.981 | 154.936 | 175.773 | 172.324 |
| standard-input | 2.775 | 2.744 | 3.791 | 3.673 | 3.296 | 4.167 | 5.295 |
| tree-one-thread | 1.789 | 1.708 | 2.589 | 2.691 | 1.687 | 2.946 | 1.505 |
| tree-four-threads | 1.700 | 1.773 | 2.542 | 2.488 | 1.770 | 4.497 | — |
| tree-sparse-one-thread | 3.778 | 3.839 | 4.613 | 4.658 | 3.533 | 4.635 | 3.358 |
| tree-sparse-four-threads | 2.679 | 2.713 | 3.557 | 3.576 | 2.644 | 4.892 | — |
| tree-sparse-line-count | 2.720 | 2.725 | 3.537 | 3.583 | 2.725 | 5.687 | — |
| tree-sparse-file-list | 1.855 | 1.859 | 2.699 | 2.788 | 1.947 | 4.383 | — |
| tree-dense-one-thread | 68.883 | 68.408 | 69.604 | 69.614 | 69.905 | 77.114 | 75.797 |
| tree-dense-four-threads | 69.409 | 68.847 | 70.171 | 70.257 | 69.713 | 71.634 | — |
| repo-fn-output | 4.524 | 4.445 | 5.554 | 5.636 | 4.585 | 9.987 | 12.400 |
| repo-fn-file-list | 2.006 | 2.046 | 2.962 | 2.992 | 2.054 | 7.336 | 1.902 |
| repo-fn-line-count | 2.233 | 2.248 | 3.124 | 3.165 | 2.430 | 8.500 | — |
| kujo-source-tree | 2.311 | 2.387 | 3.151 | 3.173 | 2.465 | 5.903 | — |
| tree-compressed-gzip | 2.128 | 2.186 | 3.099 | 3.128 | 2.934 | 12.928 | — |
| tree-compressed-zstd | 1.774 | 1.830 | 2.753 | 2.733 | 1.775 | 16.701 | — |
| fixed-pattern-file-1000 | 1.292 | 1.312 | 2.065 | 2.113 | 3.082 | 5.289 | 1.326 |
| fixed-pattern-file-10000 | 3.396 | 3.549 | 4.462 | 4.450 | 9.327 | 15.454 | 7.077 |
| source-tree-file-list | 2.042 | 2.109 | 2.817 | 2.795 | 2.076 | 2.590 | 2.080 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 236 | 0 | 0 | success |
| linux-x64 | 236 | 0 | 0 | success |
| macos-arm64 | — | — | — | cancelled |
| macos-x64 | 234 | 0 | 1 | success |
| windows-x64 | 230 | 0 | 3 | success |

The isolated macOS search harness passed 68 unit tests. It compiled the
search modules, path checks and process signal functions separately with
the locally cached dependencies. The vendored globset passed 355 tests.
CI used the full locked Kujo build. The Linux job exercised record packing,
binary and split-record counts, spool spill, append behavior and root spelling.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-verify-aligned-search-output-and-candidate-filtering-against-blood-001`.

- [Raw standard CI benchmark](evidence/record-blocks-and-candidate-filtering-linux.json)
- [Raw controls and traces](evidence/record-blocks-and-candidate-filtering-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
