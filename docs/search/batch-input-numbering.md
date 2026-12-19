# Shared input reads and dense numbered output

[Qualification run 49136479677](https://github.com/kujolang/kujo/actions/runs/49136479677)
compared source `d2b1a398b251eb34eb9aa5940108ec97f840478c` with `ef32c1afe84e83536f5f9a0b86b6e872af0753f8`.
The unchanged 26 workloads ran on the same Linux x86-64 runner, with 11
interleaved warm trials per binary after two warmups and a regular-file
stdout sink. The runner reported 4 logical
cores on AMD EPYC 7763 64-Core Processor. Every workload agreed on
output, diagnostics and exit
status before timing. Unordered recursive output was compared as complete
records. GNU time collected peak RSS in separate trials.
[Raw timings and memory samples](evidence/batch-input-numbering-linux.json)

| Entry point | Blood bgrep 0.1.7 | ripgrep 16.0.0 | GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 8/26 | 26/26 | 10/17 |
| Kujo rg | 10/26 | 26/26 | 10/17 |
| kujo grep | 2/26 | 20/26 | 10/17 |

Wins are determined from unrounded wall-clock medians. GNU rgrep ran on
17 equivalent workloads. The target is 26/26 against Blood.

Parallel file enumeration lowered the sparse-tree median by 15.3%, from
3.10 ms to 2.62 ms. Blood took 2.72 ms. The default repository matching
paths and match output still took longer than Blood. Dense prefixed
output regressed from 65.32 ms to 88.07 ms in median wall time. Its
median total CPU time improved from 61.02 ms to 59.65 ms. Wall-clock
samples spanned roughly 57 to 109 ms across the compared binaries, with
overlapping ranges.

## Wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | ripgrep | bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.42 | 1.42 | 2.90 | 2.66 | 1.53 | 0.98 |
| large-literal | 4.23 | 4.05 | 5.79 | 5.87 | 3.82 | 5.90 |
| large-no-match | 4.40 | 4.03 | 5.73 | 5.73 | 4.18 | 8.15 |
| large-literals | 4.14 | 4.25 | 5.67 | 6.40 | 4.38 | 9.69 |
| large-regex | 4.92 | 4.98 | 6.50 | 6.00 | 4.82 | 3.74 |
| common-count-lines | 7.82 | 7.81 | 9.26 | 22.26 | 8.86 | 11.91 |
| common-output | 33.32 | 33.06 | 33.96 | 51.93 | 32.66 | 44.62 |
| common-prefixed-output | 65.32 | 88.07 | 74.49 | 119.78 | 72.61 | 92.37 |
| standard-input | 3.97 | 3.93 | 5.60 | 5.32 | 4.17 | 5.75 |
| tree-one-thread | 4.13 | 4.09 | 5.63 | 6.42 | 3.13 | 2.68 |
| tree-four-threads | 3.23 | 3.25 | 4.79 | 6.50 | 2.73 | — |
| tree-sparse-one-thread | 13.29 | 13.40 | 15.04 | 14.33 | 10.94 | 11.02 |
| tree-sparse-four-threads | 6.04 | 6.43 | 7.98 | 9.36 | 5.44 | — |
| tree-sparse-line-count | 6.67 | 6.31 | 7.99 | 8.90 | 5.70 | — |
| tree-sparse-file-list | 3.10 | 2.62 | 4.14 | 4.64 | 2.72 | — |
| tree-dense-one-thread | 29.07 | 34.84 | 29.80 | 41.29 | 26.99 | 41.68 |
| tree-dense-four-threads | 39.30 | 27.07 | 37.87 | 40.89 | 27.49 | — |
| repo-fn-output | 5.60 | 5.63 | 7.15 | 12.33 | 4.52 | 13.67 |
| repo-fn-file-list | 4.23 | 4.20 | 5.78 | 11.71 | 3.11 | 3.13 |
| repo-fn-line-count | 4.80 | 4.69 | 6.45 | 12.18 | 3.98 | — |
| kujo-source-tree | 5.42 | 5.34 | 7.02 | 10.11 | 4.33 | — |
| tree-compressed-gzip | 3.86 | 3.78 | 5.45 | 20.19 | 3.97 | — |
| tree-compressed-zstd | 3.43 | 3.28 | 4.91 | 29.84 | 2.69 | — |
| fixed-pattern-file-1000 | 2.05 | 2.02 | 3.54 | 9.24 | 5.97 | 2.00 |
| fixed-pattern-file-10000 | 5.87 | 5.93 | 7.52 | 25.25 | 16.83 | 10.08 |
| source-tree-file-list | 3.94 | 3.91 | 5.65 | 4.81 | 3.73 | 3.62 |

Median CPU time in dense prefixed output was
61.02 ms before and
59.65 ms after.

## Changes and interpretation

- Unix ordinary file input reads share a buffer between BOM detection and
  scanning. They read through EOF or the requested search stopping point.
  The same transcoder handles BOM input and the initial chunk is split
  around the probe when binary bytes can affect selection.
- Parallel directory enumeration publishes work directly to its deque
  and checks for sleepers in bounded batches. Walkers reuse empty rule
  state when per-directory rules and symlink tracking are disabled.
- Dense consecutive file line numbers increment within the current prefix.
  The formatter falls back to ordinary decimal conversion on gaps and
  width changes. A short sample keeps sparse output on ordinary formatting.
- Small Zstandard members decode into a bounded reusable destination.
  Every member must fit the existing declared-window bound. An independent
  review found that the one-shot decoder could accept an oversized window
  rejected by the reference helper; the shipped window check retains that
  helper path.

- Regex compilation feeds the parsed syntax directly to the HIR translator.
  Smart case still inspects that syntax. Word and whole-line modes parse the
  wrapped form so that diagnostic locations remain consistent.
- The byte-for-byte checks exposed a pre-existing record terminator mismatch
  in search summaries. Counts and matched or unmatched filenames now use
  NUL or CRLF when selected. Enumeration with `--files` uses its filename
  separator. Eight differential cases cover these options.
- An oversized-window Zstandard probe returned exit status 2 and empty
  stdout in both programs. The external decoder error wrappers still
  differ because Kujo sends the validated file descriptor to the helper
  through stdin. The 15-byte reproducer is
  `28b52ffd0090310000544f4b454e0a` with arguments `-zF TOKEN`.

- Unordered `--files` listings with an explicit worker count use the same
  traversal and batched output as parallel record searches. On the local
  1,280-file fixture, wall time moved from 38.30 ms to 28.89 ms and total
  CPU time rose from 27.42 ms to 31.87 ms. The new listing also matched
  ripgrep's exit status when stdout was closed before the search.

The standalone prototype passed 225 differential cases against pinned
ripgrep on Intel macOS, with one filesystem capability skip. Shipcheck
passed its gate with four repository warnings. The scoped engine suite passed 51\nunit tests before the file-listing change. An additional 360 generated\npattern and option combinations agreed before and after the regex compiler\nchange. An earlier Linux
qualification measured combined `read` and `pread64` counts of 345 before
and 191 after on matching repository filenames. Release comparisons use
the run at the top of this report.
[Earlier qualification](https://github.com/kujolang/kujo/actions/runs/49131501443)

The listing cohort compared byte-exact names when sorted and matching
multisets for unordered output. The pinned binary and current candidate
both exited 0 against a closed reader on a listing larger than 64 KiB.

## Earlier qualification stages

| Source qualified | Prior wins vs Blood | Candidate wins vs Blood | Prefixed wall before (ms) | After (ms) |
| --- | ---: | ---: | ---: | ---: |
| [Window guard](https://github.com/kujolang/kujo/actions/runs/49131501443) | 6/26 | 8/26 | 159.23 | 159.28 |
| [Numbered output](https://github.com/kujolang/kujo/actions/runs/49131808156) | 8/26 | 7/26 | 65.89 | 87.98 |
| [Regex and summary fixes](https://github.com/kujolang/kujo/actions/runs/49134319982) | 10/26 | 9/26 | 176.22 | 175.87 |

The earlier Linux runs used different runner and storage conditions.
Each row is a same-runner comparison. Median CPU in the numbered-output
qualification fell from 60.45 ms to 59.03 ms while median wall time rose.

Scratch variants for wider reads, caching the previous literal column,
using the caller as a traversal worker, and enumerating ancestors in
place of negative ignore probes were evaluated and omitted. Bounded
ancestor enumeration eliminated 18 stat calls in the local repository
probe, while all three local search medians rose. These trials help
distinguish syscall counts from end-to-end latency.

## Repository controls

| Workload | Prior Kujo rg (ms) | Kujo rg (ms) | Blood (ms) |
| --- | ---: | ---: | ---: |
| filenames | 4.220 | 4.026 | 3.138 |
| filenames-single | 4.916 | 5.000 | 3.699 |
| filenames-no-ignore | 3.105 | 2.656 | 2.793 |
| output | 5.081 | 5.100 | 4.114 |
| output-single | 6.924 | 7.135 | 5.367 |
| output-no-ignore | 3.941 | 3.836 | 3.994 |

The matching-filenames trace issued 345
combined read and pread64 calls before, and
191 after.
[Raw repository profiles and traces](evidence/batch-input-numbering-profile.json)

## Verification

| Runner | Passed | Skipped cases |
| --- | ---: | --- |
| linux-arm64 | 227 | — |
| linux-x64 | 227 | — |
| macos-arm64 | 225 | non-UTF-8 filename |
| macos-x64 | 225 | non-UTF-8 filename |
| windows-x64 | 221 | non-UTF-8 filename, compress-lz4, compress-unix |

[Previous round](prefixed-and-ignore.md) · RunLedger
`2026-12-13-gpt-6-verify-native-search-batch-traversal-and-dense-output-against-the-unchanged-blood-suite-001`.
