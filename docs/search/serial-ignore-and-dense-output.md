# Search traversal, bounded ignore globs, and dense output

[Qualification run 49146495146](https://github.com/kujolang/kujo/actions/runs/49146495146)
compared source `7b44ab473adf10b5c158bb190edc3e4009408629` with `d2b1a398b251eb34eb9aa5940108ec97f840478c`.
The unchanged 26 workloads ran on the same Linux x86-64 runner, with 11
interleaved warm trials per binary after two warmups and a regular-file
stdout sink. The runner reported 4 logical
cores on AMD EPYC 9V45 96-Core Processor. The harness verified output,
diagnostics, and exit status before timing. It compared unordered recursive
output as complete
records. GNU time collected peak RSS in separate trials.
[Raw timings and memory samples](evidence/serial-ignore-and-dense-output-linux.json)

| Entry point | Blood bgrep 0.1.7 | ripgrep 16.0.0 | GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 13/26 | 26/26 | 12/17 |
| Kujo rg | 11/26 | 26/26 | 11/17 |
| kujo grep | 4/26 | 20/26 | 10/17 |

Wins are determined from unrounded wall-clock medians. GNU rgrep ran on
17 equivalent workloads. The target for this round was 18/26 against Blood.

## Wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | ripgrep | bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.46 | 0.49 | 0.95 | 1.11 | 0.48 | 0.33 |
| large-literal | 2.14 | 2.25 | 3.01 | 2.92 | 1.96 | 3.63 |
| large-no-match | 2.09 | 2.11 | 2.87 | 2.80 | 2.11 | 5.02 |
| large-literals | 2.20 | 2.15 | 3.09 | 3.54 | 2.21 | 4.86 |
| large-regex | 2.73 | 2.72 | 3.52 | 3.25 | 2.62 | 2.11 |
| common-count-lines | 4.36 | 4.46 | 5.27 | 11.94 | 6.01 | 6.84 |
| common-output | 69.71 | 69.32 | 70.62 | 79.02 | 70.06 | 74.15 |
| common-prefixed-output | 136.00 | 136.17 | 135.93 | 156.23 | 135.98 | 150.16 |
| standard-input | 2.36 | 2.48 | 3.28 | 3.27 | 2.47 | 3.92 |
| tree-one-thread | 1.53 | 1.47 | 2.09 | 2.31 | 1.19 | 0.90 |
| tree-four-threads | 1.47 | 1.52 | 2.36 | 2.83 | 1.22 | — |
| tree-sparse-one-thread | 3.24 | 2.98 | 3.87 | 3.80 | 2.77 | 2.47 |
| tree-sparse-four-threads | 1.98 | 1.93 | 2.61 | 4.25 | 1.97 | — |
| tree-sparse-line-count | 1.84 | 1.76 | 2.37 | 4.45 | 1.73 | — |
| tree-sparse-file-list | 1.06 | 1.09 | 1.69 | 2.63 | 1.14 | — |
| tree-dense-one-thread | 58.46 | 59.52 | 60.62 | 67.09 | 58.60 | 64.87 |
| tree-dense-four-threads | 58.73 | 58.80 | 60.77 | 62.20 | 59.53 | — |
| repo-fn-output | 2.71 | 2.56 | 3.37 | 6.76 | 2.02 | 8.65 |
| repo-fn-file-list | 1.82 | 1.73 | 2.44 | 6.25 | 1.38 | 1.20 |
| repo-fn-line-count | 2.06 | 1.98 | 2.82 | 6.59 | 1.68 | — |
| kujo-source-tree | 2.20 | 2.15 | 2.92 | 4.93 | 1.75 | — |
| tree-compressed-gzip | 1.81 | 1.95 | 2.64 | 9.53 | 2.12 | — |
| tree-compressed-zstd | 1.50 | 1.64 | 2.39 | 11.80 | 1.28 | — |
| fixed-pattern-file-1000 | 0.85 | 0.93 | 1.54 | 4.23 | 2.34 | 0.87 |
| fixed-pattern-file-10000 | 2.54 | 2.58 | 3.33 | 11.49 | 6.56 | 4.59 |
| source-tree-file-list | 1.39 | 1.35 | 2.05 | 1.93 | 1.44 | 1.40 |

Median CPU time in dense prefixed output was
22.44 ms before and
21.27 ms after.

## Changes and interpretation

- Linux obtains the validated input length directly from the open file
  descriptor. Search maintains the existing nonblocking open and follows
  symlinks according to the same path policy.
- Filename and quiet searches can stop after the first complete matching
  record for short fixed needles. Scanner tests cover matches split across
  reads, unterminated records, and binary cancellation.
- Serial CLI traversal discovers ignore names by reusing complete listings of up to
  64 entries already in the directory iterator. Direct probes remain for wide
  directories, errors, and possible case aliases. No persistent directory
  state is cached between runs.
- Terminated output uses two slices and computes the record length once
  across the buffered output adapters. The fallback retains the original
  write order at flush and spill boundaries.
- The Unix input reader preserves the split BOM probe when there is a
  complete initial record or the caller converts binary terminators.
- Short case-sensitive ignore globs use a bounded byte automaton for
  recursive components, ordinary wildcards, and ASCII character classes.
  Each regex group and the aggregate extension matcher cap the number of
  these tables. The matcher retains the existing pattern precedence.

- Regex line counts can search complete blocks when the compiled expression
  consumes bytes, cannot consume the line terminator, and uses no
  zero-width assertions. After finding a match, the scanner continues
  at the next line. Anchors, empty matches, multiline expressions, and
  CRLF still use the record scanner.
- The isolated serial walker matched the pinned oracle on 360 generated
  cases and removed 84 stat calls from the local serial matching-filenames
  run. An independent 180-case walkdir replay verified bounded lookahead,
  iteration order, broken links, cycles, and permission errors.
- The two-slice output prototype lowered local user CPU from 60.78 to
  50.53 ms for 240,000 prefixed records and from 30.39 to 25.61 ms for
  112,000 records across eight files. The smaller-buffer alternative
  increased writes on mixed-density output from 46 to 91 and was omitted.
- Zstandard already reuses one decode context per worker. A smaller
  destination performed similarly on the 40-file fixture and increased
  median CPU by 6.5% on inputs that needed a resize and retry. That change
  was omitted.
- The exact regex implementation passed 79,872 generated comparisons
  against the public per-record scanner. Local dense regex samples used
  56.44 ms median total CPU versus 67.61 ms in the control. The sparse
  regex sample used 18.55 ms versus 17.36 ms, so the Linux benchmark
  remains the release comparison.
- Inlining leaf work after a walker had queued eight entries cut the local
  real-tree wall medians by 1.5–3.9%. Its sparse matching-filenames median
  rose by 1.2%, and sparse matching-filenames CPU rose by 3.1%. Those
  mixed results did not support a scheduler policy change.

## Ignore matcher setup

On Intel macOS, turning off VCS ignore processing in the diagnostic
control cut median total CPU from 39.91 to 32.33 ms for parallel matching
filenames. Output and exit status agreed. A one-file copy of Kujo's
ignore rules used 22.12 ms with VCS rules and 15.73 ms in the control.
An in-process profile attributed 772 of 3,421 sampled stacks to regex-set
and required-extension regex construction.

The bounded glob prototype cut traversal CPU by 16.7% over 75 walks of
the real source tree and 28.1% over 75 walks of the one-file tree. On
local native CLI matching filenames, its median wall time moved from
29.83 to 27.30 ms. The final bounded matcher agreed with the regex oracle
on 1,446,150 generated comparisons and mixed sets covering extension
precedence and fallback. The test included invalid bytes and newline
filenames.
[Raw macOS diagnostic controls](evidence/ignore-glob-controls-macos.json)

On a separate 700-pattern same-extension fixture, all three binaries
enumerated the same 180 files. The bounded CLI used 13.09 MiB median
peak RSS and the control used 13.52 MiB across nine timed runs.

In the final Linux run, the standalone binary went from 13 to 11 wins
against Blood. Matching filenames on Kujo's source tree improved from
1.823 to 1.725 ms and match output from 2.706 to 2.559 ms. Blood took
1.378 and 2.015 ms on those two workloads. Prefixed output used 21.269 ms
median CPU versus 22.437 ms in the control, with both wall medians near
136 ms.

## Earlier CI stages

| Measured source | Baseline wins against Blood | Candidate wins against Blood |
| --- | ---: | ---: |
| [`5ac039e2`](https://github.com/kujolang/kujo/actions/runs/49140781704) | 10/26 | 8/26 |
| [`19d6b205`](https://github.com/kujolang/kujo/actions/runs/49141662190) | 12/26 | 12/26 |
| [`beb4b927`](https://github.com/kujolang/kujo/actions/runs/49142258792) | 10/26 | 8/26 |
| [`d408f9ef`](https://github.com/kujolang/kujo/actions/runs/49143067368) | 9/26 | 9/26 |

Each row compares the binaries on that job's runner and regular-file
output sink.

## Repository controls

| Workload | Prior Kujo rg (ms) | Kujo rg (ms) | Blood (ms) |
| --- | ---: | ---: | ---: |
| filenames | 1.715 | 1.448 | 1.137 |
| filenames-single | 1.729 | 1.397 | 1.064 |
| filenames-no-ignore | 1.117 | 0.900 | 0.953 |
| output | 2.166 | 2.049 | 1.563 |
| output-single | 2.713 | 2.662 | 1.950 |
| output-no-ignore | 1.474 | 1.423 | 1.352 |

The matching-filenames trace issued 191
combined read and pread64 calls before, and
191 after.
[Raw repository profiles and traces](evidence/serial-ignore-and-dense-output-profile.json)

## Verification

The local Intel macOS standalone binary passed 229 comparisons against
pinned ripgrep. The vendored globset suite passed 359 tests and five
doctests. The vendored ignore suite passed 223 tests and seven doctests.
Shipcheck passed its gate with four repository warnings.

| Runner | Passed | Skipped cases | CI result |
| --- | ---: | --- | --- |
| linux-x64 | 231 | — | Pass |
| linux-arm64 | 231 | — | Pass |
| macos-x64 | — | — | queued |
| macos-arm64 | — | — | queued |
| windows-x64 | 225 | non-UTF-8 filename, compress-lz4, compress-unix | Pass |

The [benchmark harness](../../scripts/native_search_verify.py) and the
qualification workflow reproduce the comparison. The previous
input-probe stage, `beb4b927`, completed the full five-platform matrix
in [run 49142258792](https://github.com/kujolang/kujo/actions/runs/49142258792).

[Previous round](batch-input-numbering.md) · RunLedger
`2026-12-13-gpt-6-qualify-native-search-traversal-and-dense-output-against-the-unchanged-26-case-blood-suite-001`.
