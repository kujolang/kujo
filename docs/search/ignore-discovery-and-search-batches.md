# Ignore discovery and traversal scheduling

[Qualification run 49195177662](https://github.com/kujolang/kujo/actions/runs/49195177662) built and tested
`f24ef4206d9d433926874b54e6c18c4dbfa989d7`. The prior executable on that Linux x86-64 runner was built at
`86c69baaa0245853e0d468f9061ee30dd5e4e3a3`. The references were ripgrep 16.0.0
(`669cb4c755db20b26c3af3d923c042ae224c7496`, PCRE2 enabled), Blood `bgrep`
0.1.7, and GNU rgrep on the 17 cases with equivalent commands. The unchanged
26-workload suite used two warmups and 11 samples per executable. The harness
verified result equivalence before timing.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 16/26 | 26/26 | 10/17 |
| Kujo rg | 21/26 | 26/26 | 10/17 |
| kujo grep | 4/26 | 21/26 | 10/17 |

Kujo rg gained `tree-four-threads`, `repo-fn-output`, `repo-fn-file-list`, `repo-fn-line-count`, `kujo-source-tree` and lost
none versus Blood on the same runner.
The target of at least 19 wins was met.

A second candidate staged normal parallel matches directly in the worker batch. It won 12/26 against Blood on its runner, with 13/26 for the prior binary and 4/26 for `kujo grep`. Its repository match output improved against its own baseline but trailed Blood. A paired Linux VM comparison found little additional match-output benefit from the staging change. The change was reverted in `e3746bea`. The resulting Git tree is identical to `f24ef4206d9d433926874b54e6c18c4dbfa989d7`. The first suite ran on Intel Xeon 6973P-C and the second on AMD EPYC 9V74. The two runs do not isolate a performance effect of the staging change. [Output experiment](https://github.com/kujolang/kujo/actions/runs/49196000435), [raw samples](evidence/ignore-discovery-and-search-batches-output-experiment.json)

## Changes and boundaries

- Directory ignore discovery reuses names already present in the traversal
  inventory. Missing repository markers remove redundant exclusion-file probes.
  Worktree pointers and indeterminate metadata errors retain the existing checks.
- The default Git config lookup defers regex initialization for files with no
  ASCII-case-insensitive `excludesfile` key text. Files with the key use the same
  parser and precedence.
- A traversal worker first checks available peer work without taking the idle
  mutex. When a steal fails, the existing synchronized recheck and sleep still
  run. Successful steals still wake eligible sleepers.

Independent review checked the idle-lock recheck for lost wakeups. Review of
the separate output experiment checked memory retention, rollback and
broken-pipe status.

## Wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.818 | 0.800 | 1.540 | 0.838 | 1.588 | 0.584 |
| large-literal | 2.875 | 2.910 | 3.980 | 2.990 | 3.826 | 5.334 |
| large-no-match | 2.900 | 2.880 | 3.902 | 2.927 | 3.296 | 7.273 |
| large-literals | 3.022 | 2.926 | 4.157 | 3.424 | 5.378 | 7.532 |
| large-regex | 3.040 | 3.025 | 4.054 | 3.384 | 3.780 | 2.470 |
| common-count-lines | 5.572 | 5.635 | 6.977 | 8.425 | 15.119 | 8.826 |
| common-output | 75.179 | 75.111 | 77.384 | 77.877 | 87.512 | 79.234 |
| common-prefixed-output | 146.049 | 145.812 | 149.981 | 149.396 | 170.169 | 169.076 |
| standard-input | 2.770 | 2.725 | 3.881 | 3.238 | 4.132 | 5.189 |
| tree-one-thread | 2.265 | 1.899 | 2.881 | 1.828 | 3.273 | 1.595 |
| tree-four-threads | 2.234 | 1.914 | 2.868 | 1.915 | 4.809 | — |
| tree-sparse-one-thread | 4.458 | 4.399 | 5.504 | 4.060 | 5.369 | 3.793 |
| tree-sparse-four-threads | 2.920 | 2.837 | 4.030 | 2.975 | 5.888 | — |
| tree-sparse-line-count | 3.088 | 3.096 | 4.260 | 3.063 | 6.193 | — |
| tree-sparse-file-list | 1.939 | 1.963 | 3.109 | 2.046 | 3.845 | — |
| tree-dense-one-thread | 61.602 | 61.969 | 62.141 | 61.274 | 70.681 | 68.410 |
| tree-dense-four-threads | 61.059 | 60.705 | 61.716 | 61.542 | 64.057 | — |
| repo-fn-output | 3.630 | 3.224 | 4.525 | 3.295 | 9.413 | 12.283 |
| repo-fn-file-list | 2.615 | 2.193 | 3.385 | 2.292 | 9.319 | 2.063 |
| repo-fn-line-count | 2.839 | 2.468 | 3.550 | 2.800 | 8.876 | — |
| kujo-source-tree | 3.067 | 2.692 | 3.954 | 2.807 | 6.817 | — |
| tree-compressed-gzip | 2.792 | 2.426 | 3.625 | 3.239 | 13.313 | — |
| tree-compressed-zstd | 2.453 | 2.060 | 3.234 | 2.050 | 17.096 | — |
| fixed-pattern-file-1000 | 1.466 | 1.468 | 2.372 | 3.477 | 6.025 | 1.428 |
| fixed-pattern-file-10000 | 4.109 | 4.050 | 5.123 | 10.954 | 18.543 | 8.491 |
| source-tree-file-list | 2.440 | 2.452 | 3.627 | 2.542 | 3.213 | 2.402 |

[Benchmark samples, CPU time, and peak RSS](evidence/ignore-discovery-and-search-batches-linux.json)

Representative median peak RSS in MiB on the same runner.

| Workload | Kujo rg | kujo grep | Blood | ripgrep |
| --- | ---: | ---: | ---: | ---: |
| startup | 3.88 | 8.00 | 4.38 | 6.25 |
| common-prefixed-output | 4.00 | 8.43 | 5.38 | 22.75 |
| tree-dense-four-threads | 12.38 | 16.88 | 5.50 | 14.25 |
| repo-fn-output | 5.00 | 9.88 | 6.00 | 8.00 |

Regular-file, tmpfs, and discard controls for the dense single-threaded
numbered output also ran independently on each runner. The results depend
on the stdout sink. [Raw stdout controls](evidence/ignore-discovery-and-search-batches-stdout.json)

## Repository controls in milliseconds

These are separate post-benchmark tests with a retained stdout file. The record
hashes match. Traced syscall counts and untraced samples are in the profile
evidence. The controls use a relative `src` root.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 2.255 | 2.001 | 1.983 |
| filenames-single | 2.377 | 1.887 | 1.783 |
| filenames-no-ignore | 1.652 | 1.653 | 1.767 |
| filenames-no-parent | 2.349 | 2.075 | 1.842 |
| output | 2.858 | 2.528 | 2.534 |
| output-single | 3.466 | 3.096 | 2.908 |
| output-no-ignore | 2.294 | 2.135 | 2.242 |
| output-no-parent | 2.981 | 2.526 | 2.445 |
| output-prefixed | 3.059 | 2.821 | 2.643 |
| startup | 0.780 | 0.801 | 0.808 |
| standard-input | 2.513 | 2.494 | 2.921 |

[Profile samples and syscall summaries](evidence/ignore-discovery-and-search-batches-profile.json)

## Verification

Each hosted job exercised both Kujo entry points against the pinned release
and ran the native API and CLI integration tests.

| Platform | Passed | Skipped | Job |
| --- | ---: | ---: | --- |
| linux-arm64 | 233 | 0 | success |
| linux-x64 | 233 | 0 | success |
| macos-arm64 | 231 | 1 | success |
| macos-x64 | 231 | 1 | success |
| windows-x64 | 227 | 3 | success |

The vendored ignore suite passed 219 tests. An Intel macOS scoped build of
the output experiment passed 62 tests, including rollback of staged
memory and disk output. A
separate probe matched all 72,016 records against the
pinned oracle across spilled and in-memory files and passed nine closed-stdout
checks per binary. The local results are separate from the hosted matrix. An x86-64 Linux VM
control on a frozen source tree reduced listing syscalls from 253 to 218,
including ten fewer `statx` calls and five fewer `openat` calls. Extending
raw stdout writes to unprefixed output produced mixed results. Its dense
median moved from 34.508 ms to 34.223 ms, while its repository-output
median moved from 12.927 ms to 13.625 ms. The extension was discarded.
[Local diagnostic evidence](evidence/ignore-discovery-and-search-batches-local.json)

Shipcheck passed
16/16. Local RunLedger receipt
`2026-12-14-gpt-6-verify-traversal-scheduling-and-vcs-setup-against-blood-001`
records this round.

## Reproduction

Check out the stated source revision. The qualification workflow pins the
oracle, pins and verifies the Blood archive, builds both Kujo entry
points and their prior counterparts in separate release targets, then runs
the same 26-workload suite with two warmups and 11 samples.
[Qualification workflow](../../.github/workflows/native-search-qualification.yml)

## Repeat and final qualification

The revert restored the exact earlier source tree. A repeat on a separate
runner and a qualification of the final listing change both used the
unchanged workload definitions and the same verified references.
Score differences across runners include hardware and storage effects.
The original staging experiment also searched a slightly different
repository snapshot. Comparisons within each run used identical inputs.

| Run | CPU | Prior rg vs Blood | Kujo rg vs Blood | kujo grep vs Blood | Kujo rg vs ripgrep | Kujo rg vs GNU rgrep |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Retained tree repeat | AMD EPYC 9V74 80-Core Processor | 13/26 | 14/26 | 3/26 | 26/26 | 11/17 |
| Deferred listing | INTEL(R) XEON(R) PLATINUM 8573C | 16/26 | 17/26 | 3/26 | 26/26 | 10/17 |

[Retained tree repeat](https://github.com/kujolang/kujo/actions/runs/49198574846),
[final qualification](https://github.com/kujolang/kujo/actions/runs/49199328990)

The final code defers CPU-count discovery during default serial file
listing until traversal needs to format an I/O diagnostic. A scoped Linux
build reduced the listing trace from 218 syscalls to 191. Across 300
paired local samples, the repository listing's median wall time moved from
2.810 ms to 2.771 ms and median CPU time from 2.635 ms to 2.590 ms.
These local timing controls used discarded stdout. The final build
matched output, stderr and status for 48 pairs covering missing paths,
permission errors, sorting, explicit worker counts, and single-CPU affinity.
Independent review checked worker selection and diagnostic formatting.
[Scoped listing controls](evidence/ignore-discovery-and-search-batches-deferred-listing.json)

| Final CI workload | Prior rg | Kujo rg | kujo grep | Blood | ripgrep |
| --- | ---: | ---: | ---: | ---: | ---: |
| common-prefixed-output | 171.980 | 171.898 | 176.086 | 175.972 | 205.765 |
| tree-dense-four-threads | 77.684 | 77.024 | 78.677 | 78.199 | 81.915 |
| repo-fn-output | 4.482 | 4.483 | 5.332 | 4.690 | 12.277 |
| repo-fn-file-list | 3.087 | 2.739 | 3.956 | 2.688 | 10.228 |
| repo-fn-line-count | 3.381 | 3.041 | 4.215 | 3.232 | 10.597 |
| source-tree-file-list | 2.889 | 2.932 | 4.129 | 3.018 | 3.737 |

Times are wall-clock medians in milliseconds. Both later runs passed the
full five-platform matrix with zero differential failures.
[Repeat benchmark samples](evidence/ignore-discovery-and-search-batches-confirm-linux.json),
[repeat repository profiles](evidence/ignore-discovery-and-search-batches-confirm-profile.json),
[final benchmark samples](evidence/ignore-discovery-and-search-batches-final-linux.json),
[final repository profiles](evidence/ignore-discovery-and-search-batches-final-profile.json)
