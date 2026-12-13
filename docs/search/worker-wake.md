# Event-driven parallel search

Parallel ignore traversal used a 1 ms timed worker wait. The pinned
`ignore` patch parks idle workers until work is published, a batch steal
can share queued work, or the traversal ends. Work publication, batch
stealing, and the last idle worker's empty check use the same mutex. Workers
can remove work from their local queues outside that mutex. Cancellation and
thread-launch failures wake every idle worker. The two CLI entry points
continue to use the shared search engine.

## Real repository profiles

Repeated optimized CLI calls traversed Kujo's `src` with four workers.
Intel macOS sampled every millisecond over three seconds with output sent
to the null device. Inclusive stack counts add observations from all worker
threads. The counts can exceed one thread's total samples.

| Workload | Prior `nanosleep` samples | Current `nanosleep` samples | Prior wall median (ms) | Current wall median (ms) |
| --- | ---: | ---: | ---: | ---: |
| Filenames matching `fn ` | 4,016 | 0 | 24.17 | 21.29 |
| Records matching `fn ` | 3,399 | 0 | 25.64 | 23.28 |

Wall medians come from separate interleaved probes with regular-file
output and equal verified results. The local dense four-thread probe
moved from 100.78 to 102.46 ms.
The shared lock can contend under heavy publication. Event-driven waits
benefit traversals where workers frequently run out of work.

[macOS profile counts and raw probe samples](evidence/worker-wake-intel-macos.json) · [Vendored source and license](../../vendor/ignore-0.4.35/README.kujo.md)

The [single-star glob follow-up](repository-glob-matching.md) profiles the remaining repository-search gap against bgrep.

## Same-runner benchmarks

This round compares prior build `422eb3f0b025e5c2af5c9811cd60592704c0527c` with candidate
`b9e70a0e082655249588d56cc496b050a65bd5a4`. The runner reported 4 logical
CPUs on an INTEL(R) XEON(R) PLATINUM 8573C. Both Kujo builds used locked Rust 1.96.0
release builds. The comparison used pinned ripgrep 16.0.0, Blood bgrep
0.1.7, and GNU grep 3.7 in recursive mode where applicable. The existing
harness checked results before timing and used two warmups and 11
interleaved warm trials with regular-file output. Blood had comparable
results on 26 of 26 workloads. The report measures
wall-clock medians in milliseconds.

| Workload | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 2.27 | 2.27 | 1.33 | 1.36 | 1.84 | 0.94 | 0.65 |
| large-literal | 4.98 | 5.06 | 3.88 | 3.84 | 4.03 | 2.85 | 5.81 |
| large-no-match | 5.03 | 5.05 | 3.86 | 3.64 | 3.99 | 3.32 | 8.37 |
| large-literals | 4.54 | 4.53 | 3.53 | 3.48 | 5.01 | 3.50 | 8.63 |
| large-regex | 5.36 | 5.36 | 4.12 | 4.05 | 4.06 | 3.67 | 2.62 |
| common-count-lines | 10.39 | 10.50 | 9.13 | 9.21 | 16.92 | 9.28 | 9.98 |
| common-output | 84.58 | 83.91 | 81.18 | 82.89 | 93.01 | 76.96 | 80.61 |
| common-prefixed-output | 187.39 | 179.65 | 179.68 | 179.57 | 199.67 | 169.67 | 199.54 |
| standard-input | 4.81 | 4.79 | 3.74 | 3.72 | 4.36 | 3.48 | 5.89 |
| tree-one-thread | 3.47 | 3.45 | 2.53 | 2.50 | 3.66 | 1.93 | 1.75 |
| tree-four-threads | 4.18 | 3.64 | 3.18 | 2.62 | 5.01 | 2.08 | — |
| tree-sparse-one-thread | 6.60 | 6.53 | 5.53 | 5.56 | 6.27 | 4.71 | 4.46 |
| tree-sparse-four-threads | 6.77 | 4.78 | 4.94 | 3.79 | 6.46 | 3.36 | — |
| tree-sparse-line-count | 6.25 | 5.18 | 5.44 | 4.06 | 6.64 | 3.40 | — |
| tree-sparse-file-list | 2.82 | 2.88 | 2.04 | 2.08 | 3.77 | 2.07 | — |
| tree-dense-one-thread | 79.52 | 80.96 | 76.10 | 78.62 | 84.84 | 73.67 | 84.95 |
| tree-dense-four-threads | 74.91 | 77.36 | 73.20 | 73.88 | 76.35 | 73.42 | — |
| repo-fn-output | 8.77 | 7.79 | 7.61 | 6.78 | 10.00 | 3.52 | 14.38 |
| repo-fn-file-list | 7.15 | 6.09 | 5.98 | 4.95 | 9.10 | 2.45 | 2.26 |
| repo-fn-line-count | 7.17 | 6.20 | 6.28 | 5.08 | 9.29 | 2.80 | — |
| kujo-source-tree | 5.75 | 5.81 | 4.86 | 4.89 | 7.52 | 2.83 | — |
| tree-compressed-gzip | 4.90 | 4.95 | 3.94 | 3.90 | 14.61 | 3.45 | — |
| tree-compressed-zstd | 4.41 | 4.37 | 3.27 | 3.30 | 19.92 | 2.18 | — |
| fixed-pattern-file-1000 | 3.66 | 3.70 | 2.72 | 2.75 | 6.78 | 4.00 | 1.51 |
| fixed-pattern-file-10000 | 13.95 | 13.86 | 12.66 | 12.63 | 20.67 | 11.80 | 8.14 |
| source-tree-file-list | 3.58 | 3.55 | 2.69 | 2.72 | 3.16 | 2.58 | 2.60 |

