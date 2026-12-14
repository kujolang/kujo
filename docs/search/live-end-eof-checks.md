# Live-end EOF checks on Linux

[CI run 49365492794](https://github.com/kujolang/kujo/actions/runs/49365492794)
compared optimized Kujo `23278ff1e15874c2131cf6fbc675dcc7a3a5c7ca` with `e41fdf598838208232597eeb2fa51f5995bee0b6` on one Linux x64 runner (AMD EPYC 9V74 80-Core Processor).
The suite used the same 26 workloads, two warmups, 11 repetitions, and output
equivalence checks before timing. It compared Blood bgrep 0.1.7, ripgrep 16.0.0
at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 17/26 | 26/26 | 12/17 |
| Kujo rg | 14/26 | 25/26 | 10/17 |
| kujo grep | 4/26 | 21/26 | 10/17 |

Kujo rg gained none against Blood and lost `common-prefixed-output`, `tree-dense-one-thread`, `repo-fn-file-list`.
Blood remains ahead or tied on `large-literal`, `common-prefixed-output`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `tree-dense-one-thread`, `tree-dense-four-threads`, `repo-fn-output`, `repo-fn-file-list`, `kujo-source-tree`, `source-tree-file-list`. The geometric mean
wall-time ratio to Blood was 0.918 for prior Kujo rg
and 0.951 for the candidate across the 26 workloads.

The live-seek trial was rejected. It replaced 159 EOF reads one for one,
and the untraced repository-output wall median moved from 4.483 to 4.443 ms
with an interval spanning parity. In the repeated profile, process CPU
increased from 8.745 to 8.874 ms. The score against Blood fell by three
workloads. The prior reader is restored, and CI retains the detailed
syscall accounting.

## EOF checks and append visibility

The [previous trace](recursive-read-ahead.md) counted 159 repository EOF
reads for Kujo and four for Blood. The new reader still makes a live
end-of-file observation at the same point, after it drains the preceding
short read. It uses `SEEK_END` on the already opened regular descriptor.
If the file has grown, it reads the appended bytes at the original offset
and chunk size. Failed or unsupported seeks use the ordinary positional read.

Linux `statx` supplies descriptor type, length and a mount identifier that
the kernel does not recycle. An amortized `fstatfs` check recognizes the
ext family, XFS, Btrfs and tmpfs. Unknown mounts, generated files and
systems without unique mount identifiers retain the existing reader.
The native API, decompression and preprocessing paths are unchanged.

The append test writes data after the initial short read and after
consuming a later partial record. It also checks the original boundary
when the appended chunk includes NUL. Independent review checked mount
identity, unavailability fallbacks, offset ownership and append visibility.
A seek does not generate the read-side permission and notification events
of an attempted read at EOF. Payload access still uses the ordinary
positioned read and its access checks.

| Build | Repository payload reads, one worker | Repository EOF reads, one worker | Repository end seeks, one worker | All read/pread calls, default workers | All seeks, default workers |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prior Kujo rg | 220 | 159 | 0 | 401 | 4 |
| Kujo rg | 220 | 0 | 159 | 242 | 163 |
| Blood | 190 | 4 | 0 | 205 | 0 |

The serial trace attributes operations to repository descriptors. The
aggregate parallel trace includes startup and reads on other descriptors.
A read replaced by a seek still counts as an end check.

| Build | Traced payload reads ms | Traced EOF reads ms | Traced end seeks ms |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 4.960 | 3.095 | 0.000 |
| Kujo rg | 5.107 | 0.000 | 3.158 |
| Blood | 4.871 | 0.092 | 0.000 |

These syscall durations include tracing overhead. Untraced wall
clock and process CPU appear below.
[Raw syscall traces and output hashes](evidence/live-end-eof-checks-repository-reads.json)

## Linux wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.491 | 1.504 | 2.998 | 1.559 | 2.759 | 1.059 |
| large-literal | 4.758 | 4.732 | 6.544 | 4.652 | 6.285 | 7.153 |
| large-no-match | 4.506 | 4.500 | 6.311 | 4.751 | 5.977 | 9.354 |
| large-literals | 4.948 | 4.879 | 6.756 | 4.970 | 7.436 | 10.964 |
| large-regex | 4.909 | 4.969 | 6.778 | 5.127 | 6.175 | 4.215 |
| common-count-lines | 8.140 | 8.062 | 9.941 | 9.776 | 20.914 | 11.916 |
| common-output | 29.085 | 29.396 | 31.041 | 32.000 | 52.479 | 45.574 |
| common-prefixed-output | 56.800 | 90.011 | 57.956 | 63.883 | 136.353 | 95.398 |
| standard-input | 4.492 | 4.506 | 6.170 | 4.833 | 6.288 | 6.922 |
| tree-one-thread | 3.557 | 3.647 | 5.246 | 3.341 | 7.158 | 2.971 |
| tree-four-threads | 2.768 | 2.777 | 4.405 | 2.851 | 6.958 | — |
| tree-sparse-one-thread | 13.329 | 13.429 | 15.157 | 11.790 | 15.575 | 12.129 |
| tree-sparse-four-threads | 5.868 | 5.902 | 7.574 | 5.671 | 9.064 | — |
| tree-sparse-line-count | 6.034 | 6.290 | 8.025 | 5.712 | 8.932 | — |
| tree-sparse-file-list | 2.633 | 2.621 | 4.188 | 2.763 | 4.840 | — |
| tree-dense-one-thread | 25.795 | 42.869 | 27.242 | 26.490 | 42.070 | 42.057 |
| tree-dense-four-threads | 45.886 | 38.741 | 27.202 | 26.982 | 47.370 | — |
| repo-fn-output | 4.483 | 4.443 | 6.248 | 4.434 | 12.838 | 15.160 |
| repo-fn-file-list | 3.202 | 3.296 | 4.972 | 3.222 | 12.415 | 3.390 |
| repo-fn-line-count | 3.517 | 3.580 | 5.309 | 3.778 | 12.856 | — |
| kujo-source-tree | 4.623 | 4.618 | 6.369 | 4.387 | 10.814 | — |
| tree-compressed-gzip | 3.476 | 3.369 | 5.062 | 4.276 | 20.949 | — |
| tree-compressed-zstd | 2.693 | 2.794 | 4.435 | 2.838 | 30.167 | — |
| fixed-pattern-file-1000 | 2.072 | 2.108 | 3.737 | 6.156 | 9.766 | 2.081 |
| fixed-pattern-file-10000 | 6.000 | 5.967 | 7.664 | 16.254 | 27.030 | 10.916 |
| source-tree-file-list | 4.071 | 4.042 | 5.811 | 4.023 | 5.236 | 3.952 |

## Real repository focus

| Workload | Prior wall ms | Candidate wall ms | Blood wall ms | Ratio 2.5th percentile | Ratio 97.5th percentile |
| --- | ---: | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 3.202 | 3.296 | 3.222 | 0.998 | 1.049 |
| source-tree-file-list | 4.071 | 4.042 | 4.023 | 0.962 | 1.010 |
| repo-fn-output | 4.483 | 4.443 | 4.434 | 0.970 | 1.031 |

The ratio is candidate wall time divided by prior wall time. The interval
resamples the 11 paired timing rounds on this runner 10,000 times. It
describes repeatability within the run.

## Profiles of the nine previous losses

These follow-up controls replayed the nine original workloads against both
Kujo revisions and Blood, using the benchmark fixture builder and sanitized
environment. They checked identical output first. Times are medians over
11 untraced samples on the CI host. The attached syscall summaries come
from separate `strace -f -c` runs.

| Workload | Prior wall ms | Candidate wall ms | Blood wall ms | Prior CPU ms | Candidate CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| large-literal | 4.024 | 4.159 | 4.026 | 3.847 | 4.001 | 3.864 |
| tree-one-thread | 3.470 | 3.511 | 3.290 | 3.314 | 3.347 | 3.133 |
| tree-four-threads | 2.712 | 2.675 | 2.754 | 4.849 | 4.815 | 4.568 |
| tree-sparse-one-thread | 12.811 | 12.937 | 11.443 | 12.648 | 12.723 | 11.270 |
| tree-sparse-file-list | 2.580 | 2.596 | 2.701 | 4.539 | 4.517 | 4.368 |
| repo-fn-output | 4.330 | 4.424 | 4.322 | 8.745 | 8.874 | 7.990 |
| repo-fn-file-list | 3.077 | 3.065 | 3.046 | 5.298 | 5.250 | 4.923 |
| tree-compressed-zstd | 2.626 | 2.595 | 2.695 | 4.226 | 4.214 | 2.560 |
| source-tree-file-list | 3.918 | 3.899 | 3.841 | 3.748 | 3.740 | 3.702 |

[Raw wall time, process CPU and syscall profiles](evidence/live-end-eof-checks-loss-profiles.json)

## Selected Linux CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 4.553 | 4.533 | 4.446 |
| common-output | 28.795 | 29.137 | 31.723 |
| common-prefixed-output | 54.703 | 55.183 | 58.599 |
| repo-fn-output | 8.895 | 8.993 | 8.227 |
| tree-compressed-zstd | 4.365 | 4.488 | 2.698 |
| tree-one-thread | 3.402 | 3.442 | 3.186 |
| tree-sparse-one-thread | 13.130 | 13.229 | 11.592 |
| tree-sparse-four-threads | 17.314 | 17.527 | 15.811 |
| tree-sparse-line-count | 18.113 | 18.851 | 15.855 |
| tree-dense-one-thread | 24.558 | 24.831 | 26.137 |
| tree-dense-four-threads | 38.477 | 37.992 | 26.519 |
| repo-fn-file-list | 5.442 | 5.493 | 5.122 |
| kujo-source-tree | 4.452 | 4.461 | 4.230 |

## Peak resident memory medians in MiB

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| repo-fn-output | 5.12 | 5.12 | 6.00 |
| tree-dense-four-threads | 12.50 | 12.50 | 5.50 |
| repo-fn-file-list | 4.62 | 4.88 | 4.88 |

[Raw Linux samples, hardware, CPU time, and peak RSS](evidence/live-end-eof-checks-linux.json)

Reproduce with the locked release builds and the unchanged
[qualification workflow](../../.github/workflows/native-search-qualification.yml).

## Common-output controls

| Build | Minimum wall ms | Maximum wall ms |
| --- | ---: | ---: |
| Prior Kujo rg | 28.700 | 56.924 |
| Kujo rg | 28.965 | 44.309 |
| Blood | 31.373 | 63.554 |

## Prefixed-output controls in milliseconds

The main suite's prefixed-output wall median changed from
56.800 ms to 90.011 ms.
Its CPU median changed from 54.703 ms to
55.183 ms. A separate control on the same host compared three
stdout sinks after checking identical output.

| Stdout sink | Prior Kujo rg wall | Kujo rg wall | Blood wall |
| --- | ---: | ---: | ---: |
| discard | 14.869 | 14.970 | 19.095 |
| regular | 85.295 | 86.199 | 95.619 |
| tmpfs | 34.457 | 34.693 | 38.834 |

[Raw stdout sink measurements](evidence/live-end-eof-checks-stdout-control.json)

## Repository profiling controls in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 3.069 | 3.012 | 2.994 |
| filenames-single | 3.669 | 3.625 | 3.426 |
| filenames-no-ignore | 2.577 | 2.528 | 2.713 |
| output | 3.962 | 3.985 | 3.911 |
| output-single | 5.519 | 5.499 | 5.089 |
| output-no-ignore | 3.581 | 3.543 | 3.835 |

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

[Paired controls and syscall counts](evidence/live-end-eof-checks-repo-profile.json)

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | 232 | 1 | success |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

Command and native API contracts passed on all five platform jobs.
Shipcheck passed with 12/16 checks and
4 advisory warnings. The scoped Mac build passed 65 unit tests and 232 pinned-oracle cases with 1 capability skips.

The earlier [late-NUL boundary mismatch](evidence/numbered-output-and-ancestor-cache-binary-boundary.json)
remains a separate compatibility issue. This round still opens each input
and validates the opened descriptor as a regular file before reading it.
The syscall profiles distinguish that work from directory enumeration and
matcher CPU time.

RunLedger receipt
`2026-12-14-gpt-6-qualify-live-end-checks-for-search-eof-001`.
