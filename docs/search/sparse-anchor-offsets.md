# Sparse count and listing probes

[CI run 49929490662](https://github.com/kujolang/kujo/actions/runs/49929490662) compared
optimized `720c5e3ea472cd37d491849a79a6a1164c0e2822` with `a3a6567a64ccfc077eedf85727782caf26a10bc5` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 22/26 | 26/26 | 14/17 |
| New Kujo rg | 23/26 | 26/26 | 14/17 |
| Prior kujo grep | 7/26 | 20/26 | 10/17 |
| New kujo grep | 7/26 | 20/26 | 10/17 |

Kujo rg gained `large-literal`, `large-literals` and lost `large-no-match` against Blood
on this runner. Blood led or tied on `large-no-match`, `large-regex`, `repo-fn-output`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.079 | 3.002 | 3.059 |
| large-regex | 3.645 | 3.822 | 3.641 |
| tree-one-thread | 2.576 | 2.603 | 2.638 |
| tree-sparse-one-thread | 9.213 | 9.194 | 9.269 |
| tree-sparse-line-count | 4.327 | 4.372 | 4.452 |
| repo-fn-file-list | 2.573 | 2.601 | 2.611 |

## Changes under test

The [previous run](numbered-runs.md) lost these six cases. Its large
literal trace showed 269 positioned reads versus 70 reads for Blood.
A [previous wide-read trial](wide-count-read-ahead.md) lowered syscall
count but increased elapsed time. This change retains the original 64 KiB
read windows, BOM handling, interrupt checks and real EOF reads.

The binary probe used to discard the position of a possible match.
Literal and assertion-free regex counts now use that position as a lower
bound after handling split records. Incomplete lines and later NULs still
go through the existing checks. A clean literal carry and a negative
probe bypass the matcher entirely. The listing and repeated-record loops
retain their original implementation. The tests cover changed records,
unaligned widths, split literal and regex hits, NUL offsets and
unterminated tails.

The [first trial](https://github.com/kujolang/kujo/actions/runs/49913360713)
won 22/26 versus 25 for the prior build on that runner. Its AMD EPYC 7763
did not advertise AVX-512BW, so the unverified wider SIMD path was removed.
The final build retains the previously qualified AVX2 and portable probes.
The [second trial](https://github.com/kujolang/kujo/actions/runs/49919350112)
won 24/26 but its aligned first count read coincided with a 7.81% dense
count slowdown. This candidate restores the original read layout.
The [third trial](https://github.com/kujolang/kujo/actions/runs/49924251092)
won 21/26. A separate macOS Intel comparison of identical 54-byte records
in a 64 KiB buffer took 5,911 ns for a shifted comparison versus 3,917 ns
for the existing doubling loop. A last-record mismatch took 10,103 versus
3,875 ns. The final revision drops the shifted comparison and speculative
first-candidate listing shortcut. The controls contain the Rust 1.96
microbenchmark and raw CSV (width, mutation, round, candidate, ns). Run
with rustc -O --edition 2021. Medians exclude the first two of 23 rounds.
Mutation 0 repeats all records, 1 changes the last record and 2 also
changes record five. Each measurement averages 2,000 calls.

Independent review found no blocking issues with anchor bounds or binary
handling. No new unsafe code or dependencies remain. The public API,
permissions, scheduling and output formats are unchanged.
Only within-run comparisons support
before/after estimates.

The regular benchmark is unchanged. The separate profiling step also
replays large regex counts, checking the exact result digest. These CPU
and syscall measurements are diagnostic and do not count toward wins.

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.

Standalone Kujo rg beat Blood on five of the six previous losses.
Only three of all 26 saved at least 50%. The geometric mean of the
Kujo/Blood wall-time ratios was 0.852. The prior build won 22 cases
on this runner, so the net same-runner gain was one.

Large literal improved 2.50% against prior Kujo. Regex took 4.86% longer
and no-match took 10.43% longer. All three paired intervals include
parity. The separate regex CPU replay used 3.154 ms against 3.163 ms
before and 3.268 ms for Blood. Wall-time evidence does not establish a
regex speedup. Sparse line counting took 1.05% longer than prior Kujo
with a descriptive interval above parity. File listing is unchanged in
the final source, so listing wins cannot be attributed to this patch.

Both large traces still show 269 positioned reads against 70 read calls
for Blood. Positioned reads accounted for 97.91% of traced syscall time
for literal and 81.07% for regex, excluding time outside syscalls.
Repository output still used 6.807 ms of CPU versus 6.352 ms for Blood.
The remaining I/O and worker costs are unresolved. The benchmark did
not change descriptor validation, EOF checks, CLI options or corpora.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.149 | 1.193 | 3.65% | 1.04× | -0.68% | 0.974–1.057 |
| large-literal | 3.002 | 3.059 | 1.87% | 1.02× | 2.50% | 0.953–1.031 |
| large-no-match | 3.160 | 3.151 | -0.28% | 1.00× | -10.43% | 0.957–1.138 |
| large-literals | 3.294 | 3.400 | 3.12% | 1.03× | 4.93% | 0.892–1.031 |
| large-regex | 3.822 | 3.641 | -4.99% | 0.95× | -4.86% | 0.951–1.094 |
| common-count-lines | 3.427 | 7.210 | 52.47% | 2.10× | -4.03% | 0.975–1.090 |
| common-output | 78.548 | 83.183 | 5.57% | 1.06× | 0.22% | 0.919–1.025 |
| common-prefixed-output | 158.861 | 166.908 | 4.82% | 1.05× | -0.17% | 0.981–1.042 |
| standard-input | 3.033 | 3.425 | 11.45% | 1.13× | -0.96% | 0.970–1.038 |
| tree-one-thread | 2.603 | 2.638 | 1.33% | 1.01× | -1.06% | 0.997–1.021 |
| tree-four-threads | 2.302 | 2.344 | 1.79% | 1.02× | 1.00% | 0.981–1.019 |
| tree-sparse-one-thread | 9.194 | 9.269 | 0.82% | 1.01× | 0.21% | 0.988–1.006 |
| tree-sparse-four-threads | 4.417 | 4.578 | 3.52% | 1.04× | -0.77% | 0.984–1.037 |
| tree-sparse-line-count | 4.372 | 4.452 | 1.79% | 1.02× | -1.05% | 1.002–1.227 |
| tree-sparse-file-list | 2.208 | 2.304 | 4.19% | 1.04× | -2.15% | 0.989–1.034 |
| tree-dense-one-thread | 71.709 | 74.320 | 3.51% | 1.04× | -0.48% | 0.995–2.413 |
| tree-dense-four-threads | 72.243 | 74.508 | 3.04% | 1.03× | -0.30% | 0.995–1.011 |
| repo-fn-output | 3.788 | 3.678 | -2.99% | 0.97× | 0.86% | 0.911–1.097 |
| repo-fn-file-list | 2.601 | 2.611 | 0.35% | 1.00× | -1.11% | 0.975–1.064 |
| repo-fn-line-count | 2.810 | 2.922 | 3.82% | 1.04× | -1.48% | 0.986–1.025 |
| kujo-source-tree | 3.311 | 3.411 | 2.92% | 1.03× | -1.00% | 0.990–1.024 |
| tree-compressed-gzip | 2.711 | 3.406 | 20.40% | 1.26× | -1.22% | 0.980–1.039 |
| tree-compressed-zstd | 2.248 | 2.316 | 2.95% | 1.03× | -2.10% | 0.999–1.069 |
| fixed-pattern-file-1000 | 1.550 | 4.810 | 67.78% | 3.10× | -0.82% | 0.967–1.047 |
| fixed-pattern-file-10000 | 2.895 | 12.724 | 77.25% | 4.40× | 1.86% | 0.953–1.040 |
| source-tree-file-list | 2.936 | 3.098 | 5.24% | 1.06× | -0.25% | 0.977–1.032 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.778 | 2.559 | 2.626 | 0.911–0.940 |
| tree-sparse-one-thread | 10.156 | 8.912 | 9.159 | 0.872–0.893 |
| tree-sparse-four-threads | 4.613 | 4.281 | 4.487 | 0.916–0.955 |
| tree-sparse-line-count | 4.670 | 4.371 | 4.545 | 0.911–0.940 |
| kujo-source-tree | 3.500 | 3.324 | 3.441 | 0.924–0.980 |
| source-tree-file-list | 3.417 | 3.148 | 3.416 | 0.889–0.956 |
| tree-dense-four-threads | 72.260 | 72.325 | 74.008 | 0.992–1.007 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 147.990 | 37.618 |
| regular | kujo-rg | 148.946 | 37.540 |
| regular | bgrep | 155.866 | 45.182 |
| tmpfs | prior-kujo-rg | 22.990 | 22.807 |
| tmpfs | kujo-rg | 23.142 | 22.984 |
| tmpfs | bgrep | 31.107 | 30.919 |
| discard | prior-kujo-rg | 7.058 | 6.933 |
| discard | kujo-rg | 6.932 | 6.826 |
| discard | bgrep | 14.288 | 14.175 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.913 | 2.926 | 2.894 |
| large-regex | 3.163 | 3.154 | 3.268 |
| common-prefixed-output | 37.926 | 37.567 | 45.655 |
| tree-one-thread | 2.352 | 2.335 | 2.391 |
| tree-sparse-one-thread | 8.602 | 8.606 | 8.677 |
| tree-sparse-four-threads | 12.030 | 12.062 | 12.062 |
| tree-sparse-line-count | 12.188 | 12.243 | 12.118 |
| tree-dense-one-thread | 17.168 | 17.244 | 20.281 |
| tree-dense-four-threads | 24.477 | 24.498 | 20.590 |
| repo-fn-output | 6.849 | 6.807 | 6.352 |
| repo-fn-file-list | 4.094 | 4.175 | 3.835 |
| kujo-source-tree | 3.019 | 3.035 | 3.102 |
| source-tree-file-list | 2.662 | 2.698 | 2.827 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.141 | 1.149 | 2.178 | 2.154 | 1.193 | 2.073 | 0.805 |
| large-literal | 3.079 | 3.002 | 4.469 | 4.484 | 3.059 | 4.369 | 4.957 |
| large-no-match | 2.861 | 3.160 | 4.271 | 4.346 | 3.151 | 4.214 | 6.683 |
| large-literals | 3.465 | 3.294 | 4.687 | 4.948 | 3.400 | 5.251 | 7.884 |
| large-regex | 3.645 | 3.822 | 5.243 | 5.346 | 3.641 | 4.538 | 2.941 |
| common-count-lines | 3.294 | 3.427 | 4.846 | 4.884 | 7.210 | 15.694 | 8.839 |
| common-output | 78.720 | 78.548 | 79.208 | 80.145 | 83.183 | 98.362 | 92.344 |
| common-prefixed-output | 158.594 | 158.861 | 159.766 | 158.905 | 166.908 | 198.784 | 190.926 |
| standard-input | 3.004 | 3.033 | 4.542 | 4.537 | 3.425 | 4.439 | 4.922 |
| tree-one-thread | 2.576 | 2.603 | 3.731 | 3.766 | 2.638 | 5.491 | 2.316 |
| tree-four-threads | 2.325 | 2.302 | 3.628 | 3.655 | 2.344 | 6.066 | — |
| tree-sparse-one-thread | 9.213 | 9.194 | 10.588 | 10.519 | 9.269 | 12.214 | 9.448 |
| tree-sparse-four-threads | 4.384 | 4.417 | 5.698 | 5.707 | 4.578 | 8.326 | — |
| tree-sparse-line-count | 4.327 | 4.372 | 5.623 | 5.582 | 4.452 | 7.900 | — |
| tree-sparse-file-list | 2.161 | 2.208 | 3.430 | 3.475 | 2.304 | 4.186 | — |
| tree-dense-one-thread | 71.365 | 71.709 | 72.745 | 72.892 | 74.320 | 86.769 | 85.057 |
| tree-dense-four-threads | 72.029 | 72.243 | 73.811 | 73.433 | 74.508 | 76.931 | — |
| repo-fn-output | 3.821 | 3.788 | 5.074 | 5.094 | 3.678 | 10.460 | 12.238 |
| repo-fn-file-list | 2.573 | 2.601 | 3.966 | 3.901 | 2.611 | 9.631 | 2.675 |
| repo-fn-line-count | 2.769 | 2.810 | 4.099 | 4.070 | 2.922 | 9.682 | — |
| kujo-source-tree | 3.279 | 3.311 | 4.491 | 4.494 | 3.411 | 8.191 | — |
| tree-compressed-gzip | 2.679 | 2.711 | 4.104 | 4.081 | 3.406 | 17.201 | — |
| tree-compressed-zstd | 2.201 | 2.248 | 3.516 | 3.455 | 2.316 | 23.316 | — |
| fixed-pattern-file-1000 | 1.537 | 1.550 | 2.702 | 2.690 | 4.810 | 7.423 | 1.651 |
| fixed-pattern-file-10000 | 2.950 | 2.895 | 4.184 | 4.176 | 12.724 | 20.129 | 8.443 |
| source-tree-file-list | 2.928 | 2.936 | 4.109 | 4.076 | 3.098 | 3.930 | 3.081 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

All 79 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-profile-sparse-counts-and-six-blood-losses-001`.

- [Raw standard CI benchmark](evidence/sparse-anchor-offsets-linux.json)
- [Raw controls and traces](evidence/sparse-anchor-offsets-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
