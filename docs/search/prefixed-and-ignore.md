# Prefixed output and repository ignore matching

[Qualification run 49127349816](https://github.com/kujolang/kujo/actions/runs/49127349816) compared
`ef32c1afe84e83536f5f9a0b86b6e872af0753f8` with `601831bc755e120f768c97b23fd17b7de4184a79` on Linux x86-64.
The suite ran the same 26 workloads with 11 warm measured repetitions
after two warmups. Timing used a regular-file output sink truncated for
each trial. Output, diagnostics and exit status were checked first.
Unordered recursive workloads compared complete output records. GNU time
recorded peak RSS in separate trials. [Raw samples](evidence/prefixed-and-ignore-linux.json)

| Entry point | Blood bgrep 0.1.7 | ripgrep 16.0.0 | GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 8/26 | 26/26 | 10/17 |
| Kujo rg | 8/26 | 26/26 | 10/17 |
| kujo grep | 2/26 | 19/26 | 10/17 |

Win counts use unrounded wall-clock medians. GNU rgrep was timed on 17
equivalent workloads.

Kujo `rg`'s prefixed output median was 165.71
ms before and 164.04 ms after. Its median total CPU
time was 50.53 ms before and
49.87 ms after. Its median peak RSS was
3.88 MiB
before and 4.12 MiB after. The wall-clock gain was 1%, with Blood
1.85 ms ahead. The benchmark median for matching repository filenames
improved from 3.41 ms to 3.39 ms. The repository match-output median rose
from 5.35 ms to 5.89 ms. The separate repository profile below showed a
small improvement in match output. Blood led the default-ignore cases
in both sets of measurements.

## Wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | ripgrep | bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.12 | 1.13 | 2.20 | 2.08 | 1.18 | 0.79 |
| large-literal | 3.41 | 3.55 | 5.04 | 4.50 | 3.20 | 5.13 |
| large-no-match | 3.20 | 3.19 | 4.60 | 4.14 | 3.12 | 6.69 |
| large-literals | 3.36 | 3.29 | 4.78 | 5.20 | 3.48 | 7.93 |
| large-regex | 3.73 | 3.77 | 5.35 | 4.45 | 3.58 | 2.79 |
| common-count-lines | 5.78 | 5.62 | 7.30 | 15.59 | 7.09 | 8.85 |
| common-output | 82.01 | 82.63 | 82.14 | 96.52 | 81.07 | 90.70 |
| common-prefixed-output | 165.71 | 164.04 | 168.01 | 196.15 | 162.19 | 189.92 |
| standard-input | 3.41 | 3.41 | 4.97 | 4.52 | 3.47 | 5.02 |
| tree-one-thread | 3.57 | 3.48 | 4.77 | 5.44 | 2.64 | 2.32 |
| tree-four-threads | 2.75 | 2.73 | 3.96 | 5.71 | 2.28 | — |
| tree-sparse-one-thread | 11.05 | 10.97 | 12.24 | 11.83 | 8.96 | 9.16 |
| tree-sparse-four-threads | 4.95 | 4.93 | 6.12 | 8.00 | 4.44 | — |
| tree-sparse-line-count | 5.42 | 5.34 | 6.71 | 7.25 | 4.48 | — |
| tree-sparse-file-list | 2.64 | 2.61 | 3.84 | 5.21 | 2.30 | — |
| tree-dense-one-thread | 75.20 | 73.49 | 74.84 | 84.16 | 73.04 | 83.22 |
| tree-dense-four-threads | 72.01 | 71.63 | 74.99 | 75.57 | 72.06 | — |
| repo-fn-output | 5.35 | 5.89 | 6.67 | 10.63 | 3.75 | 13.02 |
| repo-fn-file-list | 3.41 | 3.39 | 4.75 | 9.49 | 2.54 | 2.66 |
| repo-fn-line-count | 3.63 | 3.63 | 4.95 | 9.76 | 2.97 | — |
| kujo-source-tree | 4.48 | 4.44 | 5.78 | 8.26 | 3.43 | — |
| tree-compressed-gzip | 3.17 | 3.11 | 4.40 | 17.48 | 3.40 | — |
| tree-compressed-zstd | 2.83 | 2.89 | 4.17 | 23.18 | 2.33 | — |
| fixed-pattern-file-1000 | 1.72 | 1.73 | 2.94 | 7.57 | 4.84 | 1.69 |
| fixed-pattern-file-10000 | 4.66 | 4.68 | 6.07 | 19.98 | 12.54 | 8.43 |
| source-tree-file-list | 3.38 | 3.32 | 4.53 | 3.93 | 3.11 | 3.05 |

## Implementation and evidence

- Prefixed records can fill their existing output buffer in one call. At
  a flush or spill boundary the writer sends the original slices in their
  original order. The stdout adapter avoids taking the stdout lock merely
  to query vectored-write support. The same mechanism joins simple filename
  records with their terminators.
- On Unix, numbered and byte-offset output redirected to a regular file
  uses a 256 KiB buffer. The Intel macOS write trace counted
  129 writes with the original capacity
  and 59 writes with the larger capacity.
  Pipe output took 129 writes with either capacity policy,
  and every output had the same SHA-256. [Write counts](evidence/prefixed-and-ignore-writes.json)
- Ignore and file type matching retain only the highest applicable rule
  index. They no longer allocate and sort temporary lists of matches or
  create a parallelism-sized pool for those lists. Last-rule precedence,
  directory-only restrictions and the existing GlobSet ordered API remain
  covered by the targeted regression tests.
- Independent buffer testing checked 130,410 cases for output bytes, flush
  boundaries, short writes and error phases. The synthetic stdout formatter
  probe used a null sink. Its measured medians were 265.57 ms for separate
  writes and 213.76 ms for the buffered record path with the stdout adapter.
  This probe is separate from the full CLI benchmark.

The two earlier CI runs tested the direct record path before and after the
stdout adapter. They used different processors and storage conditions from
each other, so each run has its own before/after comparison.
[Direct record run](https://github.com/kujolang/kujo/actions/runs/49124797942)
[Stdout adapter run](https://github.com/kujolang/kujo/actions/runs/49124997535)

## Repository search controls

Comparisons in this table use a separate repository profile with equivalent
complete records. [Raw profile and syscall counts](evidence/prefixed-and-ignore-profile.json)

| Workload | Prior Kujo rg (ms) | Kujo rg (ms) | bgrep (ms) |
| --- | ---: | ---: | ---: |
| filenames | 3.159 | 3.051 | 2.299 |
| filenames-single | 3.771 | 3.653 | 2.578 |
| filenames-no-ignore | 2.429 | 2.113 | 2.115 |
| output | 3.932 | 3.897 | 2.966 |
| output-single | 5.417 | 5.367 | 3.873 |
| output-no-ignore | 2.993 | 2.951 | 2.879 |

## Platform verification

| Runner | Passed | Skipped | Skipped cases |
| --- | ---: | ---: | --- |
| linux-arm64 | 218 | 0 | — |
| linux-x64 | 218 | 0 | — |
| macos-arm64 | 216 | 1 | non-UTF-8 filename |
| macos-x64 | 216 | 1 | non-UTF-8 filename |
| windows-x64 | 212 | 3 | non-UTF-8 filename, compress-lz4, compress-unix |

Local optimized search matched the pinned oracle on 216 cases, with one
unsupported filename fixture on Intel macOS. Four separate checks covered
ignore precedence and directory-only rules. Shipcheck passed with four
repository warnings.

[Previous round](scoped-ignore.md) · RunLedger
`2026-12-13-gpt-6-reduce-prefixed-output-and-repository-search-costs-against-blood-001`.
