# Sparse record selection and dense output

[Qualification run 49191097909](https://github.com/kujolang/kujo/actions/runs/49191097909)
compared `86c69baaa0245853e0d468f9061ee30dd5e4e3a3` with `c3abd8eea401f38b3c27ccb18e1e404be285bea2` on one Linux x86-64
runner with 4 logical cores on
AMD EPYC 7763 64-Core Processor. The unchanged workload suite verifies the
compared output, diagnostics, and exit status. It then runs 11 interleaved
timed repetitions after two warmups and records separate peak RSS trials.
[Raw samples](evidence/sparse-records-and-output-sinks-linux.json)

| Entry point | Blood bgrep 0.1.7 | ripgrep 16.0.0 | GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 10/26 | 26/26 | 10/17 |
| Kujo rg | 12/26 | 26/26 | 10/17 |
| kujo grep | 2/26 | 24/26 | 10/17 |

Wins use unrounded wall-time medians. GNU rgrep runs on 17 equivalent
workloads. Kujo rg gained `large-literal`, `large-regex`, `standard-input`, `tree-dense-four-threads` and lost
`common-prefixed-output`, `source-tree-file-list` against Blood relative to the prior build on this
runner. The goal to exceed 18 wins remains open.

Fixed-string count, regex count, and stdin all reduced wall time by
roughly 10% and gained a win against Blood. Repo match output moved from
5.123 to 4.961 ms, with total CPU time down from 10.080 to 9.375 ms.
Blood's 4.466 ms still leads that workload. Repo matching filenames
remains close to its prior Kujo median at 3.525 ms. Blood took 3.073 ms.

## Intermediate qualification runs

Each row compares its candidate and baseline on one runner. The runner
and its storage conditions vary between rows.

| Candidate | Runner CPU | Prior wins against Blood | Candidate wins against Blood |
| --- | --- | ---: | ---: |
| [Sparse scan, ignore, and output](https://github.com/kujolang/kujo/actions/runs/49187875947) | INTEL(R) XEON(R) PLATINUM 8573C | 14/26 | 14/26 |
| [Refined sparse scan and output](https://github.com/kujolang/kujo/actions/runs/49188113335) | AMD EPYC 7763 64-Core Processor | 10/26 | 10/26 |
| [Fused literal counts](https://github.com/kujolang/kujo/actions/runs/49190118560) | AMD EPYC 7763 64-Core Processor | 12/26 | 12/26 |

## Changes

- Exact-literal selection jumps directly to a matched line after skipping
  at least 256 bytes of complete unmatched lines. Close matches keep the
  line loop. The existing scanner retains partial records, binary probing,
  match limits, byte offsets, and line numbers.
- Large fixed-string and record-local regex count blocks can check for
  NUL and one required uppercase byte in the same scan. A negative result rules out only
  complete records within that block. The scanner still reconstructs
  boundary-spanning records and keeps the established file read sizes.
- Scoped ancestor ignore setup prunes infallible fixed-extension globs
  whose single star in the first component cannot match the search root.
  Candidate matching stops at the end of the absolute rule chain.
- Numbered or offset output redirected to a Unix regular file writes
  through the existing bulk buffer directly to the descriptor. Pipes,
  terminals, and explicitly line-buffered output use standard stdout.
- Compressed search checks native helper eligibility on the first suitable
  input of each codec. The result is shared across workers. Fallback on
  malformed input, unsupported limits, and custom helpers is preserved.

The pinned oracle and Kujo both reported malformed ancestor patterns
under `--no-ignore-parent`. Skipping ancestor rule loading under that
flag would change diagnostics even when the resulting file set is equal.

The hardening pass focused on scan loops, ignore rules, and stdout and
codec overhead. Compiler, packaging, agent infrastructure, and public
API changes were outside this round.

## Wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.335 | 1.346 | 2.603 | 1.390 | 2.472 | 0.947 |
| large-literal | 3.719 | 3.315 | 4.722 | 3.373 | 5.120 | 5.439 |
| large-no-match | 3.442 | 3.445 | 4.861 | 3.532 | 4.888 | 7.437 |
| large-literals | 3.520 | 3.499 | 4.964 | 3.775 | 5.956 | 8.992 |
| large-regex | 4.094 | 3.705 | 5.216 | 3.925 | 5.250 | 2.949 |
| common-count-lines | 6.986 | 6.790 | 8.566 | 8.084 | 21.548 | 11.203 |
| common-output | 31.713 | 33.261 | 32.103 | 31.158 | 49.943 | 43.500 |
| common-prefixed-output | 57.646 | 89.748 | 76.321 | 73.203 | 128.587 | 96.016 |
| standard-input | 4.069 | 3.663 | 5.245 | 4.057 | 5.280 | 5.767 |
| tree-one-thread | 3.802 | 3.748 | 5.289 | 3.122 | 6.612 | 2.715 |
| tree-four-threads | 3.171 | 3.118 | 4.704 | 2.711 | 6.771 | — |
| tree-sparse-one-thread | 11.691 | 11.740 | 13.301 | 10.260 | 13.462 | 10.397 |
| tree-sparse-four-threads | 5.581 | 5.524 | 6.983 | 5.296 | 8.340 | — |
| tree-sparse-line-count | 5.714 | 5.735 | 7.226 | 5.495 | 9.280 | — |
| tree-sparse-file-list | 2.588 | 2.549 | 3.924 | 2.672 | 4.586 | — |
| tree-dense-one-thread | 27.021 | 26.830 | 28.994 | 26.259 | 40.718 | 39.663 |
| tree-dense-four-threads | 42.583 | 26.245 | 26.836 | 26.746 | 47.277 | — |
| repo-fn-output | 5.123 | 4.961 | 6.495 | 4.466 | 12.327 | 13.618 |
| repo-fn-file-list | 3.557 | 3.525 | 5.037 | 3.073 | 11.424 | 3.017 |
| repo-fn-line-count | 3.825 | 3.750 | 5.319 | 3.629 | 11.666 | — |
| kujo-source-tree | 4.809 | 4.804 | 6.400 | 4.279 | 10.059 | — |
| tree-compressed-gzip | 3.990 | 3.868 | 5.488 | 4.005 | 20.870 | — |
| tree-compressed-zstd | 3.241 | 3.261 | 4.816 | 2.717 | 29.510 | — |
| fixed-pattern-file-1000 | 1.912 | 1.980 | 3.376 | 5.751 | 9.017 | 1.899 |
| fixed-pattern-file-10000 | 5.732 | 5.696 | 7.110 | 16.224 | 24.958 | 9.826 |
| source-tree-file-list | 3.648 | 3.671 | 5.177 | 3.648 | 4.690 | 3.496 |

## Repository controls in milliseconds

These extra diagnostics run separately after the timed suite.
[Raw controls and syscall counts](evidence/sparse-records-and-output-sinks-profile.json)

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| filenames | 3.757 | 3.442 | 2.965 |
| filenames-single | 3.887 | 4.117 | 3.372 |
| filenames-no-ignore | 2.457 | 2.563 | 2.696 |
| filenames-no-parent | 3.614 | 3.695 | 2.887 |
| output | 4.598 | 4.428 | 4.002 |
| output-single | 6.122 | 5.678 | 4.873 |
| output-no-ignore | 3.671 | 3.480 | 3.827 |
| output-no-parent | 4.817 | 4.497 | 3.877 |
| output-prefixed | 5.015 | 4.676 | 4.153 |
| startup | 1.338 | 1.361 | 1.416 |
| standard-input | 4.364 | 3.637 | 4.018 |

## Dense stdout control

After the official suite, the same runner checked an identical digest
over 33,488,904 bytes of prefixed output for all three
binaries. It then measured regular-file, tmpfs, and discard sinks where
available. The 26 official scores use the original regular-file sink.
Both this control and the main suite's common prefixed-output case
force one thread. The control uses two warmups and nine interleaved
repetitions per sink.
[Raw stdout controls](evidence/sparse-records-and-output-sinks-stdout.json)

The official prefixed-output median moved from 57.646 to 89.748 ms
while total CPU time changed from 54.970 to 55.288 ms. The separate
control cut current Kujo's median from 84.354 ms on the regular
file to 35.845 ms on tmpfs for the same output. The sink accounts for
a large part of elapsed time in this workload. The official scores
continue to include that cost.

| Sink | Tool | Median wall (ms) | Median CPU (ms) |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 86.698 | 53.926 |
| regular | kujo-rg | 84.354 | 53.797 |
| regular | bgrep | 92.057 | 55.724 |
| tmpfs | prior-kujo-rg | 36.103 | 35.791 |
| tmpfs | kujo-rg | 35.845 | 35.507 |
| tmpfs | bgrep | 37.538 | 37.251 |
| discard | prior-kujo-rg | 16.775 | 16.555 |
| discard | kujo-rg | 16.578 | 16.388 |
| discard | bgrep | 18.396 | 18.205 |

## Isolated local controls in milliseconds

The scanner control verified equal record coordinates on the same input.
The sparse fixture placed 50 ordinary lines between hits. The dense
fixture put the match late in each line. Each fixture used 31 paired
samples after four warmups. The walker control verified identical paths
on Kujo's source tree and used 15 paired samples of 100 walks per variant.
The count-probe control compared separate and fused byte scans over
64 KiB blocks in memory. The fixtures span rare and common occurrences
of the required byte and use 31 paired samples. The controls exclude
CLI startup and disk output.
[Raw local controls](evidence/sparse-records-and-output-sinks-local.json)

| Workload | Prior | Current |
| --- | ---: | ---: |
| Scanner, sparse | 14.112 | 11.850 |
| Scanner, dense-long-prefix | 1.674 | 1.683 |
| Walker, VCS enabled | 2.551 | 2.461 |
| Walker, VCS disabled | 1.489 | 1.482 |
| Count probe, rare-anchor | 3.169 | 2.827 |
| Count probe, common-anchor | 2.630 | 2.600 |

## Optimized local CLI controls in milliseconds

The same optimized search entry point and its prior build ran as
standalone scoped binaries on Intel macOS. The test verified equivalent
output against pinned ripgrep, including the repository record multiset,
and used 15 interleaved samples after two warmups with a regular-file
stdout sink. [Raw scoped CLI timings](evidence/sparse-records-and-output-sinks-local-cli.json)

| Workload | Prior Kujo rg | Kujo rg | ripgrep |
| --- | ---: | ---: | ---: |
| large-literal | 19.627 | 17.482 | 22.657 |
| large-regex | 20.576 | 19.613 | 22.801 |
| standard-input | 19.875 | 19.076 | 23.215 |
| repo-fn-output | 29.697 | 28.935 | 57.202 |
| repo-fn-file-list | 20.565 | 20.408 | 45.499 |
| repo-fn-line-count | 20.374 | 20.217 | 46.784 |
| common-prefixed-output | 246.839 | 231.209 | 787.999 |

## Verification

| Runner | Differential passes | Capability skips | Job |
| --- | ---: | ---: | --- |
| linux-arm64 | 233 | 0 | success |
| linux-x64 | 233 | 0 | success |
| macos-arm64 | 231 | 1 | success |
| macos-x64 | 231 | 1 | success |
| windows-x64 | 227 | 3 | success |

The vendored ignore suite passed 219 tests. The scoped search suite passed 61 tests. The shared standalone entry point also passed 231 local pinned-ripgrep cases and 192 additional count comparisons across input, encoding, and binary boundaries. Independent review checked
ignore precedence, sparse record selection, regular stdout, and lazy
codec selection. Shipcheck passed 16/16.
The [benchmark harness](../../scripts/native_search_verify.py) and the
qualification workflow reproduce the comparison. RunLedger receipt
`2026-12-14-gpt-6-qualify-sparse-record-scans-and-dense-output-controls-against-blood-001`.
