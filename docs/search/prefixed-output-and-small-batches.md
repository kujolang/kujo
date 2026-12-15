# Prefixed output and small parallel batches

[CI run 49587339206](https://github.com/kujolang/kujo/actions/runs/49587339206) compared
optimized `9210539ecd13e2f3af37dd56e3171fb3f1e2d49d` with `144e0554a7b02a94a2b27485401f8be982c7d30c` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 17/26 | 26/26 | 10/17 |
| New Kujo rg | 16/26 | 25/26 | 9/17 |
| Prior kujo grep | 5/26 | 23/26 | 10/17 |
| New kujo grep | 6/26 | 23/26 | 10/17 |

Kujo rg gained `tree-dense-four-threads` and lost `common-prefixed-output`, `tree-dense-one-thread` against Blood
on this runner. Blood led or tied on `large-literal`, `common-prefixed-output`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `tree-dense-one-thread`, `repo-fn-file-list`, `kujo-source-tree`, `source-tree-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 58.298 | 91.544 | 67.540 |
| repo-fn-output | 4.326 | 4.360 | 4.490 |
| repo-fn-file-list | 3.079 | 3.090 | 3.024 |
| source-tree-file-list | 3.634 | 3.631 | 3.552 |
| tree-sparse-one-thread | 11.935 | 11.792 | 10.612 |
| tree-sparse-four-threads | 5.636 | 5.584 | 5.450 |
| tree-dense-four-threads | 41.536 | 25.412 | 27.371 |
| kujo-source-tree | 4.199 | 4.207 | 4.158 |

## What changed the prior score

The source that scored 21/26 on an Intel Xeon 8370C runner scored
18/26 when it was rebuilt as the baseline on an AMD EPYC 7763 runner.
The intervening commit added evidence files only. The
[previous qualification](fused-dense-output-spool.md) then fell from
18 to 16 wins within that AMD run. Dense serial and parallel output gained.
Large-literal count, common prefixed output, repository match output,
and the filtered source-tree count lost. The prefixed benchmark took
the serial stdout path in both revisions. Its wall median fell into a
different cluster, and the replay below showed almost identical
discard timings and regular-file CPU. The repository match-output and
filename gaps were 0.011 ms and 0.057 ms. An additional relative-path
replay placed Kujo match output within 0.009 ms of Blood and moved
filename listing ahead by 0.031 ms. Those runs do not establish a
large regression in the matcher or walker.

| Previous output sink | Tool | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 61.948 | 50.650 |
| regular | kujo-rg | 92.156 | 50.987 |
| regular | bgrep | 93.585 | 53.590 |
| tmpfs | prior-kujo-rg | 33.883 | 33.618 |
| tmpfs | kujo-rg | 34.080 | 33.834 |
| tmpfs | bgrep | 37.178 | 36.960 |
| discard | prior-kujo-rg | 14.612 | 14.454 |
| discard | kujo-rg | 14.567 | 14.438 |
| discard | bgrep | 17.943 | 17.812 |

## Implementation

The plain record formatter reserves the path, delimiter, and decimal
prefix together. Consecutive numbered output compares against the
next line number and keeps the existing carry handling. A worker can
reuse its first small file allocation as the output batch. Larger
allocations stay with the file spool so the transfer stays within
the small-batch budget. Other files append to the same batch in
their original order. Directory selection, binary handling, BOM
decoding, opened-descriptor validation, and true EOF reads retain the
existing paths. The existing rollover contract covers record order
and file output when spooling crosses its in-memory threshold.

Two local prototypes were compared on a pinned snapshot of the real
repository and the same prefixed input as CI. Preparing the scanner
per search did not consistently improve ordinary repository output.
A 1 MiB regular output buffer did not consistently improve the
prefixed workload over the existing 256 KiB buffer. The evidence
contains these experiments separately from the qualified source.
A custom regular-file writer prototype did not produce measurements
after the local VM remounted its filesystem read-only.

The full prefixed-output case lost to Blood at 91.544 versus 67.540 ms.
A separate replay on the same runner reversed the wall ranking on the
regular-file, tmpfs, and discard sinks. In that replay, Kujo's discard
CPU fell from 14.539 to 14.157 ms, and regular-file CPU was within
0.186 ms of the baseline. Those results support less formatting work
and continued sensitivity to the regular-file timing distribution.

The real repository's match output beat Blood by 0.130 ms. Kujo itself
moved from 4.326 to 4.360 ms, so this win does not establish an improvement
from the patch. Its matching-file list still trailed by 0.066 ms.
The serial trace shows 161 true EOF probes versus Blood's four.
Parallel dense output won at 25.412 versus 27.371 ms, with CPU
moving from 34.181 to 33.877 ms in the targeted regular-file replay.
The same-runner standalone score fell from 17 to 16 wins. The 26/26
target remains open.

## CPU and read controls

| Current prefixed output sink | Tool | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 84.571 | 51.952 |
| regular | kujo-rg | 87.328 | 51.766 |
| regular | bgrep | 95.797 | 55.607 |
| tmpfs | prior-kujo-rg | 34.530 | 34.231 |
| tmpfs | kujo-rg | 34.287 | 34.035 |
| tmpfs | bgrep | 38.017 | 37.789 |
| discard | prior-kujo-rg | 14.703 | 14.539 |
| discard | kujo-rg | 14.297 | 14.157 |
| discard | bgrep | 18.235 | 18.061 |

Paired bootstrap wall ratios use 10,000 resamples of the 11 timing
rounds. Ratios compare new to prior Kujo rg on this runner.

| Workload | Ratio interval |
| --- | ---: |
| common-prefixed-output | 0.986–1.702 |
| repo-fn-output | 0.975–1.053 |
| repo-fn-file-list | 0.964–1.019 |

Serial repository match output used the same records in the
traced readers. Kujo still probes for a real EOF.

| Tool | Payload reads | EOF reads | End seeks |
| --- | ---: | ---: | ---: |
| kujo-rg | 222 | 161 | 0 |
| bgrep | 192 | 4 | 0 |

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.649 | 3.646 | 3.753 |
| common-prefixed-output | 51.289 | 50.739 | 55.101 |
| tree-one-thread | 3.016 | 3.013 | 2.839 |
| tree-sparse-one-thread | 11.757 | 11.742 | 10.653 |
| tree-sparse-four-threads | 16.272 | 16.330 | 14.994 |
| tree-sparse-line-count | 16.569 | 16.521 | 15.087 |
| tree-dense-one-thread | 23.225 | 23.069 | 24.667 |
| tree-dense-four-threads | 34.181 | 33.877 | 24.883 |
| repo-fn-output | 8.605 | 8.597 | 8.191 |
| repo-fn-file-list | 5.208 | 5.211 | 4.956 |
| kujo-source-tree | 3.915 | 3.880 | 3.814 |
| source-tree-file-list | 3.382 | 3.390 | 3.319 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.479 | 1.529 | 3.074 | 3.064 | 1.570 | 2.877 | 1.037 |
| large-literal | 4.623 | 4.524 | 6.232 | 6.206 | 4.396 | 6.241 | 6.480 |
| large-no-match | 4.728 | 4.697 | 6.150 | 6.260 | 4.938 | 6.480 | 8.956 |
| large-literals | 5.016 | 5.118 | 6.847 | 6.973 | 5.216 | 7.491 | 10.550 |
| large-regex | 5.397 | 5.502 | 7.400 | 7.395 | 5.553 | 7.257 | 4.592 |
| common-count-lines | 7.660 | 7.551 | 9.265 | 9.216 | 9.628 | 22.802 | 12.624 |
| common-output | 29.629 | 30.549 | 32.824 | 31.768 | 32.929 | 51.562 | 44.579 |
| common-prefixed-output | 58.298 | 91.544 | 92.964 | 57.838 | 67.540 | 132.376 | 93.206 |
| standard-input | 4.047 | 3.765 | 5.492 | 5.458 | 4.216 | 5.614 | 5.955 |
| tree-one-thread | 3.207 | 3.247 | 4.645 | 4.732 | 3.028 | 6.356 | 2.625 |
| tree-four-threads | 2.667 | 2.667 | 4.158 | 4.112 | 2.756 | 6.468 | — |
| tree-sparse-one-thread | 11.935 | 11.792 | 13.447 | 13.458 | 10.612 | 13.824 | 10.772 |
| tree-sparse-four-threads | 5.636 | 5.584 | 7.139 | 7.093 | 5.450 | 9.306 | — |
| tree-sparse-line-count | 5.673 | 5.629 | 7.172 | 7.198 | 5.453 | 9.137 | — |
| tree-sparse-file-list | 2.553 | 2.567 | 3.943 | 3.944 | 2.683 | 4.638 | — |
| tree-dense-one-thread | 24.965 | 43.266 | 27.927 | 26.684 | 28.792 | 40.221 | 40.675 |
| tree-dense-four-threads | 41.536 | 25.412 | 38.703 | 37.886 | 27.371 | 42.199 | — |
| repo-fn-output | 4.326 | 4.360 | 5.950 | 5.844 | 4.490 | 12.358 | 13.564 |
| repo-fn-file-list | 3.079 | 3.090 | 4.582 | 4.537 | 3.024 | 11.538 | 3.021 |
| repo-fn-line-count | 3.342 | 3.378 | 4.857 | 4.820 | 3.791 | 11.736 | — |
| kujo-source-tree | 4.199 | 4.207 | 5.734 | 5.707 | 4.158 | 9.950 | — |
| tree-compressed-gzip | 3.333 | 3.321 | 4.939 | 4.761 | 3.915 | 19.937 | — |
| tree-compressed-zstd | 2.592 | 2.664 | 4.122 | 4.073 | 2.689 | 29.324 | — |
| fixed-pattern-file-1000 | 1.961 | 1.927 | 3.413 | 3.380 | 5.767 | 8.928 | 1.921 |
| fixed-pattern-file-10000 | 5.813 | 5.696 | 7.310 | 7.447 | 16.717 | 25.342 | 9.732 |
| source-tree-file-list | 3.634 | 3.631 | 5.067 | 5.148 | 3.552 | 4.610 | 3.482 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 236 | 0 | 0 | success |
| linux-x64 | 236 | 0 | 0 | success |
| macos-arm64 | — | — | — | cancelled |
| macos-x64 | 234 | 0 | 1 | success |
| windows-x64 | 230 | 0 | 3 | success |

The first macOS ARM64 job did not acquire a hosted runner. The current source has no verified macOS ARM64 result.

The extracted decimal-prefix unit test passed using the locked itoa
library. Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-15-gpt-6-qualify-prefixed-output-and-repository-search-against-blood-001`.

- [Raw standard CI benchmark](evidence/prefixed-output-and-small-batches-linux.json)
- [Raw controls and traces](evidence/prefixed-output-and-small-batches-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
