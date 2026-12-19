# Regular stdin and VCS ignore performance

[Qualification run 49160226312](https://github.com/kujolang/kujo/actions/runs/49160226312) compared
`a7c4c84ff22720df1bbb3c2ac27919a25ddfe4f7` with `7b44ab473adf10b5c158bb190edc3e4009408629`. It ran the unchanged 26
workloads on one Linux x86-64 runner with 4
logical cores on INTEL(R) XEON(R) PLATINUM 8573C. The harness verified
outputs, diagnostics, and exit status before 11 interleaved timed runs
following two warmups. The stdout sink was a regular file, and GNU time
collected peak RSS separately. [Raw samples](evidence/regular-stdin-and-vcs-ignore-linux.json)

| Entry point | Blood bgrep 0.1.7 | ripgrep 16.0.0 | GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 13/26 | 26/26 | 11/17 |
| Kujo rg | 14/26 | 26/26 | 12/17 |
| kujo grep | 5/26 | 22/26 | 10/17 |

Wins use unrounded wall-clock medians. GNU rgrep ran on 17 equivalent
workloads. The Blood target for this round was 18 of 26. The final
candidate gained the stdin workload on the same runner and kept its
other wins.

## Where the two wins went

The previous run had three threshold flips and one gain against Blood.
Startup, standard input, and dense serial output flipped to Blood.
Sparse parallel matching filenames flipped to Kujo. The previous candidate
was 0.008 ms behind Blood on startup and 0.010 ms behind on stdin. Both
wall-clock sample sets overlapped. For stdin, compared with the previous
Kujo binary on that runner, total CPU rose from 2.183 to 2.292 ms and system
CPU from 1.109 to 1.238 ms. That slowdown was already visible before the
shared block counter was introduced. Dense serial wall time rose from
58.462 to 59.517 ms, while total CPU fell from 10.323 to 9.925 ms.
[Prior timing samples](evidence/serial-ignore-and-dense-output-linux.json)

## Changes and verification

- Reuse a single root metadata lookup during CLI setup. The opened descriptor
  still undergoes regular-file validation.
- Qualification of a larger read window and a revised fixed-string count
  path reduced traced stdin reads from 271 to 73, but raised the median
  stdin CPU cost from 3.594 to 8.993 ms on the AMD EPYC 7763 runner.
  The traced reads themselves took 3.470 ms before and 7.818 ms after.
  Large literal and dense line counts each added about 5.5 ms of CPU,
  mostly system time. The isolated result supports removing the larger
  window. The kernel-level cause remains unverified. The
  candidate won 8 of 26 against Blood, compared with 12 for its baseline on
  that runner. The final implementation restores the established count and
  reader paths. [Rejected build samples](evidence/regular-stdin-and-vcs-ignore-rejected-linux.json)
- Short ASCII globs parse into one pre-sized token buffer. Ancestor matching
  visits each parent once and can borrow the original absolute path for a
  proven canonical root. Scoped parent compilation skips unrelated anchored
  extension rules handled by an infallible one-star byte matcher.
- The prior Linux diagnostic attributed roughly 0.36 ms of the matching
  filenames gap and 0.42 ms of match output to extra ignore work on Kujo’s
  source tree. A fresh Intel macOS sample found glob parsing ahead of matcher
  construction in the remaining ancestor setup. The selected changes target
  parser allocation, redundant path work, and unrelated extension rules.
  Parallel traversal also shares the existing matcher when a complete
  descendant listing adds no rules or repository boundary.

The in-process Intel macOS control walked the real source tree in 2.809 ms
before and 2.561 ms after with VCS rules. The VCS-disabled control stayed
near 1.31 ms. The one-file fixture with the same ignore rules moved from
1.139 to 1.044 ms per walk. Both builds enumerated identical paths, and
each sample consisted of 100 walks. The local CLI trials were mixed on
repository output, so the hosted run supplies the end-to-end comparison.
[Raw local controls](evidence/regular-stdin-and-vcs-ignore-local.json)

Local Intel macOS checks passed 229 pinned-ripgrep CLI comparisons and
288 regular stdin and explicit-file boundary comparisons. The scoped
engine suite passed 60 tests. The vendored parser passed 360 tests and
five doctests. An independent ignore review passed 224 tests, seven
doctests, and 114 path spelling and scope comparisons for the
ancestor rewrite and pruning. Another 75 parallel fixture combinations
matched the prior binary after the parallel reuse change. Shipcheck
passed with four repository warnings.

The local count boundary checks cover the experimental path. The Linux
benchmark and tests below use the restored count path. The VCS controls
cover the retained ignore changes. Shipcheck's gate returned 16 passes
and zero warnings on the final source checkout.

## Linux syscall controls

Traced stdin issued 271 read calls in the prior binary and
271 in the current binary. Startup issued 7
metadata calls before and 6 after across
statx, fstat, and newfstatat. The elapsed medians below come from
untraced diagnostic repetitions. [Raw controls and traces](evidence/regular-stdin-and-vcs-ignore-profile.json)

| Workload | Prior Kujo rg (ms) | Kujo rg (ms) | Blood (ms) |
| --- | ---: | ---: | ---: |
| filenames | 2.678 | 2.670 | 2.218 |
| filenames-single | 2.659 | 2.895 | 2.194 |
| filenames-no-ignore | 1.965 | 1.868 | 1.979 |
| output | 3.578 | 3.507 | 2.887 |
| output-single | 4.497 | 4.460 | 3.413 |
| output-no-ignore | 2.691 | 2.772 | 2.658 |
| startup | 0.863 | 0.875 | 0.936 |
| standard-input | 3.174 | 3.271 | 3.288 |

With VCS rules enabled, the remaining hosted gaps were about 0.45 ms for
matching filenames and 0.62 ms for match output. In the VCS-disabled
control, Kujo led on filenames and trailed by 0.11 ms on output. This
puts the excess ignore-related gap at roughly half a millisecond in each
diagnostic. The main suite also still favored Blood on both repo
workloads. The walker-only 8.8% gain did not translate to the same
end-to-end improvement.

## Wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | ripgrep | bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.872 | 0.880 | 1.677 | 1.798 | 0.928 | 0.632 |
| large-literal | 3.579 | 3.568 | 4.516 | 4.019 | 2.958 | 6.087 |
| large-no-match | 3.240 | 3.237 | 4.298 | 3.678 | 3.264 | 8.491 |
| large-literals | 3.234 | 3.291 | 4.255 | 5.235 | 3.727 | 8.845 |
| large-regex | 4.039 | 3.984 | 5.094 | 4.185 | 3.861 | 2.716 |
| common-count-lines | 5.999 | 5.995 | 7.070 | 17.065 | 9.157 | 10.020 |
| common-output | 86.695 | 87.782 | 87.528 | 100.914 | 87.801 | 93.955 |
| common-prefixed-output | 175.504 | 173.636 | 176.033 | 204.786 | 176.092 | 204.449 |
| standard-input | 3.638 | 3.570 | 4.644 | 4.672 | 3.612 | 6.061 |
| tree-one-thread | 2.411 | 2.447 | 3.263 | 3.733 | 1.962 | 1.686 |
| tree-four-threads | 2.463 | 2.492 | 3.453 | 5.118 | 2.029 | — |
| tree-sparse-one-thread | 5.368 | 5.363 | 6.338 | 6.352 | 4.816 | 4.626 |
| tree-sparse-four-threads | 3.613 | 3.588 | 4.638 | 6.472 | 3.419 | — |
| tree-sparse-line-count | 3.654 | 3.581 | 4.603 | 6.591 | 3.406 | — |
| tree-sparse-file-list | 2.150 | 2.119 | 3.122 | 3.938 | 2.184 | — |
| tree-dense-one-thread | 78.232 | 78.550 | 79.829 | 90.355 | 78.903 | 89.909 |
| tree-dense-four-threads | 78.078 | 78.178 | 79.615 | 80.386 | 78.644 | — |
| repo-fn-output | 5.806 | 5.783 | 6.905 | 12.022 | 4.885 | 16.299 |
| repo-fn-file-list | 2.986 | 2.933 | 3.861 | 9.495 | 2.399 | 2.339 |
| repo-fn-line-count | 3.283 | 3.208 | 4.215 | 10.230 | 2.913 | — |
| kujo-source-tree | 3.563 | 3.532 | 4.439 | 7.922 | 2.968 | — |
| tree-compressed-gzip | 3.197 | 3.032 | 4.149 | 14.973 | 3.642 | — |
| tree-compressed-zstd | 2.591 | 2.596 | 3.628 | 19.491 | 2.114 | — |
| fixed-pattern-file-1000 | 1.532 | 1.520 | 2.417 | 6.973 | 4.070 | 1.526 |
| fixed-pattern-file-10000 | 4.302 | 4.368 | 5.356 | 20.950 | 11.865 | 8.538 |
| source-tree-file-list | 2.645 | 2.645 | 3.702 | 3.378 | 2.708 | 2.673 |

Same-runner median CPU for stdin was 3.370 ms
before and 3.332 ms after. Dense serial median CPU was
17.823 ms before and
17.730 ms after.

## Platform checks

| Runner | Passed | Skips | CI result |
| --- | ---: | ---: | --- |
| linux-x64 | 231 | 0 | Passed |
| linux-arm64 | 231 | 0 | Passed |
| macos-x64 | 229 | 1 | Passed |
| macos-arm64 | 229 | 1 | Passed |
| windows-x64 | 225 | 3 | Passed |

The [benchmark harness](../../scripts/native_search_verify.py) and the
qualification workflow reproduce the comparison. RunLedger receipt
`2026-12-13-gpt-6-recover-native-search-regressions-and-profile-vcs-ignore-with-the-blood-suite-001`.
