# Scalar search publication and listing profiles

[CI run 49409537359](https://github.com/kujolang/kujo/actions/runs/49409537359) compared
optimized `9e73193843c77556622357874cc003a4d0b0aa76` and scalar baseline `b1e11bd5e267bd6de41ca0d6c5305a1058c07883` on one Linux
x64 runner (Intel(R) Xeon(R) 6973P-C). The same 26 workloads
checked equivalent output and used two warmups and 11 measured samples.
The oracles were Blood bgrep 0.1.7, pinned ripgrep 16.0.0 at commit
`669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2, and GNU rgrep on
17 comparable cases. Worker-owned EOF batching stays opt-in.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 21/26 | 26/26 | 11/17 |
| New Kujo rg | 18/26 | 26/26 | 10/17 |
| Prior kujo grep | 5/26 | 22/26 | 10/17 |
| New kujo grep | 5/26 | 20/26 | 10/17 |

Dense four-thread wall time fell from 59.236 ms to 58.226 ms (Blood 60.222 ms). Filtered repository listing took 2.258 ms before and 2.348 ms after (Blood 2.347 ms).

New wins against Blood: none. Lost wins: `tree-sparse-four-threads`, `repo-fn-output`, `source-tree-file-list`.
Blood is still ahead or tied on `large-literal`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `repo-fn-output`, `repo-fn-file-list`, `source-tree-file-list`.

A paired bootstrap resampled the 11 same-runner timing rounds 10,000
times and divided the candidate median by the baseline median. Each
interval includes parity. The median wins remain counted as observed,
with no repeatability claim for these changes.

| Workload | Ratio 2.5th percentile | Ratio 97.5th percentile |
| --- | ---: | ---: |
| `tree-dense-four-threads` | 0.955 | 1.035 |
| `source-tree-file-list` | 0.983 | 1.073 |
| `repo-fn-output` | 0.950 | 1.041 |
| `tree-sparse-four-threads` | 0.986 | 1.078 |

## Fix and boundaries

The largest previous scalar deficit was dense four-thread numbered
output. Each complete large spool previously took the shared output
mutex twice, first to publish the outcome and flush prior small files,
then to write the spool. Workers now publish both under one acquisition.
The change retains the bounded spools, per-file record order, and
match status on broken pipes. Plain prefixed output uses the existing
record writer directly and retains a printed flag. Statistics and JSON
continue to use the accounting writer.

For repeated literal hits at the same column, fixed-width comparisons
cover common short lengths and fall back to the full finder on a miss.
Matching-file listing clears its overlap at a complete newline, which
cannot occur within the supported literal. Both positional refill reads
and opened-descriptor validation remain active.

## Seven prior losses and repository listing control

Medians below come from a controlled replay of the seven prior losses,
plus the ordinary repository filename query. The replay checked the
result digest before timing. The traces come from separate executions.

| Workload | Prior wall ms | New wall ms | Blood wall ms | Prior CPU ms | New CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.707 | 1.705 | 1.616 | 1.323 | 1.350 | 1.270 |
| tree-sparse-one-thread | 3.909 | 3.876 | 3.623 | 3.544 | 3.504 | 3.267 |
| tree-sparse-four-threads | 2.681 | 2.666 | 2.669 | 6.571 | 6.566 | 6.186 |
| tree-sparse-line-count | 2.700 | 2.674 | 2.700 | 6.643 | 6.675 | 6.304 |
| tree-dense-four-threads | 59.194 | 59.954 | 60.953 | 21.833 | 22.146 | 14.452 |
| repo-fn-file-list | 2.032 | 2.011 | 2.064 | 2.933 | 2.886 | 2.839 |
| kujo-source-tree | 2.556 | 2.651 | 2.572 | 2.182 | 2.190 | 2.184 |
| source-tree-file-list | 2.212 | 2.258 | 2.252 | 1.846 | 1.857 | 1.904 |

| Workload | Syscall | Prior Kujo rg | New Kujo rg | Blood |
| --- | --- | ---: | ---: | ---: |
| tree-dense-four-threads | write | 8 | 8 | 33 |
| tree-dense-four-threads | futex | 44 | 29 | 0 |
| source-tree-file-list | openat | 177 | 177 | 189 |
| source-tree-file-list | pread64 | 368 | 368 | 4 |
| source-tree-file-list | read | 5 | 5 | 366 |
| source-tree-file-list | fstat | 159 | 159 | 0 |
| source-tree-file-list | newfstatat | 18 | 18 | 5 |
| source-tree-file-list | getdents64 | 28 | 28 | 28 |
| repo-fn-file-list | openat | 187 | 187 | 193 |
| repo-fn-file-list | pread64 | 169 | 169 | 4 |
| repo-fn-file-list | read | 17 | 17 | 172 |
| repo-fn-file-list | fstat | 160 | 160 | 0 |
| repo-fn-file-list | newfstatat | 18 | 18 | 8 |
| repo-fn-file-list | getdents64 | 28 | 28 | 28 |

Both filtered listing builds made 159 descriptor checks and 28 directory
reads. Blood also made 28 directory reads. The unchanged syscall counts
put the small listing movement within the timing uncertainty above.

## Dense output sink controls

The dense workload emitted 14,759,152 bytes. The same
records were checked for regular-file output. The discard sink isolates
formatting and scanner work from writing to a regular file.

| Sink | Prior wall ms | New wall ms | Blood wall ms | Prior CPU ms | New CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| regular | 59.634 | 60.004 | 60.674 | 21.940 | 22.177 | 14.467 |
| tmpfs | 8.480 | 8.582 | 9.982 | 15.448 | 15.157 | 9.906 |
| discard | 3.631 | 3.610 | 5.307 | 10.131 | 10.011 | 5.218 |

| Sink | Prior minor faults | New minor faults | Blood minor faults | Prior voluntary switches | New voluntary switches | Blood voluntary switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| regular | 2210 | 2210 | 422 | 38 | 36 | 4 |
| tmpfs | 2211 | 2211 | 422 | 36 | 29 | 1 |
| discard | 2239 | 2238 | 422 | 24 | 20 | 1 |

The counted trace recorded 44 baseline futex calls and 29 with the
candidate. The dense-file CPU gap persisted with output discarded,
at 10.011 ms for the candidate versus 5.218 ms for Blood. The regular
sink control measured medians of 2,210 minor faults for Kujo and 422
for Blood. These measurements leave the cost of building large per-file
spools open even after consolidating publication.

## All workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.734 | 0.732 | 1.392 | 1.518 | 0.799 | 1.458 | 0.556 |
| large-literal | 2.752 | 2.646 | 3.525 | 3.652 | 2.595 | 3.557 | 4.807 |
| large-no-match | 2.281 | 2.315 | 3.151 | 3.197 | 2.694 | 3.020 | 6.508 |
| large-literals | 3.051 | 3.052 | 4.067 | 4.033 | 3.258 | 5.032 | 6.885 |
| large-regex | 3.136 | 3.274 | 4.228 | 4.088 | 3.304 | 3.611 | 2.471 |
| common-count-lines | 5.582 | 5.693 | 6.603 | 6.727 | 8.271 | 14.530 | 8.503 |
| common-output | 70.685 | 72.668 | 71.898 | 74.283 | 75.584 | 86.768 | 79.003 |
| common-prefixed-output | 140.067 | 140.194 | 143.689 | 142.765 | 145.217 | 168.823 | 163.047 |
| standard-input | 2.862 | 2.897 | 4.050 | 4.047 | 3.608 | 4.486 | 5.216 |
| tree-one-thread | 1.790 | 1.812 | 2.816 | 2.732 | 1.714 | 3.051 | 1.478 |
| tree-four-threads | 1.828 | 1.893 | 2.850 | 2.926 | 1.957 | 4.481 | — |
| tree-sparse-one-thread | 4.056 | 4.103 | 5.165 | 5.209 | 3.817 | 5.023 | 3.523 |
| tree-sparse-four-threads | 3.062 | 3.125 | 4.376 | 4.210 | 3.092 | 6.282 | — |
| tree-sparse-line-count | 3.341 | 3.150 | 4.216 | 4.230 | 3.093 | 5.579 | — |
| tree-sparse-file-list | 1.907 | 1.918 | 2.719 | 2.737 | 1.934 | 4.015 | — |
| tree-dense-one-thread | 59.906 | 58.297 | 61.275 | 61.553 | 61.168 | 68.517 | 67.514 |
| tree-dense-four-threads | 59.236 | 58.226 | 60.897 | 60.952 | 60.222 | 62.693 | — |
| repo-fn-output | 2.977 | 2.994 | 3.889 | 3.959 | 2.978 | 8.793 | 11.197 |
| repo-fn-file-list | 2.206 | 2.261 | 3.167 | 3.158 | 2.201 | 8.412 | 2.047 |
| repo-fn-line-count | 2.327 | 2.331 | 3.321 | 3.342 | 2.474 | 8.347 | — |
| kujo-source-tree | 2.672 | 2.695 | 3.754 | 3.811 | 2.749 | 6.396 | — |
| tree-compressed-gzip | 2.176 | 2.185 | 3.311 | 3.365 | 2.948 | 12.481 | — |
| tree-compressed-zstd | 2.030 | 1.956 | 3.149 | 3.003 | 2.118 | 16.440 | — |
| fixed-pattern-file-1000 | 1.509 | 1.602 | 2.429 | 2.557 | 3.655 | 6.463 | 1.528 |
| fixed-pattern-file-10000 | 3.600 | 3.703 | 4.711 | 4.712 | 9.767 | 16.538 | 7.410 |
| source-tree-file-list | 2.258 | 2.348 | 3.334 | 3.326 | 2.347 | 2.941 | 2.244 |

## Verification

| Platform | Differential passes | Capability skips | CI result |
| --- | ---: | ---: | --- |
| linux-arm64 | 234 | 0 | success |
| linux-x64 | 234 | 0 | success |
| macos-arm64 | 232 | 1 | success |
| macos-x64 | 232 | 1 | success |
| windows-x64 | 228 | 3 | success |

Shipcheck passed 16/16 checks. The
RunLedger receipt is
`2026-12-14-gpt-6-qualify-scalar-search-publication-and-the-seven-blood-losses-001`.

- [Raw 26-scenario timings, CPU, RSS and host data](evidence/scalar-loss-profiles-linux.json)
- [Raw replays and syscall traces](evidence/scalar-loss-profiles-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
