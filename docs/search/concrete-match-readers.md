# Concrete readers for match-only searches

[CI run 49307469814](https://github.com/kujolang/kujo/actions/runs/49307469814)
compared optimized Kujo `9c125d304655e00568b9a7f2fa59a830656bcfe4` with `59e333caba4c56d5304212c274068439fcfd14c3` on one Linux x64 runner (AMD EPYC 9V45 96-Core Processor).
The suite used the same 26 workloads, two warmups, 11 repetitions, and output
equivalence checks before timing. It compared Blood bgrep 0.1.7, ripgrep 16.0.0
at `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable workloads.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 22/26 | 26/26 | 11/17 |
| Kujo rg | 22/26 | 26/26 | 11/17 |
| kujo grep | 5/26 | 24/26 | 10/17 |

Kujo rg gained `large-literal` against Blood and lost `repo-fn-file-list`.
Blood remains ahead on `tree-one-thread`, `tree-sparse-one-thread`,
`tree-sparse-four-threads`, and `repo-fn-file-list`. The geometric mean
wall-time ratio to Blood was 0.882 for prior Kujo rg and 0.880 for the
candidate. The single-thread sparse tree median fell from 3.109 ms to
3.019 ms. Blood posted 2.917 ms for that workload.

## Changes

- Literal existence and line-count scans choose their concrete input reader
  before scanning. That keeps indirect calls out of the loop that fills and
  advances the file buffer. The formatter shares its original dynamic reader.
- Unconfigured CLI invocations consume their arguments once. Configured
  invocations retain replay to preserve option precedence.
- Complete directory listings allocate the custom ignore presence table only
  when they encounter a configured name.

Independent review checked the count-mode gates, decoder fallback, file
interruption, config precedence and ignore inventory. A reader enum and
a custom regular-output buffer were measured separately. The reader enum
increased sparse-count CPU in the scoped probe, and the custom output buffer
increased mixed regular-file CPU. The qualified build retains its standard
output buffer and selects the scanner before the first read.

## Linux wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.584 | 0.611 | 1.331 | 0.660 | 1.397 | 0.409 |
| large-literal | 2.863 | 2.790 | 3.705 | 2.810 | 3.931 | 4.527 |
| large-no-match | 2.028 | 1.976 | 2.785 | 2.262 | 2.988 | 5.411 |
| large-literals | 2.919 | 2.776 | 3.913 | 2.995 | 4.555 | 5.746 |
| large-regex | 2.896 | 2.833 | 3.880 | 3.084 | 3.703 | 2.356 |
| common-count-lines | 4.430 | 4.346 | 5.451 | 6.144 | 12.362 | 7.115 |
| common-output | 69.759 | 68.861 | 70.335 | 71.729 | 81.014 | 75.442 |
| common-prefixed-output | 134.057 | 135.853 | 135.869 | 139.838 | 160.219 | 156.066 |
| standard-input | 2.770 | 2.724 | 3.623 | 3.086 | 3.914 | 4.423 |
| tree-one-thread | 1.147 | 1.156 | 1.626 | 1.123 | 2.134 | 0.958 |
| tree-four-threads | 1.213 | 1.181 | 1.855 | 1.295 | 2.905 | — |
| tree-sparse-one-thread | 3.109 | 3.019 | 3.738 | 2.917 | 3.792 | 2.577 |
| tree-sparse-four-threads | 1.890 | 1.854 | 2.501 | 1.835 | 4.347 | — |
| tree-sparse-line-count | 1.979 | 2.005 | 2.783 | 2.119 | 4.092 | — |
| tree-sparse-file-list | 1.113 | 1.124 | 1.564 | 1.161 | 2.741 | — |
| tree-dense-one-thread | 56.361 | 58.801 | 60.445 | 59.133 | 65.863 | 68.011 |
| tree-dense-four-threads | 58.574 | 58.526 | 59.671 | 59.543 | 62.689 | — |
| repo-fn-output | 2.173 | 2.186 | 3.057 | 2.275 | 7.070 | 9.495 |
| repo-fn-file-list | 1.687 | 1.737 | 2.606 | 1.688 | 6.856 | 1.496 |
| repo-fn-line-count | 1.481 | 1.514 | 2.037 | 1.585 | 6.305 | — |
| kujo-source-tree | 1.902 | 1.856 | 2.680 | 1.919 | 5.259 | — |
| tree-compressed-gzip | 1.737 | 1.720 | 2.497 | 2.280 | 9.745 | — |
| tree-compressed-zstd | 1.314 | 1.341 | 2.045 | 1.376 | 11.993 | — |
| fixed-pattern-file-1000 | 0.891 | 0.888 | 1.328 | 2.316 | 4.144 | 0.916 |
| fixed-pattern-file-10000 | 2.877 | 2.925 | 3.686 | 7.122 | 12.459 | 5.039 |
| source-tree-file-list | 1.558 | 1.565 | 2.329 | 1.626 | 2.056 | 1.533 |

## Selected Linux CPU medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| tree-one-thread | 0.953 | 0.968 | 0.939 |
| tree-sparse-one-thread | 2.915 | 2.852 | 2.742 |
| tree-dense-one-thread | 9.502 | 9.326 | 9.856 |
| tree-dense-four-threads | 15.894 | 15.453 | 10.536 |
| repo-fn-file-list | 2.397 | 2.470 | 2.389 |
| kujo-source-tree | 1.719 | 1.662 | 1.713 |

[Raw Linux samples, hardware, CPU time, and peak RSS](evidence/concrete-match-readers-linux.json)

Reproduce with the locked release builds and the unchanged
[qualification workflow](../../.github/workflows/native-search-qualification.yml).

## Prefixed-output controls in milliseconds

The main suite's prefixed-output wall median increased from
134.057 ms to 135.853 ms.
Its CPU median changed from 21.973 ms to
21.320 ms. Main-suite wall-clock ranges overlapped. A separate control on the same host compared three
stdout sinks after checking identical output.

| Stdout sink | Prior Kujo rg wall | Kujo rg wall | Blood wall |
| --- | ---: | ---: | ---: |
| discard | 8.054 | 7.944 | 10.493 |
| regular | 122.416 | 125.222 | 129.726 |
| tmpfs | 14.471 | 14.427 | 17.115 |

[Raw stdout sink measurements](evidence/concrete-match-readers-stdout-control.json)

## Repository profiling controls in milliseconds

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 1.128 | 1.184 | 1.186 |
| filenames-single | 1.166 | 1.220 | 1.148 |
| filenames-no-ignore | 0.919 | 0.921 | 1.025 |
| output | 2.130 | 1.675 | 1.699 |
| output-single | 2.425 | 1.968 | 1.819 |
| output-no-ignore | 1.576 | 1.329 | 1.416 |

The profile reran result-equivalent repository cases after the main benchmark.
The medians exclude time spent under syscall tracing.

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

[Paired controls and syscall counts](evidence/concrete-match-readers-repo-profile.json)

## Scoped Intel Mac controls in milliseconds

The scoped release binary exercised the same search modules. Each row used
five warmups and 31 interleaved pairs on the same host, verified equivalent
exit status and records, and redirected stdout to the named sink. The
regular-file trials were sensitive to storage and background activity.

| Workload and sink | Prior wall | Prior CPU | Candidate wall | Candidate CPU |
| --- | ---: | ---: | ---: | ---: |
| startup:discard | 4.906 | 3.597 | 4.961 | 3.639 |
| large-mixed-line-count:discard | 9.249 | 7.796 | 9.092 | 7.592 |
| sparse-count:discard | 16.057 | 46.508 | 16.333 | 47.148 |
| sparse-parallel:discard | 16.588 | 48.408 | 16.400 | 48.043 |
| dense-serial:discard | 15.001 | 13.393 | 15.017 | 13.389 |
| dense-serial:file | 61.557 | 39.898 | 61.515 | 38.087 |
| dense-parallel:discard | 55.238 | 105.822 | 49.951 | 96.125 |
| dense-parallel:file | 100.237 | 105.473 | 99.276 | 102.206 |
| mixed:discard | 15.916 | 13.972 | 15.371 | 13.574 |
| mixed:file | 60.963 | 39.885 | 60.939 | 39.710 |
| sparse:discard | 38.973 | 37.242 | 40.875 | 38.779 |
| repo-list:discard | 9.385 | 20.258 | 9.231 | 19.482 |
| repo-type-count:discard | 13.578 | 11.835 | 13.582 | 11.717 |

[Raw paired Mac samples](evidence/concrete-match-readers-macos.json)

## Linux kernel I/O controls

The repository profile points to opened-file delivery. A separate Linux
x86-64 VM probe compared one first read per file for 1,280 warm, 192-byte
tmpfs files. Each path opened and validated the regular file, checked the
same payload checksum, and closed the descriptor. There were five warmups
and 101 interleaved trials. The io_uring test included ring creation
and submitted reads for 16 already-validated files at a time. The
grouped pread control used the same file grouping with synchronous reads.

| Operation | Wall ms | Process CPU ms | VM cgroup CPU ms |
| --- | ---: | ---: | ---: |
| fstat + pread | 6.145 | 5.394 | 6.000 |
| Grouped fstat + pread | 6.255 | 5.496 | 6.000 |
| fstat + io_uring batch | 16.761 | 14.040 | 15.000 |
| fstat + read | 6.375 | 5.631 | 6.000 |
| statx + pread | 6.180 | 5.478 | 6.000 |

This probe favored synchronous fstat and pread for warm small files.
The VM measurement includes background CPU. The probe covers one read
per input and leaves cold storage and subsequent read patterns unmeasured.
[Linux I/O probe samples](evidence/concrete-match-readers-linux-io-probe.json) ·
[Linux kernel io_uring availability controls](https://www.kernel.org/doc/html/latest/admin-guide/sysctl/kernel.html#io-uring-disabled)

## CPU target experiment

Blood publishes baseline and x86-64-v3 Linux artifacts. The shipped Kujo
candidate retains its existing CPU target. To test whether a narrower CPU
target alone closes the gap, a scoped Intel Mac build compiled the search
crate with `-C target-cpu=x86-64-v3` and left dependency builds at their
default settings. Both binaries ran with discarded stdout and verified
matching records before timing.

| Workload | Default wall ms | Default CPU ms | v3 wall ms | v3 CPU ms |
| --- | ---: | ---: | ---: | ---: |
| startup:discard | 6.519 | 4.641 | 6.638 | 4.718 |
| large-mixed-line-count:discard | 10.895 | 8.960 | 11.013 | 9.210 |
| sparse-count:discard | 20.691 | 60.009 | 20.728 | 59.623 |
| sparse-parallel:discard | 21.007 | 59.789 | 20.983 | 59.758 |
| dense-serial:discard | 15.727 | 14.028 | 15.753 | 13.846 |
| dense-parallel:discard | 48.100 | 80.540 | 48.106 | 87.843 |
| mixed:discard | 14.240 | 12.740 | 14.409 | 12.976 |
| sparse:discard | 38.974 | 37.287 | 38.632 | 36.909 |
| repo-list:discard | 11.880 | 22.605 | 12.030 | 22.819 |
| repo-type-count:discard | 14.267 | 12.489 | 14.432 | 12.527 |

[CPU target samples](evidence/concrete-match-readers-macos-v3.json) ·
[Blood platform targets](https://blood-lang.org/bgrep)

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 233 | 0 | success |
| linux-x64 | 233 | 0 | success |
| macos-arm64 | 231 | 1 | success |
| macos-x64 | 231 | 1 | success |
| windows-x64 | 227 | 3 | success |

Command and native API contracts passed on all five platform jobs.
The scoped Intel Mac suite passed 64 tests. In addition, 189 CLI cases and
224 varied count cases matched the pinned oracle byte for byte and by exit
status. The vendored ignore suite passed 233 unit, integration and docs tests. Shipcheck's Kujo gate passed with 12/16
checks and 4 advisory warnings. The warnings concern discovering
lint and format commands, a Kennel manifest, and a Kujo entry point.

The earlier [late-NUL boundary mismatch](evidence/numbered-output-and-ancestor-cache-binary-boundary.json)
remains a separate compatibility issue. This round still opens each input
and validates the opened descriptor as a regular file before reading it.
The syscall profiles distinguish that work from directory enumeration and
matcher CPU time.

RunLedger receipt
`2026-12-14-gpt-6-qualify-direct-match-only-scans-and-search-setup-001`.
