# Parallel output batches and short literal scanning

[CI run 49338998851](https://github.com/kujolang/kujo/actions/runs/49338998851)
compared optimized Kujo `4bcb36efb7fa93460b34090dbf00682eaa0a1e83` with `0fcb99e6b53cd9f34d817106db9f3c23621632df` on one Linux x64 runner (Intel(R) Xeon(R) 6973P-C).
The suite used the same 26 workloads, two warmups, 11 repetitions, and output
equivalence checks before timing. It compared Blood bgrep 0.1.7, ripgrep 16.0.0
at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable workloads. The first CI attempt reached the end of timing,
then failed while writing the report because the extracted fixture helper
left the working-directory variable out of scope. The repair was smoke
tested with a live benchmark before this rerun. No results from the
failed attempt enter this report.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 22/26 | 26/26 | 11/17 |
| Kujo rg | 19/26 | 26/26 | 12/17 |
| kujo grep | 5/26 | 22/26 | 10/17 |

Kujo rg gained none against Blood and lost `tree-four-threads`, `tree-sparse-four-threads`, `tree-sparse-line-count`.
Blood remains ahead or tied on `large-literal`, `tree-one-thread`, `tree-four-threads`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `repo-fn-output`. The geometric mean
wall-time ratio to Blood was 0.872 for prior Kujo rg
and 0.881 for the candidate across the 26 workloads.

The combined candidate was rejected for promotion. It reduced process CPU
slightly in the benchmark's real-repository match output, but its median wall
time was effectively unchanged, and it lost three Blood comparisons on the
same runner. The parallel output change was reverted in `c847a8f3`. The
[isolated short filename trial](short-literal-file-listing.md) was also reverted after qualification.

## Changes under test

- Append each parallel file's normal output to its worker's pending batch.
  Publishing small results no longer copies them from a separate file buffer.
  The file boundary still marks the rollback point. Large files keep the
  bounded spill path and publish complete file output.
- Bypass a second candidate search for short filename literals. The scanner
  still checks each relevant chunk for NULs before deciding a file matches.

The starting profiles showed 383 positional reads in the single-worker
real-repository match output mode, compared with 201 ordinary reads for
Blood. File listing also used 159 descriptor checks compared with zero
`fstat` calls for Blood. Descriptor validation and end-of-input checks
remain in place. This change removes redundant work in userspace while
retaining the input and error-handling contracts.

Independent review covered per-file rollback, spill retention, write order,
binary detection and benchmark environment isolation. Unit tests exercise
spilling and discarding a current file after accepting an earlier batch.

## Linux wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.670 | 0.697 | 1.388 | 0.726 | 1.439 | 0.497 |
| large-literal | 2.583 | 2.584 | 3.542 | 2.506 | 3.559 | 4.951 |
| large-no-match | 2.119 | 2.142 | 3.042 | 2.572 | 2.991 | 6.348 |
| large-literals | 2.621 | 2.615 | 3.694 | 2.987 | 4.743 | 6.529 |
| large-regex | 2.740 | 2.701 | 3.692 | 3.079 | 3.486 | 2.249 |
| common-count-lines | 4.738 | 4.809 | 6.029 | 7.210 | 13.025 | 7.586 |
| common-output | 74.683 | 74.750 | 77.358 | 79.218 | 89.074 | 81.750 |
| common-prefixed-output | 150.692 | 152.601 | 153.603 | 154.367 | 176.769 | 174.270 |
| standard-input | 2.452 | 2.484 | 3.511 | 2.982 | 3.823 | 4.667 |
| tree-one-thread | 1.704 | 1.703 | 2.571 | 1.604 | 2.893 | 1.455 |
| tree-four-threads | 1.737 | 1.788 | 2.670 | 1.774 | 4.466 | — |
| tree-sparse-one-thread | 4.394 | 4.466 | 5.421 | 4.056 | 5.413 | 3.869 |
| tree-sparse-four-threads | 2.676 | 2.707 | 3.649 | 2.679 | 6.005 | — |
| tree-sparse-line-count | 2.717 | 2.734 | 3.762 | 2.727 | 5.518 | — |
| tree-sparse-file-list | 1.727 | 1.774 | 2.698 | 1.801 | 3.611 | — |
| tree-dense-one-thread | 68.733 | 68.549 | 70.565 | 70.137 | 78.488 | 76.723 |
| tree-dense-four-threads | 69.605 | 69.708 | 70.955 | 70.243 | 72.309 | — |
| repo-fn-output | 4.626 | 4.634 | 5.783 | 4.578 | 10.740 | 14.082 |
| repo-fn-file-list | 2.029 | 2.047 | 3.091 | 2.072 | 8.216 | 1.876 |
| repo-fn-line-count | 2.236 | 2.269 | 3.341 | 2.473 | 7.573 | — |
| kujo-source-tree | 2.343 | 2.405 | 3.292 | 2.410 | 5.915 | — |
| tree-compressed-gzip | 2.265 | 2.263 | 3.454 | 3.037 | 12.792 | — |
| tree-compressed-zstd | 1.824 | 1.914 | 3.063 | 1.948 | 17.241 | — |
| fixed-pattern-file-1000 | 1.452 | 1.406 | 2.585 | 3.503 | 6.141 | 1.407 |
| fixed-pattern-file-10000 | 3.900 | 3.991 | 5.036 | 10.680 | 18.012 | 7.858 |
| source-tree-file-list | 2.087 | 2.131 | 3.101 | 2.169 | 2.738 | 2.142 |

## Profiles of the nine previous losses

These follow-up controls replayed the nine original workloads against both
Kujo revisions and Blood, using the benchmark fixture builder and sanitized
environment. They checked identical output first. Times are medians over
11 untraced samples on the CI host. The attached syscall summaries come
from separate `strace -f -c` runs.

| Workload | Prior wall ms | Candidate wall ms | Blood wall ms | Prior CPU ms | Candidate CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| large-literal | 2.445 | 2.475 | 2.436 | 2.109 | 2.124 | 2.130 |
| tree-one-thread | 1.641 | 1.683 | 1.622 | 1.316 | 1.332 | 1.286 |
| tree-four-threads | 1.715 | 1.713 | 1.801 | 2.486 | 2.460 | 2.362 |
| tree-sparse-one-thread | 3.809 | 3.850 | 3.576 | 3.424 | 3.458 | 3.192 |
| tree-sparse-file-list | 1.632 | 1.608 | 1.645 | 2.281 | 2.286 | 2.159 |
| repo-fn-output | 4.533 | 4.558 | 4.705 | 4.895 | 4.871 | 4.659 |
| repo-fn-file-list | 2.000 | 1.956 | 1.993 | 2.890 | 2.817 | 2.742 |
| tree-compressed-zstd | 1.668 | 1.709 | 1.668 | 2.418 | 2.470 | 1.311 |
| source-tree-file-list | 2.063 | 2.065 | 2.050 | 1.694 | 1.710 | 1.747 |

[Raw wall time, process CPU and syscall profiles](evidence/parallel-output-batches-loss-profiles.json)

## Selected Linux CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 2.237 | 2.194 | 2.177 |
| common-output | 15.924 | 16.018 | 19.336 |
| common-prefixed-output | 28.685 | 29.130 | 32.387 |
| repo-fn-output | 5.564 | 5.468 | 5.145 |
| tree-compressed-zstd | 2.719 | 2.800 | 1.622 |
| tree-one-thread | 1.314 | 1.346 | 1.257 |
| tree-sparse-one-thread | 4.004 | 4.030 | 3.712 |
| tree-sparse-four-threads | 6.520 | 6.532 | 6.023 |
| tree-sparse-line-count | 6.628 | 6.610 | 6.237 |
| tree-dense-one-thread | 13.036 | 13.234 | 14.595 |
| tree-dense-four-threads | 22.687 | 22.612 | 14.917 |
| repo-fn-file-list | 2.880 | 2.901 | 2.855 |
| kujo-source-tree | 1.996 | 2.049 | 2.050 |

## Peak resident memory medians in MiB

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| repo-fn-output | 5.25 | 5.12 | 6.12 |
| tree-dense-four-threads | 12.50 | 12.38 | 5.50 |
| repo-fn-file-list | 4.62 | 4.62 | 4.75 |

[Raw Linux samples, hardware, CPU time, and peak RSS](evidence/parallel-output-batches-linux.json)

Reproduce with the locked release builds and the unchanged
[qualification workflow](../../.github/workflows/native-search-qualification.yml).

## Common-output controls

| Build | Minimum wall ms | Maximum wall ms |
| --- | ---: | ---: |
| Prior Kujo rg | 74.036 | 76.853 |
| Kujo rg | 74.315 | 78.106 |
| Blood | 77.647 | 82.015 |

## Prefixed-output controls in milliseconds

The main suite's prefixed-output wall median changed from
150.692 ms to 152.601 ms.
Its CPU median changed from 28.685 ms to
29.130 ms. A separate control on the same host compared three
stdout sinks after checking identical output.

| Stdout sink | Prior Kujo rg wall | Kujo rg wall | Blood wall |
| --- | ---: | ---: | ---: |
| discard | 8.953 | 9.001 | 12.658 |
| regular | 142.820 | 143.724 | 146.101 |
| tmpfs | 19.113 | 19.302 | 22.524 |

[Raw stdout sink measurements](evidence/parallel-output-batches-stdout-control.json)

## Repository profiling controls in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 1.827 | 1.649 | 1.618 |
| filenames-single | 1.689 | 1.646 | 1.532 |
| filenames-no-ignore | 1.396 | 1.407 | 1.496 |
| output | 2.408 | 2.154 | 2.231 |
| output-single | 2.636 | 2.782 | 2.704 |
| output-no-ignore | 2.191 | 2.018 | 2.126 |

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

[Paired controls and syscall counts](evidence/parallel-output-batches-repo-profile.json)

## Scoped Intel Mac controls in milliseconds

The scoped release binaries used the shared search modules. Each row used
five warmups and 31 interleaved pairs on the same host, verified equivalent
exit status and records, and redirected stdout to the named sink. Both builds received the same paths. Regular-file output hashes were
verified separately before timing. All scoped sinks and synthetic fixtures used a temporary RAM volume. These trials concern scanner and output changes on this Mac.

| Workload and sink | Prior wall | Prior CPU | Candidate wall | Candidate CPU |
| --- | ---: | ---: | ---: | ---: |
| repo-list:discard | 32.654 | 51.090 | 33.600 | 52.614 |
| repo-list-serial:discard | 49.904 | 38.555 | 47.459 | 37.984 |
| repo-output:discard | 38.966 | 59.388 | 36.379 | 61.279 |
| repo-output:file | 33.951 | 61.922 | 34.337 | 60.276 |
| repo-output-serial:discard | 52.579 | 43.338 | 54.059 | 43.416 |
| repo-output-serial:file | 59.534 | 46.650 | 57.135 | 47.532 |
| sparse:discard | 490.014 | 182.532 | 470.541 | 171.612 |
| sparse-files:discard | 22.570 | 24.353 | 21.960 | 24.062 |
| dense-parallel:discard | 45.513 | 86.863 | 45.739 | 86.538 |
| dense-parallel:file | 57.631 | 94.438 | 57.228 | 95.871 |
| mixed:discard | 59.632 | 49.845 | 62.316 | 49.161 |
| mixed:file | 77.011 | 59.214 | 75.576 | 58.765 |
| common-output:discard | 43.856 | 35.197 | 44.288 | 35.672 |
| common-output:file | 53.209 | 42.548 | 52.623 | 42.151 |

[Raw paired Mac samples](evidence/parallel-output-batches-macos.json)

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | 232 | 1 | success |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

Command and native API contracts passed on all five platform jobs.
The scoped Intel Mac suite passed 66 tests. The standalone additionally passed 234 pinned-oracle
cases on Intel macOS, with 0 capability skips. Shipcheck's Kujo gate passed with 12/16
checks and 4 advisory warnings. The warnings concern discovering
lint and format commands, a Kennel manifest, and a Kujo entry point.

The earlier [late-NUL boundary mismatch](evidence/numbered-output-and-ancestor-cache-binary-boundary.json)
remains a separate compatibility issue. This round still opens each input
and validates the opened descriptor as a regular file before reading it.
The syscall profiles distinguish that work from directory enumeration and
matcher CPU time.

RunLedger receipt
`2026-12-14-gpt-6-qualify-parallel-output-batches-001`.
