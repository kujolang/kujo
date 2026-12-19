# Search setup, literal matching, and buffered output

[Qualification run 49121119157](https://github.com/kujolang/kujo/actions/runs/49121119157) compares
`601831bc755e120f768c97b23fd17b7de4184a79` against `8432784de9cd9bb87b8a0309c976d3d61a67810f`. The Linux x86-64 job ran 11 warm
trials per workload after two warmups, using the same runner and a truncated
regular-file output sink for all tools. The candidate and comparators verified
stdout, stderr and exit status before timing. Recursive workloads compare
complete records independent of order. RSS comes from separate GNU time runs.
The [raw report](evidence/fast-search-paths-linux.json) preserves commands,
duration and RSS samples, result checks and build details.

Kujo `rg` had the lower median on **8/26** comparable
workloads against Blood `bgrep` 0.1.7, **26/26**
against ripgrep 16.0.0 and **10/17** against GNU rgrep.
`kujo grep` scored **3/26**, **19/26**
and **10/17** respectively. These counts use the raw
medians before rounding.

| Qualification run | Prior Kujo rg wins vs Blood | Candidate Kujo rg wins vs Blood |
| --- | ---: | ---: |
| [49118607948](https://github.com/kujolang/kujo/actions/runs/49118607948) | 3/26 | 7/26 |
| [49119244014](https://github.com/kujolang/kujo/actions/runs/49119244014) | 2/26 | 6/26 |
| [49121119157](https://github.com/kujolang/kujo/actions/runs/49121119157) | 3/26 | 8/26 |

Each pair used its own runner. The score counts workloads with a lower raw
median than Blood on that runner.

## Median wall time in milliseconds

| Workload | Prior Kujo rg | kujo grep | Kujo rg | ripgrep | bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.93 | 2.60 | 1.36 | 2.50 | 1.42 | 0.95 |
| large-literal | 4.44 | 5.44 | 4.00 | 5.30 | 3.47 | 5.59 |
| large-no-match | 4.08 | 5.14 | 3.58 | 4.99 | 3.66 | 7.56 |
| large-literals | 4.15 | 5.15 | 3.62 | 5.97 | 3.87 | 9.01 |
| large-regex | 4.67 | 6.05 | 4.40 | 5.48 | 4.05 | 3.14 |
| common-count-lines | 9.44 | 9.00 | 7.51 | 21.93 | 8.56 | 11.51 |
| common-output | 39.37 | 31.78 | 30.54 | 49.36 | 30.04 | 41.90 |
| common-prefixed-output | 69.92 | 62.57 | 85.49 | 100.82 | 73.96 | 91.32 |
| standard-input | 4.34 | 5.26 | 3.68 | 5.00 | 3.73 | 5.45 |
| tree-one-thread | 4.04 | 5.42 | 4.08 | 6.33 | 3.03 | 2.64 |
| tree-four-threads | 3.20 | 4.67 | 3.25 | 6.52 | 2.68 | — |
| tree-sparse-one-thread | 12.76 | 14.33 | 12.77 | 13.64 | 10.50 | 10.52 |
| tree-sparse-four-threads | 6.22 | 7.52 | 6.05 | 9.24 | 5.35 | — |
| tree-sparse-line-count | 6.49 | 8.10 | 6.62 | 8.34 | 5.39 | — |
| tree-sparse-file-list | 3.15 | 4.57 | 3.18 | 4.60 | 2.71 | — |
| tree-dense-one-thread | 32.23 | 30.01 | 33.86 | 40.70 | 26.32 | 40.65 |
| tree-dense-four-threads | 40.92 | 37.30 | 27.11 | 40.03 | 27.01 | — |
| repo-fn-output | 5.48 | 6.94 | 5.54 | 12.11 | 4.38 | 13.38 |
| repo-fn-file-list | 3.99 | 5.53 | 4.07 | 11.26 | 2.96 | 2.98 |
| repo-fn-line-count | 4.36 | 5.99 | 4.42 | 11.68 | 3.64 | — |
| kujo-source-tree | 5.22 | 6.87 | 5.26 | 9.76 | 4.00 | — |
| tree-compressed-gzip | 5.04 | 5.37 | 3.89 | 19.93 | 3.98 | — |
| tree-compressed-zstd | 4.29 | 4.96 | 3.45 | 30.01 | 2.68 | — |
| fixed-pattern-file-1000 | 3.28 | 3.37 | 1.99 | 9.09 | 5.85 | 1.91 |
| fixed-pattern-file-10000 | 13.64 | 7.19 | 5.69 | 24.73 | 16.10 | 9.70 |
| source-tree-file-list | 3.87 | 5.31 | 3.91 | 4.50 | 3.53 | 3.45 |

On the final runner, Kujo `rg`'s dense count median fell from 9.44 to
7.51 ms and its dense four-thread output median fell from 40.92 to
27.11 ms. Prefixed output rose from 69.92 to 85.49 ms in wall time.
Its median user CPU time fell from 26.30 to 18.84 ms, and median
system CPU time was 42.24 and 41.90 ms. Blood still leads on default
repository listing and match output.

## Changes verified

- A single explicitly named regular file or stdin skips constructing a
  directory walker when filters and diagnostics permit. The regular file
  open still validates the input. Automatic worker detection is deferred
  when there is only one input and debug logging is disabled.
- Fixed literal alternatives of equal width can share a prefix finder for
  large pattern sets with short, non-overlapping prefixes. Other
  alternatives keep Aho-Corasick. The shared-prefix path checks both match
  spans and result precedence, including false candidates and invalid input bytes.
- Literal line counts find matches inside complete chunks. Common neighboring
  matches can reuse a recently confirmed position while checking the next
  line boundary. Buffered plain output skips context formatting and can
  write adjacent unprefixed matches with one buffer write.
- Already authorized bounded gzip and zstd decoding reuse input and output
  allocations. zstd also reuses decoder state. Decoder errors, oversized
  expansion, and binary data continue through the existing helper handling.
  Eligible full record output uses the existing parallel tree workers.

## Linux repository profile

The separate controls used identical complete result records. This comparison
shows how much of the remaining gap on this repository depends on ignore
processing. Syscall summaries are in the [raw profiles](evidence/fast-search-paths-profile.json).

| Workload | Kujo rg (ms) | bgrep (ms) |
| --- | ---: | ---: |
| filenames | 3.860 | 2.853 |
| filenames-single | 4.445 | 3.095 |
| filenames-no-ignore | 2.652 | 2.617 |
| output | 4.884 | 3.740 |
| output-single | 6.429 | 4.586 |
| output-no-ignore | 3.753 | 3.608 |

## Verification

| Runner | Passed | Skipped | Skipped cases |
| --- | ---: | ---: | --- |
| linux-arm64 | 217 | 0 | — |
| linux-x64 | 217 | 0 | — |
| macos-arm64 | 215 | 1 | non-UTF-8 filename |
| macos-x64 | 215 | 1 | non-UTF-8 filename |
| windows-x64 | 211 | 3 | non-UTF-8 filename, compress-lz4, compress-unix |

Intel macOS local checks included 48 isolated search unit tests and the
full CLI and native search contract suites. Shipcheck passed with
4 repository warnings. Independent review reproduced a slow case
for long and overlapping shared prefixes. The tested commit bounds both
costs and covers the fallback in a regression test. Nine interleaved Intel
macOS trials with 32 alternatives and a 256 KiB all-`a` input returned the
same empty match result as the oracle. The [local regression
samples](evidence/fast-search-paths-prefix-regression.json) cover periodic
24-byte and 1,024-byte prefixes.

Wider reads, raw stdout on Unix, calling-thread traversal and empty-node
reuse produced mixed timings in local trials. The helper still has an
existing timing-dependent diagnostic gap when an early match closes a
truncated gzip stream. A mixed fixture lost one error in 2 of 150 Kujo
runs and in 0 of 150 pinned ripgrep runs. Its stdout and status stayed
the same.
