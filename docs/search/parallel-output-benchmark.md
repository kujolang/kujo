# Dense parallel search benchmark

The next pass measured direct worker output, prefix formatting, and line
counts. [Native search throughput hardening](native-search-throughput.md)

File workers previously spilled each result after 128 KiB, including common
recursive searches with a filename and line number on every match. They now
share a 16 MiB staged-output budget per batch, with a 4 MiB ceiling per file.
The main writer sends in-memory results directly to stdout and drains files
in order while workers finish scanning the batch. Larger results still spill
to disk. Path rendering borrows the filename bytes when no conversion is
needed.
The limit controls staged output bytes. Allocator capacity, per-worker
buffers, and runtime state also contribute to peak RSS.

## Same-runner results

The hosted Ubuntu 22.04 runner used an AMD EPYC 7763 CPU with four logical cores.
The Linux x86-64 qualification job built both Kujo commands and the
pre-change standalone from locked release profiles with Rust 1.96.0 and
`runtime-network,search-rg,search-pcre2`. Separate Cargo target directories isolate the
pre-change build at `defa8f92f2f02e230237aec7bb6959510e1d1a14` from the
candidate at `aaabefc813f5e7713fa65c34b893499b593963da`. CI checks that the
standalone binaries differ and logs their SHA-256 digests. The runner built ripgrep
16.0.0 from `669cb4c755db20b26c3af3d923c042ae224c7496` with PCRE2 and used
its installed GNU grep 3.7 in recursive mode for `rgrep`.

Trials were interleaved in seeded order, with 11 measured repetitions and
two warmups per workload and tool. The harness compared output, stderr,
and exit codes before timing. It compared unordered recursive workloads
as multisets of complete records and wrote each trial's stdout to a
regular file. GNU time measured peak RSS in separate trials. Wall-clock
medians below are in milliseconds and include process startup. All 15
workloads passed equivalence checks. GNU grep has no parallel or Git
ignore-aware equivalent for the rows marked with a dash.

| Scenario | kujo grep | Kujo rg | ripgrep | rgrep |
| --- | ---: | ---: | ---: | ---: |
| startup | 3.30 | 1.91 | 2.46 | 0.97 |
| large-literal | 6.53 | 4.85 | 5.20 | 5.72 |
| large-no-match | 6.35 | 4.75 | 5.18 | 7.63 |
| large-literals | 6.59 | 10.83 | 6.11 | 9.23 |
| large-regex | 6.80 | 5.08 | 5.38 | 3.07 |
| common-count-lines | 14.73 | 13.28 | 21.47 | 11.49 |
| common-output | 41.31 | 39.89 | 49.75 | 42.63 |
| common-prefixed-output | 79.85 | 77.79 | 95.61 | 91.44 |
| standard-input | 6.83 | 5.11 | 5.35 | 5.97 |
| tree-one-thread | 6.05 | 4.52 | 6.48 | 2.66 |
| tree-four-threads | 6.78 | 5.22 | 6.54 | — |
| tree-dense-one-thread | 36.32 | 34.12 | 40.16 | 39.29 |
| tree-dense-four-threads | 31.82 | 29.99 | 28.88 | — |
| kujo-source-tree | 11.28 | 9.58 | 9.78 | — |
| source-tree-file-list | 6.35 | 4.54 | 4.81 | 3.68 |

The eight-file, four-thread dense workload emitted 128,000 records and
15,911,152 output bytes. The Kujo standalone fell from **37.48 ms to
29.99 ms**, a **20.0%** reduction. It took 3.8% longer than pinned ripgrep,
while the built-in `kujo grep` took 10.2% longer. Median peak RSS was
5.88 MiB before the change, 18.09 MiB for Kujo `rg`, 23.70 MiB for
`kujo grep`, and 14.25 MiB for ripgrep. The built-in exceeded the
1.5× upstream RSS target on this workload. The standalone met it.

The multi-literal count was slower in the standalone on this runner.
The pre-change and candidate medians were 10.87 and 10.83 ms, versus
6.11 ms for ripgrep and 6.59 ms for the built-in. The retained samples
show this gap across trials. This pass established no cause for the
entry-point difference.

A separate local check reproduced an existing helper lifecycle gap. With
stdout already closed, the parallel command waited for a slow preprocessor
on a second input file. Both Kujo revisions took about two seconds and
returned 1. Pinned ripgrep also waited in parallel and returned 0.

## Verification

Linux x86-64 and ARM64, macOS x86-64 and ARM64, and Windows x86-64 all
passed CLI and native API contract tests. Against pinned ripgrep, 985
differential cases passed. Five cases were skipped for unavailable
platform capabilities. The ordered-output regression compares serial and
parallel records across multiple batches containing memory-backed and
disk-backed results. Local isolated-engine verification passed 40
search unit tests. Independent review covered file ordering, spool writes,
and worker shutdown. ShipCheck passed 12 checks with four warnings.

## Reproduction

Use the build commands in the [qualification workflow](../../.github/workflows/native-search-qualification.yml).
Run the same benchmark with the search commands and the baseline build on one machine:

```sh
python3 scripts/native_search_verify.py benchmark \
  --upstream /path/to/ripgrep/target/release/rg \
  --kujo /path/to/candidate/target/release/kujo \
  --kujo-rg /path/to/candidate/target/release/rg \
  --before-rg /path/to/baseline/target/release/rg \
  --rgrep /usr/bin/grep --repeat 11 --warmup 2 \
  --report /tmp/native-search-parallel-output.json
```

[Raw Linux samples](evidence/parallel-output-linux.json) · [Qualification run](https://github.com/kujolang/kujo/actions/runs/49000080352) · [Hosted Linux artifact](https://github.com/kujolang/kujo/actions/runs/49000080352/artifacts/16628651926)
