# Adaptive literal rejection and traversal reuse

[Qualification run 49214413473](https://github.com/kujolang/kujo/actions/runs/49214413473)
built Kujo `4ba2268226b2f359057fc63ab21d019ecebdc494` and the prior `df98799a0227bd82b81c4df6593d827a5974acd7` on
Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz. The 26 workloads used the existing
fixtures, two warmups, 11 repetitions, and equivalence checks before timing.
The references were Blood `bgrep` 0.1.7, pinned ripgrep 16.0.0
(`669cb4c755db20b26c3af3d923c042ae224c7496`, PCRE2 enabled), and GNU rgrep
on its 17 comparable cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 20/26 | 26/26 | 12/17 |
| Kujo rg | 20/26 | 26/26 | 12/17 |
| kujo grep | 6/26 | 24/26 | 10/17 |

Against Blood on this runner, the standalone gained `large-literal`, `large-no-match` and
lost `tree-dense-one-thread`, `repo-fn-file-list` relative to the prior build. The large no-match median fell from
3.528 ms to 3.115 ms, with median CPU time falling from 3.393 ms to
3.012 ms. The one-thread dense tree's regular-file median rose from
32.146 ms to 44.662 ms. Its wall-time samples overlapped (17.022–48.802 ms
prior, 16.907–50.738 ms candidate), and its CPU median changed from
16.068 ms to 16.228 ms. The separate prefixed-output control also showed
sensitivity to regular files, tmpfs and discarded stdout. The repository
matching-file listing moved from 2.070 ms to 2.102 ms, compared with
Blood's 2.087 ms.

## Changes and review

| Priority | Area | Cost removed | Verification and compatibility |
| --- | --- | --- | --- |
| P1 | Plain literal scanning | After a chunk without matches, sample a bounded portion of the next chunk for a mandatory byte absent from the data. The binary scanner can then reject a chunk in a single pass when both the mandatory byte and NUL are absent. | A boundary-spanning record settles before the hint applies to its following records. Tests compare selected output, counters, and binary offsets across chunk boundaries. |
| P1 | Serial traversal | Reuse the parent ignore matcher when a complete directory inventory proves the directory supplies neither rules nor a repository boundary. | Keep the first matcher for lexical path rewriting and track installed matcher depths. Tests compare preview and ordinary walks across multiple roots, excluded directories, and minimum depths. |
| P1 | Parallel traversal | Avoid taking the idle mutex on work publication when the atomic waiter count is zero. | Independent review checked the acquire-release publication chain, registration-before-park order, last-worker shutdown, and the panic and spawn-failure paths. Parked worker tests cover publication and quit. |

This pass covered matcher state, directory ignore precedence, exit and
diagnostic behavior, bounded buffered I/O, worker lifecycle, dependency
surface, and existing qualification gates. It did not expand into compiler,
packaging, agent schema, or ecosystem integrations. No new dependencies
or runtime privileges are required.

## Hosted wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.916 | 0.923 | 1.824 | 0.984 | 1.838 | 0.661 |
| large-literal | 3.251 | 3.177 | 4.369 | 3.188 | 4.423 | 5.735 |
| large-no-match | 3.528 | 3.115 | 4.148 | 3.443 | 4.267 | 8.101 |
| large-literals | 3.502 | 3.366 | 4.555 | 3.589 | 5.387 | 9.041 |
| large-regex | 3.530 | 3.400 | 4.785 | 3.727 | 4.324 | 2.791 |
| common-count-lines | 6.648 | 6.797 | 7.895 | 9.246 | 18.630 | 10.956 |
| common-output | 28.426 | 26.414 | 25.395 | 47.687 | 60.381 | 56.874 |
| common-prefixed-output | 59.163 | 91.222 | 70.832 | 91.457 | 128.556 | 91.804 |
| standard-input | 2.932 | 2.926 | 4.096 | 3.170 | 4.318 | 5.395 |
| tree-one-thread | 1.854 | 1.823 | 2.916 | 1.810 | 3.613 | 1.489 |
| tree-four-threads | 1.779 | 1.779 | 2.801 | 1.845 | 4.972 | — |
| tree-sparse-one-thread | 4.882 | 4.937 | 5.950 | 4.612 | 6.343 | 4.175 |
| tree-sparse-four-threads | 3.210 | 3.256 | 4.279 | 3.261 | 5.734 | — |
| tree-sparse-line-count | 3.279 | 3.279 | 4.393 | 3.322 | 5.997 | — |
| tree-sparse-file-list | 1.861 | 1.882 | 2.903 | 1.988 | 3.823 | — |
| tree-dense-one-thread | 32.146 | 44.662 | 33.264 | 34.138 | 56.036 | 56.030 |
| tree-dense-four-threads | 46.820 | 29.034 | 28.055 | 25.808 | 49.743 | — |
| repo-fn-output | 3.164 | 3.180 | 4.417 | 3.282 | 9.605 | 13.051 |
| repo-fn-file-list | 2.070 | 2.102 | 3.103 | 2.087 | 8.712 | 1.930 |
| repo-fn-line-count | 2.336 | 2.375 | 3.383 | 2.605 | 9.087 | — |
| kujo-source-tree | 2.677 | 2.689 | 3.780 | 2.596 | 7.348 | — |
| tree-compressed-gzip | 2.370 | 2.365 | 3.471 | 3.142 | 14.911 | — |
| tree-compressed-zstd | 1.824 | 1.856 | 2.963 | 1.933 | 19.122 | — |
| fixed-pattern-file-1000 | 1.356 | 1.367 | 2.401 | 4.142 | 6.704 | 1.373 |
| fixed-pattern-file-10000 | 4.299 | 4.221 | 5.364 | 11.695 | 19.315 | 7.910 |
| source-tree-file-list | 2.308 | 2.329 | 3.402 | 2.353 | 3.080 | 2.361 |

[Benchmark samples with CPU time and peak RSS](evidence/adaptive-literal-and-traversal-linux.json)

## Selected hosted CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-no-match | 3.393 | 3.012 | 3.341 |
| tree-one-thread | 1.713 | 1.689 | 1.674 |
| tree-sparse-one-thread | 4.731 | 4.778 | 4.477 |
| tree-sparse-four-threads | 9.063 | 9.038 | 8.531 |
| tree-dense-four-threads | 27.089 | 26.669 | 17.942 |
| repo-fn-output | 6.303 | 6.297 | 5.948 |
| repo-fn-file-list | 3.503 | 3.543 | 3.341 |

[Repository profiles and syscall counts](evidence/adaptive-literal-and-traversal-profile.json),
[stdout storage controls](evidence/adaptive-literal-and-traversal-stdout.json)

## Scoped Linux controls in milliseconds

These are 31 paired samples after five warmups with stdout discarded, using
the same optimized search code in scoped binaries. The harness compares
stdout records and exit status before timing. Physical hardware counters
were unavailable in the VM, so the control recorded process CPU time.

| Workload | Prior wall | Prior CPU | Candidate wall | Candidate CPU |
| --- | ---: | ---: | ---: | ---: |
| large-no-match | 9.001 | 8.701 | 9.021 | 8.708 |
| repo-file-list | 4.067 | 3.842 | 4.291 | 4.040 |
| repo-rust | 8.539 | 8.085 | 8.621 | 8.386 |
| repo-paths | 8.582 | 7.340 | 9.009 | 7.546 |
| repo-output | 12.042 | 11.320 | 12.113 | 11.165 |
| sparse-serial | 15.367 | 15.024 | 15.866 | 15.379 |
| sparse-parallel | 17.222 | 16.563 | 17.367 | 16.894 |
| sparse-count | 19.195 | 16.974 | 19.064 | 17.130 |
| dense-tree-parallel | 30.767 | 30.559 | 31.730 | 31.754 |

A second focused run used 101 paired samples. The basename-only glob
experiment eliminated root-prefix stripping for extension matches, but its
81-pair control produced mixed results. The qualified source uses the
established glob path. An 81-pair control of the old mutex path measured
15.875 ms median CPU time for sparse parallel search. The new wake path
measured 15.625 ms with the same scan and traversal changes.
[Scoped samples and verification](evidence/adaptive-literal-and-traversal-local.json)

| Focused workload | Prior wall | Prior CPU | Candidate wall | Candidate CPU |
| --- | ---: | ---: | ---: | ---: |
| large-no-match | 20.371 | 10.162 | 17.942 | 9.082 |
| sparse-serial | 17.547 | 15.379 | 18.122 | 15.696 |
| sparse-parallel | 26.807 | 16.601 | 26.268 | 17.041 |
| repo-paths | 9.608 | 7.590 | 10.727 | 7.254 |
| repo-output | 12.576 | 10.914 | 11.833 | 10.432 |

## Verification

| Platform | Differential passes | Capability skips |
| --- | ---: | ---: |
| linux-arm64 | 233 | 0 |
| linux-x64 | 233 | 0 |
| macos-arm64 | 231 | 1 |
| macos-x64 | 231 | 1 |
| windows-x64 | 227 | 3 |

Both CLI entry points completed the pinned-oracle differential tests and
the native API and CLI contracts. The Mac scoped suite passed 63 tests and
the standalone vendored ignore suite passed 220. Shipcheck passed
16/16.

Reproduce with the qualification workflow's locked release builds and
`scripts/native_search_verify.py benchmark`. Local receipt
`2026-12-14-gpt-6-qualify-traversal-reuse-and-adaptive-literal-rejection-001`.
[Qualification workflow](../../.github/workflows/native-search-qualification.yml)
