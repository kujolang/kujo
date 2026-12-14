# Direct buffered output and local parallel leaves

[CI run 49323043809](https://github.com/kujolang/kujo/actions/runs/49323043809)
compared optimized Kujo `0fcb99e6b53cd9f34d817106db9f3c23621632df` with `74cee0c6703586805d1a80f0eb934c75bc1fc008` on one Linux x64 runner (Intel(R) Xeon(R) 6973P-C).
The suite used the same 26 workloads, two warmups, 11 repetitions, and output
equivalence checks before timing. It compared Blood bgrep 0.1.7, ripgrep 16.0.0
at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 16/26 | 26/26 | 12/17 |
| Kujo rg | 17/26 | 26/26 | 11/17 |
| kujo grep | 5/26 | 21/26 | 10/17 |

Kujo rg gained `startup`, `tree-sparse-four-threads` against Blood and lost `tree-sparse-file-list`.
Blood remains ahead or tied on `large-literal`, `tree-one-thread`, `tree-four-threads`, `tree-sparse-one-thread`, `tree-sparse-file-list`, `repo-fn-output`, `repo-fn-file-list`, `tree-compressed-zstd`, `source-tree-file-list`. The geometric mean
wall-time ratio to Blood was 0.889 for prior Kujo rg
and 0.889 for the candidate across the 26 workloads.

## Changes

- Write buffered normal output to the Unix stdout descriptor when it refers
  to a regular file, avoiding the extra line buffer for ordinary redirected
  output. Pipes and terminals retain their existing paths.
- Match a case-sensitive literal against the full record when it excludes its
  separator and CRLF trimming is disabled.
- Retain one eligible regular leaf on each parallel directory worker. Publish
  other work before searching that leaf.

Independent review covered stdout ownership, record boundaries, and
walker cancellation, filtering and depth limits.

## Linux wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.810 | 0.776 | 1.523 | 0.806 | 1.520 | 0.553 |
| large-literal | 2.727 | 2.714 | 3.648 | 2.687 | 3.622 | 4.909 |
| large-no-match | 2.396 | 2.347 | 3.365 | 2.775 | 3.286 | 6.993 |
| large-literals | 3.024 | 2.873 | 3.999 | 3.259 | 4.953 | 6.901 |
| large-regex | 2.786 | 2.754 | 3.614 | 3.057 | 3.437 | 2.310 |
| common-count-lines | 4.665 | 4.685 | 5.622 | 7.015 | 12.686 | 7.457 |
| common-output | 74.352 | 75.605 | 75.517 | 78.427 | 87.724 | 82.052 |
| common-prefixed-output | 150.430 | 153.100 | 151.864 | 157.575 | 177.638 | 175.156 |
| standard-input | 2.567 | 2.525 | 3.412 | 3.048 | 3.848 | 5.011 |
| tree-one-thread | 1.868 | 1.841 | 2.631 | 1.804 | 3.338 | 1.593 |
| tree-four-threads | 1.830 | 1.858 | 2.589 | 1.821 | 4.548 | — |
| tree-sparse-one-thread | 3.871 | 3.896 | 4.745 | 3.637 | 4.791 | 3.407 |
| tree-sparse-four-threads | 2.825 | 2.736 | 3.657 | 2.807 | 5.967 | — |
| tree-sparse-line-count | 2.755 | 2.746 | 3.570 | 2.793 | 5.344 | — |
| tree-sparse-file-list | 1.984 | 2.030 | 2.995 | 2.013 | 4.108 | — |
| tree-dense-one-thread | 68.537 | 69.346 | 70.569 | 70.277 | 78.536 | 78.172 |
| tree-dense-four-threads | 70.047 | 69.839 | 71.598 | 71.114 | 72.657 | — |
| repo-fn-output | 4.297 | 4.374 | 5.483 | 4.272 | 9.919 | 12.288 |
| repo-fn-file-list | 2.047 | 2.086 | 3.022 | 2.039 | 8.021 | 1.917 |
| repo-fn-line-count | 2.251 | 2.212 | 3.180 | 2.397 | 7.619 | — |
| kujo-source-tree | 2.442 | 2.473 | 3.384 | 2.504 | 6.093 | — |
| tree-compressed-gzip | 2.086 | 2.108 | 3.070 | 2.746 | 11.905 | — |
| tree-compressed-zstd | 1.777 | 1.802 | 2.707 | 1.698 | 15.819 | — |
| fixed-pattern-file-1000 | 1.320 | 1.366 | 2.182 | 3.110 | 5.421 | 1.342 |
| fixed-pattern-file-10000 | 3.548 | 3.608 | 4.550 | 9.362 | 15.772 | 7.229 |
| source-tree-file-list | 2.096 | 2.084 | 2.899 | 2.080 | 2.674 | 2.115 |

The sparse four-thread listing median fell from
2.825 ms to
2.736 ms. Sparse parallel file
enumeration moved from 1.984
ms to 2.030 ms. Real repository
filename-only search moved from 2.047
ms to 2.086 ms. These timings compare both
source changes together and cannot attribute a row to one change on its own.

## Selected Linux CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 2.330 | 2.328 | 2.278 |
| common-output | 15.649 | 15.909 | 19.406 |
| common-prefixed-output | 29.360 | 28.305 | 32.442 |
| tree-one-thread | 1.493 | 1.516 | 1.441 |
| tree-sparse-one-thread | 3.528 | 3.533 | 3.243 |
| tree-sparse-four-threads | 6.651 | 6.576 | 6.205 |
| tree-sparse-line-count | 6.757 | 6.653 | 6.385 |
| tree-dense-one-thread | 13.340 | 13.463 | 14.640 |
| tree-dense-four-threads | 23.156 | 22.712 | 15.285 |
| repo-fn-file-list | 2.926 | 2.935 | 2.832 |
| kujo-source-tree | 2.089 | 2.129 | 2.130 |

[Raw Linux samples, hardware, CPU time, and peak RSS](evidence/direct-output-and-parallel-leaves-linux.json)

Reproduce with the locked release builds and the unchanged
[qualification workflow](../../.github/workflows/native-search-qualification.yml).

## Common-output controls

| Build | Minimum wall ms | Maximum wall ms |
| --- | ---: | ---: |
| Prior Kujo rg | 73.533 | 79.877 |
| Kujo rg | 73.444 | 93.792 |
| Blood | 76.593 | 80.172 |

## Prefixed-output controls in milliseconds

The main suite's prefixed-output wall median changed from
150.430 ms to 153.100 ms.
Its CPU median changed from 29.360 ms to
28.305 ms. A separate control on the same host compared three
stdout sinks after checking identical output.

| Stdout sink | Prior Kujo rg wall | Kujo rg wall | Blood wall |
| --- | ---: | ---: | ---: |
| discard | 9.140 | 9.020 | 12.533 |
| regular | 144.665 | 144.863 | 148.558 |
| tmpfs | 20.122 | 20.054 | 23.691 |

[Raw stdout sink measurements](evidence/direct-output-and-parallel-leaves-stdout-control.json)

## Repository profiling controls in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 1.931 | 1.691 | 1.699 |
| filenames-single | 1.739 | 2.031 | 1.831 |
| filenames-no-ignore | 1.401 | 1.611 | 1.745 |
| output | 2.239 | 2.462 | 2.493 |
| output-single | 2.707 | 3.001 | 2.991 |
| output-no-ignore | 2.091 | 2.193 | 2.383 |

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

[Paired controls and syscall counts](evidence/direct-output-and-parallel-leaves-repo-profile.json)

## Scoped Intel Mac controls in milliseconds

The scoped release binary exercised the same search modules. Each row used
five warmups and 31 interleaved pairs on the same host, verified equivalent
exit status and records, and redirected stdout to the named sink. Relative input paths kept the
per-record path prefix constant across builds. Regular-file output hashes were
verified separately before timing. The
regular-file trials were sensitive to storage and background activity.

| Workload and sink | Prior wall | Prior CPU | Candidate wall | Candidate CPU |
| --- | ---: | ---: | ---: | ---: |
| startup:discard | 12.949 | 9.323 | 12.975 | 9.214 |
| sparse-count:discard | 50.014 | 138.551 | 51.079 | 139.801 |
| sparse-parallel:discard | 51.479 | 138.958 | 52.029 | 140.279 |
| dense-serial:discard | 48.258 | 42.016 | 49.763 | 42.262 |
| dense-serial:file | 109.458 | 74.748 | 110.256 | 72.715 |
| dense-parallel:discard | 38.235 | 72.643 | 40.420 | 73.158 |
| dense-parallel:file | 91.727 | 104.320 | 97.156 | 103.875 |
| mixed:discard | 58.274 | 49.625 | 56.953 | 48.358 |
| mixed:file | 91.358 | 68.327 | 84.677 | 61.190 |
| sparse:discard | 148.204 | 134.874 | 149.423 | 134.070 |
| repo-list:discard | 31.987 | 48.649 | 31.352 | 49.570 |
| repo-type-count:discard | 46.140 | 38.980 | 46.324 | 40.096 |
| common-output:discard | 39.851 | 32.264 | 37.861 | 30.661 |
| common-output:file | 181.050 | 113.962 | 273.916 | 98.329 |

[Raw paired Mac samples](evidence/direct-output-and-parallel-leaves-macos.json)

## Physical read-size control

A separate warm-cache Intel Mac probe isolated positional reads and byte
scanning on the same 5,871,900-byte mixed-record corpus.
It kept logical scanning at 64 KiB and verified a common checksum over the
positions of the sampled byte. Trials used five warmups and 41 interleaved
samples per physical read size, with eight scans per sample.

| Physical read KiB | Wall ms | Process CPU ms |
| ---: | ---: | ---: |
| 64 | 68.794 | 64.080 |
| 128 | 67.090 | 61.554 |
| 256 | 66.936 | 61.575 |
| 512 | 68.485 | 63.525 |
| 1024 | 69.039 | 63.845 |

This control measures the read and scan loop. Kujo's read sizes are unchanged.
[Raw read-size samples](evidence/direct-output-and-parallel-leaves-readahead-probe.json)

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | — | — | cancelled |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

Command and native API contracts passed on each completed platform job. GitHub could not allocate macos-arm64 hosted runner capacity in either attempt. No macOS ARM64 job executed for this revision.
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
`2026-12-14-gpt-6-qualify-direct-buffered-output-and-parallel-leaf-scheduling-001`.