| Selected workload | Prior Kujo rg (ms) | Kujo rg (ms) | Change | Kujo rg / Blood time |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 5.98 | 4.95 | -17.2% | 2.02× |
| repo-fn-output | 7.61 | 6.78 | -10.9% | 1.93× |
| repo-fn-line-count | 6.28 | 5.08 | -19.0% | 1.82× |
| tree-dense-four-threads | 73.20 | 73.88 | +0.9% | 1.01× |

| Command | Lower median than ripgrep | Lower median than Blood bgrep | Lower median than GNU rgrep |
| --- | ---: | ---: | ---: |
| `kujo grep` | 18/26 | 1/26 | 7/17 |
| Kujo `rg` | 26/26 | 3/26 | 8/17 |

| Peak RSS (MiB) | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| common-count-lines | 10.25 | 10.25 | 5.12 | 5.12 | 22.62 | 4.75 |
| repo-fn-output | 12.12 | 12.00 | 6.88 | 6.75 | 7.88 | 6.00 |
| repo-fn-line-count | 11.88 | 11.75 | 6.62 | 6.62 | 7.75 | 5.88 |
| tree-sparse-line-count | 9.88 | 9.88 | 4.75 | 4.75 | 6.38 | 4.75 |
| tree-dense-four-threads | 19.63 | 19.53 | 14.98 | 15.28 | 14.25 | 5.50 |

## Verification

The hosted matrix passed 1,060 differential checks in 5 jobs covering linux-arm64, linux-x64, macos-arm64, macos-x64, windows-x64, with
5 capability skips and zero failures. Each job also ran the search CLI
and native API contract suites. The local
isolated Intel macOS engine passed 212 differential cases with one
capability skip. The vendored ignore suite passed 222 tests and seven
doctests on Intel macOS. It includes a regression test that waits for a
worker to park before publishing work or requesting quit. An independent
review checked batch migration, termination, and launch failure and
compared 12 search invocations and four closed-output-pipe cases. An
additional local stress run passed 280 result comparisons across one to
24 workers and compared 100 closed-output-pipe invocations per binary.
ShipCheck passed 12 checks with four warnings.

[Qualification run](https://github.com/kujolang/kujo/actions/runs/49065556042) · [Raw Linux evidence and reproduction arguments](evidence/worker-wake-linux.json) · [Previous round](repository-ignore-profile.md)

Rebuild both Kujo revisions with the features in the qualification run,
then use `python3 scripts/native_search_verify.py benchmark` with the tool
and binary arguments from the raw evidence. The local figures and Linux
qualification use different runners and sample protocols.
