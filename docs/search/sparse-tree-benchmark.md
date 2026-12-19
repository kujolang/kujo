# Parallel sparse-tree search

The previous CLI walked directories on the caller and handed file batches to
a separate search pool. That split can stall the pool when directory walking
or opening files dominate the search. For one recursive root and two to twelve
workers, unsorted file selection and count modes now use the ignore walker's workers
to select and search files directly. Workers batch complete records in
roughly 16 KiB chunks and send them to stdout through a bounded queue. Workers check cancellation on directory visits as well as file
visits. The ignore library can finish enumerating one directory before its
next callback.

File listing, sorted, multi-root, quiet, line-buffered, preprocessed,
compressed, dense record and JSON paths use the previous scheduler. Ordinary files up to 8 KiB discovered during traversal can use bounded
read-ahead beneath the BOM decoder.
This combines the physical read of the three-byte probe with the read of the
payload while retaining the decoder's existing logical chunk boundaries,
encoding behavior, and binary detection. Byte-limited searches retain the
original read path.

The preliminary traversal build used 32-path batches for file listing. That
made the Linux standalone listing median rise from 2.62 ms to 3.46 ms and
the built-in rise from 3.65 ms to 4.76 ms. The candidate keeps the serial
listing path. Whole-result batching replaces per-file channel messages in
the parallel search worker. [Preliminary benchmark run](https://github.com/kujolang/kujo/actions/runs/49012658889)

## Same-runner benchmark

The runner was Linux x86-64 on an Intel Xeon Platinum 8573C. The baseline is `125dec71aa234959e8d16266bff5b1d10539e8a0`. The candidate is
`9ce8dfafddab9dd3a1ce2beecbb0d0b45d46e765`. Both Kujo entry points and both
baseline builds use locked release profiles with Rust 1.96.0 and
`runtime-network,search-rg,search-pcre2`. The references are ripgrep 16.0.0 and
GNU grep in recursive mode.

The sparse fixture contains 1,280 small files across 64 directories, with 32
matching files. The harness validates output, diagnostics and exit status
before timing. Unordered cases compare the multiset of complete records.
Timings are medians in milliseconds from 11 interleaved warm-cache trials,
with two warmups and stdout written to a regular file. GNU time measures peak
RSS in separate trials.

| Workload | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | ripgrep | rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 2.56 | 2.51 | 1.45 | 1.45 | 1.97 | 0.69 |
| large-literal | 6.72 | 6.63 | 5.30 | 5.34 | 4.94 | 6.50 |
| large-no-match | 6.06 | 6.14 | 4.81 | 4.74 | 4.50 | 8.82 |
| large-literals | 6.49 | 6.60 | 5.19 | 5.24 | 6.14 | 9.52 |
| large-regex | 6.73 | 6.62 | 5.30 | 5.39 | 4.77 | 3.04 |
| common-count-lines | 11.66 | 11.79 | 10.20 | 10.53 | 18.56 | 11.10 |
| common-output | 94.63 | 95.23 | 94.13 | 95.70 | 101.33 | 94.77 |
| common-prefixed-output | 187.72 | 188.62 | 186.75 | 188.08 | 206.93 | 204.87 |
| standard-input | 6.72 | 6.63 | 5.39 | 5.20 | 5.39 | 6.69 |
| tree-one-thread | 4.51 | 4.42 | 3.23 | 3.21 | 4.01 | 1.84 |
| tree-four-threads | 5.76 | 6.01 | 4.56 | 4.76 | 5.59 | — |
| tree-sparse-one-thread | 10.64 | 10.20 | 9.35 | 8.82 | 7.04 | 5.27 |
| tree-sparse-four-threads | 13.09 | 7.77 | 11.87 | 6.68 | 7.32 | — |
| tree-sparse-file-list | 3.21 | 3.32 | 2.24 | 2.27 | 4.12 | — |
| tree-dense-one-thread | 85.01 | 85.12 | 83.78 | 84.32 | 90.69 | 90.13 |
| tree-dense-four-threads | 81.40 | 81.34 | 80.20 | 80.42 | 82.03 | — |
| kujo-source-tree | 9.69 | 9.60 | 8.40 | 8.20 | 8.61 | — |
| source-tree-file-list | 4.77 | 4.76 | 3.55 | 3.54 | 3.72 | 2.76 |

On the 1,280-file sparse search with four threads, the standalone fell from
11.87 ms to 6.68 ms, a 43.7% reduction, with unchanged 4.75 MiB median peak
RSS. The built-in fell from 13.09 ms to 7.77 ms, a 40.6% reduction. Pinned
ripgrep took 7.32 ms. The ranges overlap between the optimized standalone
and ripgrep. GNU rgrep finished the single-thread sparse search in 5.27 ms,
versus 7.04 ms for ripgrep and 8.82 ms for the Kujo standalone. GNU rgrep
has no multiworker equivalent for these workloads.

The final batch reduced the preliminary slowdown in the small four-thread
tree, where every selected file matched. The standalone moved from
4.56 ms to 4.76 ms on the final same-runner comparison, with overlapping
sample ranges, and ripgrep took 5.59 ms. File listing stayed within
3.5% of the prior Kujo medians after restoring the serial path. Dense
four-thread wall time was essentially flat. On that dense case, the
standalone's median peak RSS was 20.00 MiB versus 15.62 MiB for the
prior build. The candidate did not change the dense scheduling path.

## Verification

Linux x86-64 and ARM64, macOS x86-64 and ARM64, and Windows x86-64 all
passed CLI and native API contract tests. Against pinned ripgrep, 1,025
differential cases passed, five capability cases were skipped, and none
failed. All 18 benchmark workloads passed their output checks. The local
isolated Intel macOS engine passed 205 differential cases, 40 scoped Rust
tests, and closed-pipe, ignore-diagnostic and stdout-exclusion probes.
ShipCheck passed 12 checks with four warnings.

The existing serial listing path omits a diagnostic at a particular depth
boundary. With a root containing `.rgignore` whose only line is `[z-a]`,
`-j4 --files --max-depth=0` returned status 1 for both Kujo and ripgrep in the
local probe. Ripgrep reported the invalid range and both Kujo revisions
emitted empty stderr.

## Reproduction

Use the two isolated Cargo build targets in CI and the benchmark command below.
[Qualification workflow](../../.github/workflows/native-search-qualification.yml)

```sh
python3 scripts/native_search_verify.py benchmark \
  --upstream /path/to/ripgrep/rg \
  --kujo /path/to/candidate/kujo --kujo-rg /path/to/candidate/rg \
  --before-kujo /path/to/baseline/kujo --before-rg /path/to/baseline/rg \
  --rgrep /usr/bin/grep --repeat 11 --warmup 2 \
  --report /tmp/kujo-sparse-tree.json
```

[Raw Linux samples](evidence/sparse-tree-linux.json) · [Qualification run](https://github.com/kujolang/kujo/actions/runs/49014845332) · [CI benchmark artifact](https://github.com/kujolang/kujo/actions/runs/49014845332/artifacts/16634968319)
