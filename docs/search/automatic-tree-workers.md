# Linux worker selection for match listings and compressed trees

[CI run 50286597277](https://github.com/kujolang/kujo/actions/runs/50286597277) compared
optimized `b1f38d3f99c192a7fe401e7479003e25d7837557` with `789292c1a7ea565e9be1d21a84f669e5df58e4d0` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 13/17 |
| Candidate Kujo rg | 26/26 | 26/26 | 13/17 |
| Prior kujo grep | 8/26 | 25/26 | 10/17 |
| Candidate kujo grep | 8/26 | 25/26 | 10/17 |

Kujo rg gained `repo-fn-file-list` and lost none against Blood
on this runner. Blood led or tied on none.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 139.279 | 141.643 | 146.694 |
| tree-four-threads | 0.968 | 0.964 | 1.049 |
| tree-dense-one-thread | 62.503 | 62.181 | 64.557 |
| tree-dense-four-threads | 62.778 | 63.105 | 64.721 |
| startup | 0.455 | 0.478 | 0.491 |
| large-literal | 1.816 | 1.802 | 1.932 |
| large-no-match | 1.658 | 1.693 | 2.010 |
| large-regex | 2.125 | 2.162 | 2.396 |
| common-count-lines | 2.117 | 2.149 | 5.459 |
| repo-fn-output | 3.466 | 3.518 | 3.625 |
| repo-fn-file-list | 1.201 | 1.173 | 1.195 |
| tree-compressed-gzip | 1.278 | 1.271 | 1.864 |
| tree-compressed-zstd | 1.098 | 1.087 | 1.142 |
| tree-sparse-one-thread | 2.283 | 2.300 | 2.573 |

## Implementation and scope

The [prior build](serial-file-blocks.md) is the paired baseline.
The original worker scaling controls showed that three workers often
finished short listings and compressed trees faster than four. The new
Linux policy uses one fewer worker for automatic parallel searches with
at least four available workers when searching compressed files or
listing paths by match status. The caller participates. The default
count remains subject to Kujo's existing 12-worker limit before adjustment.

Explicit positive thread counts, small pools, plain --files, sorted
searches and non-Linux worker selection are unchanged. Repository listing
here is -Fl, so the engine still searches file contents. No matcher, filter,
decompression limits, file validation, EOF checks or scoring rules changed.
Large CPU-bound trees on higher core counts were not timed. Losing one
worker may reduce throughput there. Explicit -j controls remain available.

### Thread creation in separate Linux replays

Counts include clone and clone3 calls. Timing samples do not run under strace.

| Scenario | Prior Kujo rg | Candidate Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| repo-fn-file-list | 3 | 2 | 3 |
| tree-compressed-zstd | 3 | 2 | 0 |
| tree-compressed-gzip | 3 | 2 | 0 |
| tree-four-threads | 3 | 3 | 3 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 57.340 | 6.121 |
| regular | kujo-rg | 57.490 | 6.131 |
| regular | bgrep | 59.962 | 8.548 |
| tmpfs | prior-kujo-rg | 3.794 | 3.764 |
| tmpfs | kujo-rg | 3.865 | 3.808 |
| tmpfs | bgrep | 6.322 | 6.272 |
| discard | prior-kujo-rg | 1.626 | 1.590 |
| discard | kujo-rg | 1.613 | 1.584 |
| discard | bgrep | 3.628 | 3.591 |

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Kujo rg beat Blood in all 26 cases in all three passes here. The previous
build won 25, 26 and 26. Geometric mean savings against Blood were 18.92%,
20.17% and 19.12%. Compared with prior Kujo across the full suite, the
candidate took 0.45%, 0.71% and 0.85% longer. The two large pattern files
and common line counting reached 50% savings on all three passes here.

The [repeat on a second runner](automatic-tree-workers-repeat.md) scored
25, 24 and 24. Across both runners 23 workloads won every pass. Only
the two large pattern files consistently saved at least half the time.
The main effect was reduced CPU use. Repository match listing saved
8.22–13.97% CPU and Zstd saved 12.73–14.73% CPU versus prior Kujo
across the six passes. Both beat Blood six times. Zstd elapsed time
against prior Kujo was mixed. These measurements do not establish
a suite-wide speedup or guaranteed wins on other machines.

### CPU and elapsed time on the scored workloads

CPU is the median of user plus system time per sample. Elapsed time includes waiting. Times are milliseconds.

| Workload | Pass | CPU prior | CPU now | CPU saved | Elapsed prior | Elapsed now | Elapsed saved |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 1 | 1.740 | 1.500 | 13.79% | 1.201 | 1.173 | 2.34% |
| repo-fn-file-list | 2 | 1.786 | 1.569 | 12.15% | 1.237 | 1.237 | 0.02% |
| repo-fn-file-list | 3 | 1.765 | 1.561 | 11.56% | 1.235 | 1.223 | 0.99% |
| tree-compressed-zstd | 1 | 1.645 | 1.424 | 13.43% | 1.098 | 1.087 | 0.99% |
| tree-compressed-zstd | 2 | 1.726 | 1.501 | 13.04% | 1.137 | 1.164 | -2.29% |
| tree-compressed-zstd | 3 | 1.681 | 1.467 | 12.73% | 1.116 | 1.094 | 1.99% |
| tree-compressed-gzip | 1 | 2.311 | 1.925 | 16.70% | 1.278 | 1.271 | 0.54% |
| tree-compressed-gzip | 2 | 2.332 | 1.933 | 17.11% | 1.250 | 1.228 | 1.82% |
| tree-compressed-gzip | 3 | 2.372 | 1.965 | 17.16% | 1.268 | 1.264 | 0.33% |

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.478 | 0.491 | 2.51% | 3.83% | 2.36% | 2.51% |
| large-literal | 1.802 | 1.932 | 6.70% | 2.14% | 4.67% | 4.67% |
| large-no-match | 1.693 | 2.010 | 15.78% | 14.96% | 13.27% | 14.96% |
| large-literals | 2.069 | 2.248 | 7.98% | 9.01% | 6.64% | 7.98% |
| large-regex | 2.162 | 2.396 | 9.74% | 8.50% | 8.88% | 8.88% |
| common-count-lines | 2.149 | 5.459 | 60.63% | 66.41% | 61.28% | 61.28% |
| common-output | 69.351 | 73.330 | 5.43% | 5.45% | 5.69% | 5.45% |
| common-prefixed-output | 141.643 | 146.694 | 3.44% | 2.90% | 3.77% | 3.44% |
| standard-input | 1.839 | 2.138 | 13.98% | 14.26% | 15.66% | 14.26% |
| tree-one-thread | 1.000 | 1.081 | 7.45% | 5.72% | 7.25% | 7.25% |
| tree-four-threads | 0.964 | 1.049 | 8.15% | 8.68% | 6.45% | 8.15% |
| tree-sparse-one-thread | 2.300 | 2.573 | 10.62% | 11.76% | 11.13% | 11.13% |
| tree-sparse-four-threads | 1.488 | 1.667 | 10.74% | 11.15% | 10.61% | 10.74% |
| tree-sparse-line-count | 1.514 | 1.652 | 8.33% | 12.16% | 11.45% | 11.45% |
| tree-sparse-file-list | 1.030 | 1.075 | 4.16% | 5.76% | 2.06% | 4.16% |
| tree-dense-one-thread | 62.181 | 64.557 | 3.68% | 4.04% | 4.11% | 4.04% |
| tree-dense-four-threads | 63.105 | 64.721 | 2.50% | 1.69% | 2.10% | 2.10% |
| repo-fn-output | 3.518 | 3.625 | 2.97% | 6.11% | 3.85% | 3.85% |
| repo-fn-file-list | 1.173 | 1.195 | 1.90% | 6.03% | 2.05% | 2.05% |
| repo-fn-line-count | 1.332 | 1.464 | 9.05% | 11.21% | 10.01% | 10.01% |
| kujo-source-tree | 1.382 | 1.425 | 3.06% | 7.38% | 6.10% | 6.10% |
| tree-compressed-gzip | 1.271 | 1.864 | 31.81% | 35.12% | 32.72% | 32.72% |
| tree-compressed-zstd | 1.087 | 1.142 | 4.79% | 6.87% | 9.44% | 6.87% |
| fixed-pattern-file-1000 | 0.722 | 2.109 | 65.78% | 66.94% | 66.61% | 66.61% |
| fixed-pattern-file-10000 | 1.441 | 6.203 | 76.77% | 76.26% | 76.04% | 76.26% |
| source-tree-file-list | 1.174 | 1.308 | 10.19% | 10.50% | 9.47% | 10.19% |

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-four-threads. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 72 / 5 | 72 / 5 | 4 / 70 |
| tree-four-threads | 4 / 201 | 4 / 201 | 4 / 198 |
| tree-dense-one-thread | 124 / 7 | 124 / 7 | 4 / 50 |
| tree-dense-four-threads | 124 / 7 | 124 / 7 | 4 / 50 |
| large-literal | 72 / 5 | 72 / 5 | 4 / 70 |
| large-no-match | 72 / 5 | 72 / 5 | 4 / 70 |
| large-regex | 72 / 11 | 72 / 11 | 4 / 70 |
| repo-fn-output | 391 / 18 | 391 / 18 | 4 / 205 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-gzip | 84 / 13 | 84 / 13 | 4 / 122 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |
| tree-sparse-one-thread | 4 / 2533 | 4 / 2533 | 4 / 2530 |

| Build | Repository payload | EOF | End seeks |
| --- | ---: | ---: | ---: |
| kujo-rg | 225 | 162 | 0 |
| bgrep | 194 | 4 | 0 |

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.



| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.478 | 0.491 | 2.51% | 1.03× | -5.11% | 0.933–1.182 |
| large-literal | 1.802 | 1.932 | 6.70% | 1.07× | 0.75% | 0.947–1.032 |
| large-no-match | 1.693 | 2.010 | 15.78% | 1.19× | -2.09% | 0.993–1.061 |
| large-literals | 2.069 | 2.248 | 7.98% | 1.09× | -0.12% | 0.947–1.105 |
| large-regex | 2.162 | 2.396 | 9.74% | 1.11× | -1.76% | 0.991–1.033 |
| common-count-lines | 2.149 | 5.459 | 60.63% | 2.54× | -1.52% | 0.995–1.044 |
| common-output | 69.351 | 73.330 | 5.43% | 1.06× | -0.29% | 0.986–1.019 |
| common-prefixed-output | 141.643 | 146.694 | 3.44% | 1.04× | -1.70% | 0.977–1.038 |
| standard-input | 1.839 | 2.138 | 13.98% | 1.16× | 1.90% | 0.845–1.221 |
| tree-one-thread | 1.000 | 1.081 | 7.45% | 1.08× | -0.18% | 0.971–1.031 |
| tree-four-threads | 0.964 | 1.049 | 8.15% | 1.09× | 0.49% | 0.962–1.022 |
| tree-sparse-one-thread | 2.300 | 2.573 | 10.62% | 1.12× | -0.74% | 0.991–1.027 |
| tree-sparse-four-threads | 1.488 | 1.667 | 10.74% | 1.12× | -1.97% | 0.977–1.064 |
| tree-sparse-line-count | 1.514 | 1.652 | 8.33% | 1.09× | -4.69% | 1.007–1.060 |
| tree-sparse-file-list | 1.030 | 1.075 | 4.16% | 1.04× | 0.13% | 0.968–1.028 |
| tree-dense-one-thread | 62.181 | 64.557 | 3.68% | 1.04× | 0.52% | 0.987–1.011 |
| tree-dense-four-threads | 63.105 | 64.721 | 2.50% | 1.03× | -0.52% | 0.998–1.010 |
| repo-fn-output | 3.518 | 3.625 | 2.97% | 1.03× | -1.48% | 0.968–1.031 |
| repo-fn-file-list | 1.173 | 1.195 | 1.90% | 1.02× | 2.34% | 0.941–0.997 |
| repo-fn-line-count | 1.332 | 1.464 | 9.05% | 1.10× | 1.40% | 0.963–1.036 |
| kujo-source-tree | 1.382 | 1.425 | 3.06% | 1.03× | -1.54% | 0.981–1.025 |
| tree-compressed-gzip | 1.271 | 1.864 | 31.81% | 1.47× | 0.54% | 0.917–1.057 |
| tree-compressed-zstd | 1.087 | 1.142 | 4.79% | 1.05× | 0.99% | 0.947–1.043 |
| fixed-pattern-file-1000 | 0.722 | 2.109 | 65.78% | 2.92× | 3.08% | 0.952–1.056 |
| fixed-pattern-file-10000 | 1.441 | 6.203 | 76.77% | 4.31× | 1.55% | 0.949–1.030 |
| source-tree-file-list | 1.174 | 1.308 | 10.19% | 1.11× | -2.09% | 1.002–1.048 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 1.202 | 1.166 | 1.227 | 0.943–1.012 |
| tree-four-threads | 0.975 | 0.952 | 1.053 | 0.948–1.004 |
| tree-one-thread | 1.016 | 0.947 | 1.010 | 0.898–0.952 |
| tree-sparse-one-thread | 2.735 | 2.317 | 2.625 | 0.811–0.868 |
| tree-sparse-four-threads | 1.625 | 1.481 | 1.703 | 0.879–0.958 |
| tree-sparse-line-count | 1.597 | 1.479 | 1.671 | 0.892–0.964 |
| kujo-source-tree | 1.464 | 1.385 | 1.482 | 0.925–0.981 |
| source-tree-file-list | 1.202 | 1.115 | 1.282 | 0.914–0.940 |
| tree-dense-four-threads | 63.041 | 63.127 | 64.865 | 0.998–1.009 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 129.622 | 13.406 |
| regular | kujo-rg | 129.836 | 13.179 |
| regular | bgrep | 135.684 | 19.395 |
| tmpfs | prior-kujo-rg | 8.580 | 8.507 |
| tmpfs | kujo-rg | 8.547 | 8.505 |
| tmpfs | bgrep | 14.655 | 14.574 |
| discard | prior-kujo-rg | 3.540 | 3.481 |
| discard | kujo-rg | 3.513 | 3.486 |
| discard | bgrep | 8.549 | 8.521 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.246 | 1.256 | 1.282 |
| large-no-match | 1.205 | 1.242 | 1.481 |
| large-regex | 1.560 | 1.548 | 1.738 |
| common-prefixed-output | 12.826 | 12.810 | 19.000 |
| tree-one-thread | 0.780 | 0.765 | 0.841 |
| tree-four-threads | 1.316 | 1.292 | 1.440 |
| tree-sparse-one-thread | 2.095 | 2.110 | 2.360 |
| tree-sparse-four-threads | 3.389 | 3.404 | 3.848 |
| tree-sparse-line-count | 3.425 | 3.435 | 3.916 |
| tree-dense-one-thread | 6.140 | 6.182 | 8.584 |
| tree-dense-four-threads | 10.761 | 10.850 | 9.519 |
| repo-fn-output | 2.981 | 2.940 | 3.046 |
| repo-fn-file-list | 1.708 | 1.479 | 1.681 |
| kujo-source-tree | 1.230 | 1.231 | 1.309 |
| tree-compressed-gzip | 2.338 | 1.925 | 1.700 |
| tree-compressed-zstd | 1.625 | 1.392 | 0.958 |
| source-tree-file-list | 1.015 | 1.023 | 1.168 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.455 | 0.478 | 0.913 | 0.924 | 0.491 | 1.028 | 0.327 |
| large-literal | 1.816 | 1.802 | 2.703 | 2.669 | 1.932 | 2.762 | 3.559 |
| large-no-match | 1.658 | 1.693 | 2.504 | 2.482 | 2.010 | 2.594 | 4.902 |
| large-literals | 2.066 | 2.069 | 3.019 | 2.992 | 2.248 | 3.458 | 4.869 |
| large-regex | 2.125 | 2.162 | 3.081 | 3.080 | 2.396 | 2.911 | 1.820 |
| common-count-lines | 2.117 | 2.149 | 2.944 | 2.970 | 5.459 | 10.982 | 6.376 |
| common-output | 69.150 | 69.351 | 70.171 | 70.305 | 73.330 | 83.198 | 77.318 |
| common-prefixed-output | 139.279 | 141.643 | 138.587 | 143.911 | 146.694 | 166.917 | 160.859 |
| standard-input | 1.874 | 1.839 | 2.672 | 2.704 | 2.138 | 2.928 | 3.445 |
| tree-one-thread | 0.999 | 1.000 | 1.480 | 1.442 | 1.081 | 2.015 | 0.913 |
| tree-four-threads | 0.968 | 0.964 | 1.404 | 1.442 | 1.049 | 2.526 | — |
| tree-sparse-one-thread | 2.283 | 2.300 | 2.708 | 2.740 | 2.573 | 3.256 | 2.324 |
| tree-sparse-four-threads | 1.459 | 1.488 | 1.905 | 1.912 | 1.667 | 3.347 | — |
| tree-sparse-line-count | 1.446 | 1.514 | 1.920 | 1.929 | 1.652 | 4.266 | — |
| tree-sparse-file-list | 1.031 | 1.030 | 1.428 | 1.485 | 1.075 | 2.635 | — |
| tree-dense-one-thread | 62.503 | 62.181 | 62.944 | 63.003 | 64.557 | 72.134 | 70.151 |
| tree-dense-four-threads | 62.778 | 63.105 | 64.058 | 64.085 | 64.721 | 66.553 | — |
| repo-fn-output | 3.466 | 3.518 | 4.080 | 4.116 | 3.625 | 8.034 | 10.265 |
| repo-fn-file-list | 1.201 | 1.173 | 1.707 | 1.686 | 1.195 | 5.820 | 1.128 |
| repo-fn-line-count | 1.351 | 1.332 | 1.882 | 1.852 | 1.464 | 6.021 | — |
| kujo-source-tree | 1.361 | 1.382 | 1.775 | 1.821 | 1.425 | 4.229 | — |
| tree-compressed-gzip | 1.278 | 1.271 | 1.705 | 1.732 | 1.864 | 8.487 | — |
| tree-compressed-zstd | 1.098 | 1.087 | 1.705 | 1.652 | 1.142 | 10.604 | — |
| fixed-pattern-file-1000 | 0.745 | 0.722 | 1.157 | 1.122 | 2.109 | 3.821 | 0.830 |
| fixed-pattern-file-10000 | 1.463 | 1.441 | 1.972 | 1.951 | 6.203 | 10.700 | 4.218 |
| source-tree-file-list | 1.150 | 1.174 | 1.587 | 1.543 | 1.308 | 1.663 | 1.349 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

The local macOS x64 harness passed 96 tests, including automatic
selection, small pools and explicit counts. The Linux workflow exercised
the Linux policy. The local harness uses Rust 1.96 with static PCRE2,
locked offline dependencies and checkout search modules. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-18-gpt-6-reduce-automatic-worker-overhead-for-match-listing-and-compressed-search-001`.

- [Raw standard CI benchmark](evidence/automatic-tree-workers-linux.json)
- [Raw controls and traces](evidence/automatic-tree-workers-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
