# Repository ignore setup and direct parallel output

This round compared `06a74061f12458f1425ad10bfeaac5f16ccbf048` with `7e7c4f55b069cc108a3b22d2e1275dccee826cff` on
`kujolang/kujo`, branch `codex/native-search`. The Linux runner
built and exercised both Kujo entry points on the same source corpus
as ripgrep 16.0.0, Blood bgrep 0.1.7, and GNU grep 3.7 in recursive mode.

## Measurements and changes

| Priority | Finding | Implementation and verification |
| --- | --- | --- |
| P1 | Glob parsing generated regex text for rules the matcher could handle with literal or extension lookups. The ignore loader also cloned parsed rules, paths, and input lines. | Globset builds regex text on demand and writes escapes into the destination buffer. The one-shot ignore loader moves parsed rules, reuses a line buffer, and shares source paths. Existing borrowed builders, validation, diagnostics and precedence apply. |
| P1 | Parallel CLI searches used a coordinator thread and a channel to deliver each batch or full file spool to the writer. | Workers publish complete batches or spools through a shared writer and reuse their buffers. The sink records the first I/O failure and stops traversal. The spool threshold and total memory budget remain bounded. |
| P1 | A downstream pipe closing during a parallel repository search returned 1 after a confirmed match. | The sink retains the match state, as pinned ripgrep does. The CLI contract suite exercises a closed reader before launch with more output than the stdout buffer can hold. |

The isolated Intel macOS build measured filename listing at
21.42 ms before and
20.39 ms after, and match output at
24.74 and
23.11 ms respectively. This probe
verified equal records and used 21 interleaved warm measurements. Prototype
changes that assigned a worker slot to the calling thread and that bypassed
the glob parser for literals had mixed local results.

## Linux profile controls

The post-benchmark trace reused the qualification runner. Both Kujo
builds and Blood returned the same records, with and without ignore
processing. The four timing columns contain separate 11-trial medians
in milliseconds. The syscall counts come from independent instrumented
invocations and help identify possible remaining costs.

| Workload | Prior Kujo rg | Blood on prior pass | Kujo rg | Blood on current pass |
| --- | ---: | ---: | ---: | ---: |
| Filenames with matches | 4.87 | 2.82 | 4.14 | 2.76 |
| Filenames with matches, --no-ignore | 2.77 | 2.57 | 2.58 | 2.57 |
| Match output | 6.37 | 3.83 | 5.36 | 3.68 |
| Match output, --no-ignore | 4.24 | 3.59 | 3.77 | 3.61 |

| Syscall | Prior names | Kujo rg names | Blood names | Prior output | Kujo rg output | Blood output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| clone3 | 5 | 4 | 3 | 5 | 4 | 3 |
| futex | 46 | 32 | 19 | 97 | 50 | 31 |
| openat | 194 | 195 | 192 | 194 | 195 | 192 |
| statx | 213 | 213 | 0 | 213 | 213 | 0 |
| newfstatat | 18 | 18 | 8 | 18 | 18 | 167 |
| pread64 | 176 | 176 | 4 | 176 | 176 | 4 |
| read | 175 | 176 | 171 | 260 | 261 | 200 |
| write | 1 | 1 | 6 | 9 | 8 | 24 |

The direct writer removed one thread from each trace. With ignore
processing disabled, Kujo's medians were within 0.01 ms of Blood for
filenames and 0.16 ms for output. With ignore processing enabled the gaps
were 1.38 ms and 1.68 ms. Both settings returned identical records on
this corpus, so ignore processing still accounts for most of the gap.
The traces also show the repeated reads and metadata checks that remain
in the file-opening path.

[Linux controls, raw traces, and isolated experiments](evidence/search-setup-output-profile.json)

The [scoped ignore follow-up](scoped-ignore.md) measures filters for a single explicit subtree.

## Same-runner benchmarks

The runner exposed 4 logical CPUs on an
AMD EPYC 7763 64-Core Processor. Both Kujo builds used locked Rust 1.96.0 release
profiles. The harness checked output, diagnostics and exit status before
timing, then ran two warmups and 11 interleaved warm trials with regular-file
stdout. Blood had comparable results on 26 of 26
workloads. Wall-clock medians use milliseconds.

