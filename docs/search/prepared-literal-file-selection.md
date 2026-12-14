# Prepared recursive literal file selection

[CI run 49314469973](https://github.com/kujolang/kujo/actions/runs/49314469973)
compared optimized Kujo `74cee0c6703586805d1a80f0eb934c75bc1fc008` with `9c125d304655e00568b9a7f2fa59a830656bcfe4` on one Linux x64 runner (INTEL(R) XEON(R) PLATINUM 8573C).
The suite used the same 26 workloads, two warmups, 11 repetitions, and output
equivalence checks before timing. It compared Blood bgrep 0.1.7, ripgrep 16.0.0
at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 19/26 | 26/26 | 11/17 |
| Kujo rg | 20/26 | 26/26 | 11/17 |
| kujo grep | 4/26 | 23/26 | 10/17 |

Kujo rg gained `tree-sparse-four-threads`, `kujo-source-tree` against Blood and lost `common-output`.
Blood remains ahead or tied on `large-literal`, `common-output`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-line-count`, `repo-fn-file-list`. The geometric mean
wall-time ratio to Blood was 0.883 for prior Kujo rg
and 0.873 for the candidate across the 26 workloads.

The sparse four-thread median fell from 3.646 ms to 3.542 ms, with Blood
at 3.549 ms. Their samples overlapped. The single-thread source tree
fell from 3.485 ms to 3.271 ms, with Blood at 3.281 ms. The standalone
common-output median rose from 70.260 ms to 78.225 ms, while its CPU
median moved from 20.497 ms to 20.357 ms. The wall samples overlapped.
The previous report ran on an AMD EPYC 9V45. This run compares both
Kujo builds on an Intel Xeon Platinum 8573C.

## Changes

- Prepare the ordinary Unix recursive literal listing once per invocation.
  File selection opens and validates each descriptor and then calls the
  short scanner directly. Transformed inputs, explicit files, alternate
  encodings and stdin use the general path.
- Return three outcomes from the short scanner. Binary detection examines
  the current buffer before accepting a match. An unterminated matching
  record still waits for a real EOF.
- Check each walk entry's known file type once. Rule-free entries bypass
  ignore path normalization and still apply the hidden-entry rules.

Independent review covered the fast-path gate, decoder fallback, read
errors and cancellation, and stdin and root symlink selection. A new
differential test exercises recursive literal filename output with an
external preprocessor enabled.

## Linux wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.929 | 0.948 | 1.901 | 0.971 | 1.963 | 0.663 |
| large-literal | 3.601 | 3.427 | 4.715 | 3.319 | 4.868 | 6.406 |
| large-no-match | 2.904 | 2.861 | 4.081 | 3.427 | 4.101 | 8.679 |
| large-literals | 3.698 | 3.445 | 4.848 | 3.956 | 5.778 | 9.298 |
| large-regex | 3.905 | 3.634 | 5.013 | 4.094 | 4.710 | 2.911 |
| common-count-lines | 6.828 | 6.888 | 8.071 | 10.031 | 18.400 | 10.757 |
| common-output | 70.260 | 78.225 | 79.470 | 74.021 | 90.964 | 79.934 |
| common-prefixed-output | 169.663 | 169.354 | 171.231 | 172.957 | 203.674 | 202.064 |
| standard-input | 3.336 | 3.297 | 4.484 | 3.947 | 5.153 | 6.338 |
| tree-one-thread | 2.267 | 2.171 | 3.427 | 2.146 | 4.064 | 1.823 |
| tree-four-threads | 2.179 | 2.142 | 3.373 | 2.246 | 5.306 | — |
| tree-sparse-one-thread | 5.441 | 5.407 | 6.757 | 5.007 | 6.661 | 4.740 |
| tree-sparse-four-threads | 3.646 | 3.542 | 4.757 | 3.549 | 6.830 | — |
| tree-sparse-line-count | 3.693 | 3.670 | 4.918 | 3.620 | 6.172 | — |
| tree-sparse-file-list | 2.115 | 2.075 | 3.151 | 2.198 | 3.955 | — |
| tree-dense-one-thread | 67.788 | 68.511 | 71.502 | 69.916 | 81.148 | 81.238 |
| tree-dense-four-threads | 68.368 | 68.734 | 70.707 | 69.895 | 73.567 | — |
| repo-fn-output | 3.953 | 3.953 | 5.353 | 4.036 | 11.169 | 15.451 |
| repo-fn-file-list | 2.592 | 2.639 | 3.822 | 2.558 | 10.069 | 2.493 |
| repo-fn-line-count | 2.869 | 2.878 | 4.146 | 3.126 | 10.434 | — |
| kujo-source-tree | 3.485 | 3.271 | 4.601 | 3.281 | 8.458 | — |
| tree-compressed-gzip | 2.779 | 2.690 | 4.079 | 3.757 | 15.947 | — |
| tree-compressed-zstd | 2.181 | 2.155 | 3.445 | 2.268 | 20.813 | — |
| fixed-pattern-file-1000 | 1.692 | 1.694 | 2.823 | 4.499 | 7.607 | 1.616 |
| fixed-pattern-file-10000 | 4.559 | 4.429 | 5.803 | 12.727 | 22.009 | 8.976 |
| source-tree-file-list | 2.909 | 2.874 | 4.228 | 3.045 | 3.778 | 2.930 |

## Selected Linux CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| tree-one-thread | 1.950 | 1.892 | 1.829 |
| tree-sparse-one-thread | 5.196 | 5.140 | 4.737 |
| tree-sparse-four-threads | 9.361 | 9.282 | 8.562 |
| tree-dense-one-thread | 17.209 | 17.029 | 18.750 |
| tree-dense-four-threads | 28.203 | 28.134 | 18.802 |
| repo-fn-file-list | 3.981 | 3.896 | 3.785 |
| kujo-source-tree | 3.069 | 2.922 | 2.901 |

[Raw Linux samples, hardware, CPU time, and peak RSS](evidence/prepared-literal-file-selection-linux.json)

Reproduce with the locked release builds and the unchanged
[qualification workflow](../../.github/workflows/native-search-qualification.yml).

## Prefixed-output controls in milliseconds

The main suite's prefixed-output wall median increased from
169.663 ms to 169.354 ms.
Its CPU median changed from 37.480 ms to
37.274 ms. Main-suite wall-clock ranges overlapped. A separate control on the same host compared three
stdout sinks after checking identical output.

| Stdout sink | Prior Kujo rg wall | Kujo rg wall | Blood wall |
| --- | ---: | ---: | ---: |
| discard | 12.720 | 12.587 | 16.089 |
| regular | 150.182 | 150.851 | 163.004 |
| tmpfs | 24.613 | 24.359 | 28.402 |

[Raw stdout sink measurements](evidence/prepared-literal-file-selection-stdout-control.json)

## Repository profiling controls in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 2.468 | 2.315 | 2.350 |
| filenames-single | 2.436 | 2.376 | 2.156 |
| filenames-no-ignore | 1.863 | 1.842 | 2.034 |
| output | 2.977 | 3.042 | 3.082 |
| output-single | 3.951 | 3.733 | 3.590 |
| output-no-ignore | 2.727 | 2.710 | 2.860 |

The profile reran result-equivalent real repository cases after the main
benchmark. The raw syscall summaries record the descriptor validation cost
for matching-file listings. Timing under tracing is excluded from the medians.

| Syscall in the single-thread filename trace | Kujo rg | Blood |
| --- | ---: | ---: |
| openat | 182 | 204 |
| fstat | 159 | 0 |
| newfstatat | 18 | 8 |
| pread64 | 168 | 4 |
| read | 11 | 171 |
| getdents64 | 28 | 28 |

These counts describe observed kernel calls in this profile. The number of
directory reads is comparable. Kujo validates each opened input descriptor
before running the scanner, which accounts for its additional metadata calls.

[Paired controls and syscall counts](evidence/prepared-literal-file-selection-repo-profile.json)

## Scoped Intel Mac controls in milliseconds

The scoped release binary exercised the same search modules. Each row used
five warmups and 31 interleaved pairs on the same host, verified equivalent
exit status and records, and redirected stdout to the named sink. The
regular-file trials were sensitive to storage and background activity.

| Workload and sink | Prior wall | Prior CPU | Candidate wall | Candidate CPU |
| --- | ---: | ---: | ---: | ---: |
| startup:discard | 22.747 | 15.576 | 21.794 | 14.336 |
| sparse-count:discard | 48.732 | 127.097 | 48.091 | 129.026 |
| sparse-parallel:discard | 47.700 | 127.140 | 48.359 | 123.222 |
| sparse:discard | 116.906 | 108.813 | 115.416 | 106.535 |
| repo-list:discard | 26.619 | 48.103 | 26.560 | 47.189 |
| repo-type-count:discard | 42.120 | 35.361 | 40.858 | 34.871 |

[Raw paired Mac samples](evidence/prepared-literal-file-selection-macos.json)

## Parent ignore discovery control

The alternate reader enumerated at most 33 names per ancestor to prove
which ignore files were present. It used the ordinary rule probes after
an incomplete listing, an unreadable directory, or an ambiguous spelling.
The Intel Mac control checked equal output before running 41 interleaved
pairs after five warmups.

| Workload | Direct wall ms | Direct CPU ms | Inventory wall ms | Inventory CPU ms |
| --- | ---: | ---: | ---: | ---: |
| small-ignore-tree:discard | 10.603 | 8.118 | 12.062 | 9.817 |
| small-parent-rules:discard | 10.362 | 7.873 | 11.815 | 9.052 |
| small-ignore-disabled:discard | 8.318 | 6.091 | 8.400 | 5.968 |
| repo-list:discard | 12.699 | 25.649 | 13.276 | 28.726 |
| repo-list-serial:discard | 17.775 | 15.596 | 18.792 | 16.396 |

Inventory was slower on the ignore-enabled fixtures. The released
comparison keeps direct ancestor probes.
[Ancestor discovery samples](evidence/prepared-literal-file-selection-ancestor-inventory.json)

## Cached pathname lookup control

A Linux x86-64 VM test searched through 1,280 warm, 192-byte tmpfs files
under an absolute nested path. It compared ordinary open with
`openat2(RESOLVE_CACHED)` followed by the same descriptor type check,
positional read, checksum and close. Both produced the same checksum.
The cached lookup accepted all 1,280 warm paths without falling back.
Each result summarizes 101 interleaved trials after five warmups.

| Open mode | Wall ms | Process CPU ms | VM cgroup CPU ms |
| --- | ---: | ---: | ---: |
| scalar | 24.656 | 22.885 | 23.000 |
| cached-open | 24.155 | 23.119 | 24.000 |

Cached lookup lowered the wall median slightly and used slightly more
process CPU. Kujo keeps the ordinary open path.
[Cached pathname samples](evidence/prepared-literal-file-selection-cached-open.json) ·
[Linux openat2 documentation](https://www.kernel.org/pub/linux/docs/man-pages/book/man-pages-6.13.pdf#page=566)

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | 232 | 1 | success |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

Command and native API contracts passed on all five platform jobs.
The scoped Intel Mac suite passed 64 tests and the vendored ignore suite
passed 233 tests. The standalone additionally passed 232 pinned-oracle
cases on Intel macOS, with one platform capability skip. Shipcheck's Kujo gate passed with 12/16
checks and 4 advisory warnings. The warnings concern discovering
lint and format commands, a Kennel manifest, and a Kujo entry point.

The earlier [late-NUL boundary mismatch](evidence/numbered-output-and-ancestor-cache-binary-boundary.json)
remains a separate compatibility issue. This round still opens each input
and validates the opened descriptor as a regular file before reading it.
The syscall profiles distinguish that work from directory enumeration and
matcher CPU time.

RunLedger receipt
`2026-12-14-gpt-6-qualify-prepared-literal-file-selection-001`.
