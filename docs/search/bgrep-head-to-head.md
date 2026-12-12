# Kujo and Blood bgrep head-to-head

The follow-up measures dense output after reducing queue depth.
[Dense parallel search benchmarks](dense-output-queue.md)

## Comparison

Blood's published repository comparisons use bgrep 0.1.5 and ripgrep 16
on an Apple M5 Max, with warm caches. The reported repository speedups
span 1.15× to 1.99×, with a separate 3.26× zstd result. This study runs the
pinned bgrep 0.1.7 release, ripgrep 16.0.0, GNU grep 3.7 in recursive
mode, and both Kujo entry points on one Linux x86-64 runner. [Blood's published benchmark](https://blood-lang.org/bgrep) · [Blood v0.1.7 checksum](https://blood-lang.org/releases/bgrep/v0.1.7/SHA256SUMS.txt)

CI fetches the x86-64 release archive directly, checks its published
SHA-256, and runs the extracted executable in the job's temporary
directory. The baseline is Kujo `3de3aa311fe13d56b6f7ff68b0f386cd04bad72e`.
The candidate is `662eae13f4325adc386d725d1de3f7317a70fe85`. Both builds
use locked Rust 1.96.0 release profiles and the same features with separate
target directories.

Before timing, each command must match the pinned ripgrep exit code,
diagnostics, and output. Unordered tree workloads compare exact record
multisets. Blood rows with different results are recorded and excluded
from timing. The runs use two warmups, 11 interleaved warm-cache trials,
and regular-file stdout. The table reports wall-clock medians in
milliseconds. GNU time collects peak RSS in separate trials.

The corpus includes 1,280 small files, dense output, literal and regex
searches, unmodified Kujo Rust sources with `fn ` as the pattern, and
separate sets of 40 gzip or zstd archives where the codec is available.
GNU rgrep is omitted when it cannot reproduce the workload's behavior.

## Small-file search change

Kujo now checks eligible byte-literal file selections directly against a
bounded buffer, using the existing compiled literal matcher. This skips
decoder and record-buffer setup for ordinary files up to 8 KiB. It
preserves the initial three-byte binary probe and falls back to streaming
for BOM input, changing file lengths, and flagged modes needing the full
scanner. The qualification also caught and corrected an existing
`--files-without-match` deviation for skipped binary files.

## Parallel record output

For one recursive root without sorting, headings or context separators,
the parallel ignore walker now scans and formats plain output on its
own workers. This avoids the earlier round trips through a separate pool
and waits at each path batch. Small file results share output batches.
Larger results stay contiguous and spill to temporary files when the
worker's spool reaches its memory limit. Each worker, queue slot and the
writer fit into a 16 MiB logical spool budget, with separate small
buffers for batched output. The existing stdin and context paths retain
their streaming and file separator behavior. Treating the stdin
sentinel as a directory when the working directory contained a folder
named `-` previously added a filename prefix and could have selected
the new scheduler. A fixture now covers the explicit and implicit
stdin forms.

## Compressed search change

The preliminary head-to-head measured 45 ms for Kujo gzip search and
119 ms for Kujo zstd search, versus 3.82 ms and 2.46 ms for Blood.
Kujo was launching an external decoder for every file. [Preliminary CI run](https://github.com/kujolang/kujo/actions/runs/49018850916)

Kujo now decodes eligible named gzip and zstd files in process on Unix
when the system helper is the first executable on PATH. The path caps
compressed input at 256 KiB and expanded output at 1 MiB, and zstd history
at 4 MiB. Custom helpers, byte-limited searches, binary decoded content,
oversize streams and decoder failures use the established streaming path. That fallback
retains helper behavior for malformed archives. The first candidate
only recognized system helpers in `/usr/bin` and `/bin`, so
the hosted Ubuntu runner still launched its `/usr/local/bin/zstd` for
each archive. The final candidate also recognizes that location for a
root-owned ELF executable that groups and other users cannot write to.
[Runner image zstd installation](https://github.com/actions/runner-images/blob/5c4bc3b59d66d73023c10b8ed099d546ccda1124/images/ubuntu/scripts/build/install-zstd.sh)

The local truncated gzip probe found an existing formatting difference between Kujo and
ripgrep helper diagnostics. Both emitted the same partial match and
exited with status 2.

| Workload | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | ripgrep | bgrep | rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 3.33 | 3.22 | 1.79 | 1.84 | 2.39 | 1.32 | 0.85 |
| large-literal | 7.37 | 7.24 | 5.71 | 5.75 | 5.45 | 4.30 | 6.18 |
| large-no-match | 6.74 | 6.71 | 5.21 | 5.15 | 5.05 | 4.14 | 7.71 |
| large-literals | 7.03 | 7.14 | 5.79 | 5.78 | 6.36 | 4.56 | 9.05 |
| large-regex | 7.35 | 7.11 | 5.53 | 5.74 | 5.38 | 4.50 | 3.66 |
| common-count-lines | 11.78 | 11.72 | 10.00 | 10.29 | 17.04 | 8.43 | 10.17 |
| common-output | 94.29 | 94.06 | 91.37 | 92.81 | 99.51 | 83.50 | 93.58 |
| common-prefixed-output | 176.89 | 178.67 | 174.95 | 176.75 | 198.94 | 164.99 | 193.17 |
| standard-input | 7.22 | 7.23 | 5.67 | 5.84 | 5.98 | 4.76 | 6.22 |
| tree-one-thread | 5.90 | 5.37 | 4.09 | 3.97 | 6.53 | 2.96 | 2.71 |
| tree-four-threads | 6.37 | 6.33 | 4.94 | 4.91 | 6.15 | 2.53 | — |
| tree-sparse-one-thread | 15.08 | 13.38 | 13.42 | 12.10 | 12.88 | 9.80 | 9.79 |
| tree-sparse-four-threads | 9.12 | 8.20 | 8.41 | 7.67 | 8.32 | 4.78 | — |
| tree-sparse-file-list | 4.03 | 4.02 | 2.73 | 2.72 | 4.96 | 2.40 | — |
| tree-dense-one-thread | 80.34 | 80.20 | 78.94 | 79.08 | 87.08 | 74.87 | 85.28 |
| tree-dense-four-threads | 92.81 | 84.28 | 80.68 | 83.31 | 77.88 | 75.64 | — |
| repo-fn-output | 14.04 | 13.21 | 12.20 | 11.73 | 11.70 | 5.36 | 13.14 |
| repo-fn-file-list | 10.59 | 10.32 | 8.80 | 8.91 | 10.12 | 2.89 | 3.03 |
| repo-fn-line-count | 11.09 | 11.18 | 9.52 | 9.61 | 10.53 | 3.40 | — |
| kujo-source-tree | 10.47 | 10.58 | 8.87 | 8.98 | 9.27 | 4.08 | — |
| tree-compressed-gzip | 49.56 | 6.46 | 47.95 | 4.70 | 18.02 | 3.68 | — |
| tree-compressed-zstd | 124.37 | 5.72 | 123.21 | 4.14 | 25.31 | 2.64 | — |
| source-tree-file-list | 5.82 | 5.68 | 4.18 | 4.22 | 4.44 | 3.52 | 3.39 |

## Results

The Linux runner exposed four logical CPUs on an AMD EPYC 9V74.

Blood returned equivalent output and posted a lower median than both
Kujo commands in all 23 workloads.

On the 40-file gzip workload, Kujo rg fell from 47.95 ms to 4.70 ms,
3.8× as fast as ripgrep. On zstd, it fell from 123.21 ms to 4.14 ms,
6.1× as fast as ripgrep. Blood took 3.68 ms and 2.64 ms respectively.

The four-thread sparse file-selection median improved from 8.41 ms to
7.67 ms for Kujo rg. On dense four-thread output, the built-in improved
from 92.81 ms to 84.28 ms and standalone rose from 80.68 ms to 83.31 ms.
On the Kujo source tree, Blood used 5.36 ms for matching records and
2.89 ms for matching filenames. Kujo rg used 11.73 ms and 8.91 ms.

Peak RSS medians in MiB from separate trials

| Workload | kujo grep | Kujo rg | ripgrep | bgrep | rgrep |
| --- | ---: | ---: | ---: | ---: | ---: |
| startup | 10.25 | 5.12 | 6.25 | 4.38 | 1.88 |
| repo-fn-output | 12.50 | 7.00 | 8.00 | 6.00 | 2.00 |
| tree-dense-four-threads | 17.75 | 12.50 | 14.25 | 5.50 | — |
| tree-compressed-gzip | 13.23 | 7.38 | 6.75 | 4.88 | — |
| tree-compressed-zstd | 12.38 | 6.50 | 6.88 | 4.88 | — |

## Verification and reproduction

Five-platform CI passed 1,050 differential cases against pinned ripgrep with
five capability skips and zero failures. The isolated Intel macOS core
passed 48 unit tests and 210 differential cases with one capability skip.
Spill tests compared more than 9 MiB of result bytes with pinned ripgrep
and a duplex-stdin test verified output before input reached EOF. In a separate
Intel macOS check with the system gzip helper, 40-file gzip search fell from
66.40 ms to 29.78 ms for the isolated Kujo engine, while ripgrep took
56.55 ms.

An independent review confirmed unchanged output for its multiline
normal and replacement probes. Its `-Uo` and `-U --vimgrep` probes
found existing continuation formatting differences with pinned
ripgrep. The sustained broken-pipe probe terminated for both tools. Kujo exited
with status 1 and ripgrep with status 0. The previous Kujo build showed
the same difference.

Use the optimized builds and release checksum described in CI. The decoded
input size of each compressed fixture is recorded with the raw samples.
[CI workflow](../../.github/workflows/native-search-qualification.yml)

```sh
python3 scripts/native_search_verify.py benchmark \
  --upstream /path/to/ripgrep/rg --bgrep /path/to/bgrep/bgrep \
  --kujo /path/to/kujo --kujo-rg /path/to/kujo-rg \
  --before-kujo /path/to/prior-kujo --before-rg /path/to/prior-kujo-rg \
  --rgrep /usr/bin/grep --repeat 11 --warmup 2 \
  --report /tmp/kujo-bgrep-head-to-head.json
```

[Raw Linux samples](evidence/bgrep-head-to-head-linux.json) · [Final qualification run](https://github.com/kujolang/kujo/actions/runs/49025921962)