| Workload | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 3.24 | 3.26 | 1.91 | 1.94 | 2.44 | 1.41 | 0.95 |
| large-literal | 5.84 | 5.69 | 4.25 | 4.26 | 5.01 | 3.33 | 5.35 |
| large-no-match | 5.59 | 5.60 | 4.06 | 4.05 | 4.85 | 3.48 | 7.43 |
| large-literals | 5.64 | 5.73 | 4.18 | 4.17 | 5.93 | 3.82 | 8.96 |
| large-regex | 6.22 | 6.08 | 4.49 | 4.64 | 5.27 | 3.97 | 3.03 |
| common-count-lines | 10.67 | 10.53 | 8.94 | 8.95 | 21.67 | 8.09 | 11.26 |
| common-output | 40.74 | 40.46 | 38.67 | 38.89 | 48.08 | 29.53 | 41.21 |
| common-prefixed-output | 74.14 | 70.35 | 69.66 | 89.14 | 96.98 | 72.62 | 90.72 |
| standard-input | 5.88 | 5.82 | 4.19 | 4.35 | 4.95 | 3.71 | 5.47 |
| tree-one-thread | 5.33 | 5.32 | 3.99 | 3.98 | 6.24 | 2.95 | 2.62 |
| tree-four-threads | 4.67 | 4.58 | 3.29 | 3.14 | 6.27 | 2.67 | — |
| tree-sparse-one-thread | 13.99 | 13.85 | 12.41 | 12.49 | 13.25 | 10.08 | 10.24 |
| tree-sparse-four-threads | 7.48 | 7.36 | 6.10 | 5.95 | 8.38 | 5.21 | — |
| tree-sparse-line-count | 7.93 | 7.79 | 6.52 | 6.37 | 8.98 | 5.20 | — |
| tree-sparse-file-list | 4.25 | 4.36 | 3.06 | 3.06 | 5.44 | 2.61 | — |
| tree-dense-one-thread | 32.40 | 32.61 | 32.24 | 31.78 | 39.69 | 25.53 | 39.10 |
| tree-dense-four-threads | 31.95 | 28.40 | 40.88 | 29.18 | 45.20 | 26.29 | — |
| repo-fn-output | 8.59 | 7.47 | 7.05 | 5.99 | 11.99 | 4.40 | 13.23 |
| repo-fn-file-list | 6.53 | 5.93 | 5.07 | 4.45 | 11.24 | 3.00 | 2.97 |
| repo-fn-line-count | 6.86 | 6.19 | 5.40 | 4.73 | 11.49 | 3.57 | — |
| kujo-source-tree | 9.00 | 6.92 | 7.46 | 5.49 | 9.61 | 4.04 | — |
| tree-compressed-gzip | 6.56 | 6.51 | 5.17 | 5.05 | 20.27 | 3.88 | — |
| tree-compressed-zstd | 5.77 | 5.78 | 4.24 | 4.31 | 28.92 | 2.67 | — |
| fixed-pattern-file-1000 | 4.68 | 4.59 | 3.21 | 3.21 | 8.68 | 5.63 | 1.89 |
| fixed-pattern-file-10000 | 15.04 | 15.04 | 13.55 | 13.56 | 24.55 | 15.75 | 9.38 |
| source-tree-file-list | 5.21 | 5.20 | 3.79 | 3.83 | 4.47 | 3.42 | 3.43 |

| Selected workload | Prior Kujo rg (ms) | Kujo rg (ms) | Change | Kujo rg / Blood time |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 5.07 | 4.45 | -12.2% | 1.48× |
| repo-fn-output | 7.05 | 5.99 | -15.1% | 1.36× |
| repo-fn-line-count | 5.40 | 4.73 | -12.4% | 1.32× |
| tree-dense-four-threads | 40.88 | 29.18 | -28.6% | 1.11× |

| Command | Lower median than ripgrep | Lower median than Blood | Lower median than GNU rgrep |
| --- | ---: | ---: | ---: |
| `kujo grep` | 19/26 | 3/26 | 7/17 |
| Kujo `rg` | 26/26 | 2/26 | 9/17 |

| Peak RSS (MiB) | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| common-count-lines | 10.25 | 10.25 | 5.12 | 5.12 | 22.62 | 4.75 |
| repo-fn-output | 11.88 | 11.38 | 6.50 | 6.25 | 8.00 | 6.00 |
| repo-fn-line-count | 11.62 | 11.25 | 6.25 | 6.12 | 7.88 | 5.88 |
| tree-sparse-line-count | 9.88 | 9.62 | 4.75 | 4.75 | 6.25 | 4.75 |
| tree-dense-four-threads | 20.38 | 17.88 | 15.05 | 13.12 | 14.38 | 5.50 |

## Verification

The hosted matrix passed 1,060 pinned-ripgrep differential checks
in 5 jobs covering linux-arm64, linux-x64, macos-arm64, macos-x64, windows-x64, with 5 capability skips and zero failures.
Each job ran the CLI and native API contract suites.

The isolated Intel macOS candidate passed 212 differential checks with
one filesystem capability skip and 48 recursive closed-output-pipe
comparisons across the candidate and pinned ripgrep. Vendored globset
passed 352 tests and five doctests with optional Arbitrary and Serde
support enabled. Vendored ignore passed 222 tests and seven doctests.
Independent review checked diagnostics, rule provenance, write failure
propagation, cancellation and file output contiguity through disk spills.
`cargo fmt --check`, `git diff --check`, and the ShipCheck gate passed.
ShipCheck reported four warnings.

Reproduce the qualification with the release configuration from the
workflow and the tools and arguments in the raw benchmark evidence.
The profile script repeats the no-ignore and one-thread controls from
the previous round on the same runner after the timed benchmark.

[Qualification run](https://github.com/kujolang/kujo/actions/runs/49084083348) · [Raw benchmark evidence](evidence/search-setup-output-linux.json) · [Previous round](repository-glob-matching.md)

RunLedger `2026-12-13-gpt-6-reduce-remaining-repository-ignore-setup-and-file-i-o-001`.
