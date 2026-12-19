# Prefixed regular file output capacity

[CI run 50073364167](https://github.com/kujolang/kujo/actions/runs/50073364167) compared
optimized `10af74f1a84f04f5ede53bb11af8e8bce4a089f9` with `f01504a5dd9cd510b29c0f885bc588c0f4fc8a7c` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 12/17 |
| New Kujo rg | 26/26 | 26/26 | 13/17 |
| Prior kujo grep | 6/26 | 24/26 | 10/17 |
| New kujo grep | 4/26 | 24/26 | 10/17 |

Kujo rg gained `large-literals` and lost none against Blood
on this runner. Blood led or tied on none.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.147 | 2.036 | 2.186 |
| large-no-match | 1.995 | 1.845 | 2.088 |
| large-regex | 2.440 | 2.376 | 2.602 |
| common-count-lines | 2.489 | 2.415 | 5.944 |
| repo-fn-output | 2.245 | 2.098 | 2.310 |
| repo-fn-file-list | 1.462 | 1.440 | 1.490 |
| tree-compressed-zstd | 1.371 | 1.366 | 1.464 |
| tree-four-threads | 1.145 | 1.083 | 1.213 |

## Changes under test

## Scope and findings

The [previous qualification](repeated-search-qualification.md) lost
prefixed output and dense single-worker output. Both spend the majority
of traced time in writes. This P1 investigation covers CLI storage,
memory and error behavior. No changes to native APIs, agent workflows,
dependencies, permissions, thread counts, CLI arguments or benchmarks.
The only production change from the starting revision is the regular
file buffer for line numbers or byte offsets, reduced from 512 KiB to
256 KiB per invocation. This trades more writes for half the reserved
capacity. It does not promise an equivalent decrease in peak RSS.
Pipes and terminals retain their prior flush and broken-pipe behavior.

| Experiment | Decision |
| --- | --- |
| [Full output blocks and medium reads](numbered-output-blocks.md) | Rejected. Fewer reads failed to improve dense wall time. |
| [One MiB output](larger-numbered-buffer.md) | Rejected. Worse than the prior build on both targets. |
| [128 KiB output](compact-numbered-buffer.md) | Both targets won three times but prefixed timing was mixed against the prior build. |
| [Smaller reads](compact-input-windows.md) | Large literal won, prefixed output lost. |
| [Paired buffers](balanced-search-buffers.md) | Restored five-window reads after mixed results. |

Tests cover short writes and sink errors, UTF-8 BOMs, embedded NULs and
appends immediately below, at and above the 1 MiB read threshold.
The local macOS Rust 1.96 search harness uses cargo test --locked
--offline --bin kujo-round28-reference against the checkout modules.
The linked CI workflow runs the integrated matrix and benchmarks.
Timing varies across storage and CPU models. Use the paired baseline
to assess the change and avoid comparing absolute times across hosts.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Standalone Kujo rg won 26/26 against Blood and against the pinned
ripgrep in each suite on this EPYC 9V45. The prior build won 25, 26
and 24 against Blood. Geometric mean time savings against Blood were
19.75%, 19.67% and 20.02%. Three workloads saved at least 50% in all
three passes. The built-in command won 4, 7 and 7 against Blood.

Median savings across the three passes were 6.64% for prefixed output
and 6.79% for dense single-worker output. The latter won by only
0.89% in the primary pass. Both primary intervals against the prior
Kujo build include parity. The measurements show repeated wins on this
runner, without establishing that buffer size caused the wins or that
they generalize across machines. All prior experiments remain linked.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.470 | 0.518 | 9.26% | 9.46% | 5.60% | 9.26% |
| large-literal | 2.036 | 2.186 | 6.86% | 3.78% | 6.06% | 6.06% |
| large-no-match | 1.845 | 2.088 | 11.62% | 11.94% | 18.03% | 11.94% |
| large-literals | 2.571 | 2.892 | 11.08% | 9.29% | 8.58% | 9.29% |
| large-regex | 2.376 | 2.602 | 8.70% | 9.86% | 10.85% | 9.86% |
| common-count-lines | 2.415 | 5.944 | 59.37% | 54.61% | 54.70% | 54.70% |
| common-output | 65.460 | 66.118 | 1.00% | 2.96% | 4.90% | 2.96% |
| common-prefixed-output | 129.968 | 137.450 | 5.44% | 6.64% | 6.79% | 6.64% |
| standard-input | 2.066 | 2.476 | 16.54% | 15.21% | 15.51% | 15.51% |
| tree-one-thread | 1.158 | 1.285 | 9.85% | 12.38% | 9.49% | 9.85% |
| tree-four-threads | 1.083 | 1.213 | 10.71% | 10.55% | 9.97% | 10.55% |
| tree-sparse-one-thread | 2.464 | 2.903 | 15.11% | 12.40% | 12.58% | 12.58% |
| tree-sparse-four-threads | 1.573 | 1.821 | 13.61% | 11.18% | 14.84% | 13.61% |
| tree-sparse-line-count | 1.690 | 1.903 | 11.18% | 14.47% | 14.53% | 14.47% |
| tree-sparse-file-list | 1.163 | 1.231 | 5.53% | 7.98% | 9.71% | 7.98% |
| tree-dense-one-thread | 56.530 | 57.035 | 0.89% | 6.79% | 8.00% | 6.79% |
| tree-dense-four-threads | 57.826 | 59.816 | 3.33% | 3.86% | 2.79% | 3.33% |
| repo-fn-output | 2.098 | 2.310 | 9.18% | 6.75% | 9.73% | 9.18% |
| repo-fn-file-list | 1.440 | 1.490 | 3.33% | 2.55% | 4.03% | 3.33% |
| repo-fn-line-count | 1.600 | 1.799 | 11.05% | 9.46% | 9.99% | 9.99% |
| kujo-source-tree | 1.843 | 2.028 | 9.14% | 6.32% | 7.07% | 7.07% |
| tree-compressed-gzip | 1.783 | 2.397 | 25.60% | 26.92% | 31.74% | 26.92% |
| tree-compressed-zstd | 1.366 | 1.464 | 6.71% | 7.01% | 2.00% | 6.71% |
| fixed-pattern-file-1000 | 0.910 | 2.602 | 65.02% | 66.46% | 65.96% | 65.96% |
| fixed-pattern-file-10000 | 1.775 | 7.188 | 75.30% | 75.68% | 75.44% | 75.44% |
| source-tree-file-list | 1.509 | 1.789 | 15.65% | 16.22% | 11.94% | 15.65% |

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-four-threads. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| large-literal | 59 / 5 | 59 / 5 | 4 / 70 |
| large-no-match | 59 / 5 | 59 / 5 | 4 / 70 |
| large-regex | 59 / 11 | 59 / 11 | 4 / 70 |
| repo-fn-output | 390 / 17 | 390 / 18 | 4 / 205 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-zstd | 84 / 16 | 84 / 15 | 4 / 122 |
| tree-four-threads | 4 / 201 | 4 / 201 | 4 / 198 |

| Build | Repository payload | EOF | End seeks |
| --- | ---: | ---: | ---: |
| kujo-rg | 224 | 162 | 0 |
| bgrep | 194 | 4 | 0 |

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.



| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.470 | 0.518 | 9.26% | 1.10× | 4.58% | 0.931–1.048 |
| large-literal | 2.036 | 2.186 | 6.86% | 1.07× | 5.19% | 0.924–0.978 |
| large-no-match | 1.845 | 2.088 | 11.62% | 1.13× | 7.51% | 0.906–0.974 |
| large-literals | 2.571 | 2.892 | 11.08% | 1.12× | 12.49% | 0.564–1.057 |
| large-regex | 2.376 | 2.602 | 8.70% | 1.10× | 2.65% | 0.911–1.011 |
| common-count-lines | 2.415 | 5.944 | 59.37% | 2.46× | 2.97% | 0.937–1.027 |
| common-output | 65.460 | 66.118 | 1.00% | 1.01× | -0.36% | 0.973–1.070 |
| common-prefixed-output | 129.968 | 137.450 | 5.44% | 1.06× | -0.19% | 0.999–1.011 |
| standard-input | 2.066 | 2.476 | 16.54% | 1.20× | 2.76% | 0.947–1.034 |
| tree-one-thread | 1.158 | 1.285 | 9.85% | 1.11× | 1.27% | 0.948–1.087 |
| tree-four-threads | 1.083 | 1.213 | 10.71% | 1.12× | 5.39% | 0.877–1.008 |
| tree-sparse-one-thread | 2.464 | 2.903 | 15.11% | 1.18× | 3.74% | 0.948–1.009 |
| tree-sparse-four-threads | 1.573 | 1.821 | 13.61% | 1.16× | 2.91% | 0.960–1.029 |
| tree-sparse-line-count | 1.690 | 1.903 | 11.18% | 1.13× | 1.70% | 0.955–1.018 |
| tree-sparse-file-list | 1.163 | 1.231 | 5.53% | 1.06× | 0.80% | 0.978–1.032 |
| tree-dense-one-thread | 56.530 | 57.035 | 0.89% | 1.01× | -5.27% | 0.944–1.116 |
| tree-dense-four-threads | 57.826 | 59.816 | 3.33% | 1.03× | 1.16% | 0.927–1.052 |
| repo-fn-output | 2.098 | 2.310 | 9.18% | 1.10× | 6.52% | 0.886–1.004 |
| repo-fn-file-list | 1.440 | 1.490 | 3.33% | 1.03× | 1.51% | 0.949–1.034 |
| repo-fn-line-count | 1.600 | 1.799 | 11.05% | 1.12× | 3.68% | 0.938–0.989 |
| kujo-source-tree | 1.843 | 2.028 | 9.14% | 1.10× | 5.43% | 0.891–0.978 |
| tree-compressed-gzip | 1.783 | 2.397 | 25.60% | 1.34× | 2.35% | 0.878–1.088 |
| tree-compressed-zstd | 1.366 | 1.464 | 6.71% | 1.07× | 0.38% | 0.885–1.095 |
| fixed-pattern-file-1000 | 0.910 | 2.602 | 65.02% | 2.86× | 6.48% | 0.840–1.023 |
| fixed-pattern-file-10000 | 1.775 | 7.188 | 75.30% | 4.05× | -1.99% | 0.919–1.037 |
| source-tree-file-list | 1.509 | 1.789 | 15.65% | 1.19× | 5.50% | 0.898–1.010 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.149 | 1.044 | 1.172 | 0.881–0.966 |
| tree-sparse-one-thread | 2.948 | 2.479 | 2.902 | 0.820–0.858 |
| tree-sparse-four-threads | 1.689 | 1.541 | 1.772 | 0.885–0.940 |
| tree-sparse-line-count | 1.728 | 1.593 | 1.878 | 0.899–0.947 |
| kujo-source-tree | 1.649 | 1.655 | 1.776 | 0.887–1.093 |
| source-tree-file-list | 1.362 | 1.228 | 1.500 | 0.886–0.975 |
| tree-dense-four-threads | 56.715 | 57.690 | 59.741 | 0.956–1.089 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 119.715 | 17.300 |
| regular | kujo-rg | 119.728 | 17.120 |
| regular | bgrep | 126.446 | 22.233 |
| tmpfs | prior-kujo-rg | 10.663 | 10.595 |
| tmpfs | kujo-rg | 10.515 | 10.442 |
| tmpfs | bgrep | 15.812 | 15.761 |
| discard | prior-kujo-rg | 4.620 | 4.562 |
| discard | kujo-rg | 4.637 | 4.578 |
| discard | bgrep | 9.942 | 9.866 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.724 | 1.664 | 1.783 |
| large-no-match | 1.572 | 1.659 | 1.878 |
| large-regex | 2.160 | 2.100 | 2.309 |
| common-prefixed-output | 17.586 | 17.677 | 22.724 |
| tree-one-thread | 0.855 | 0.844 | 0.915 |
| tree-four-threads | 1.527 | 1.509 | 1.557 |
| tree-sparse-one-thread | 2.203 | 2.196 | 2.484 |
| tree-sparse-four-threads | 3.572 | 3.518 | 4.012 |
| tree-sparse-line-count | 3.789 | 3.902 | 4.255 |
| tree-dense-one-thread | 7.421 | 7.175 | 9.425 |
| tree-dense-four-threads | 11.438 | 11.331 | 9.753 |
| repo-fn-output | 3.186 | 3.149 | 3.173 |
| repo-fn-file-list | 1.830 | 1.832 | 1.767 |
| kujo-source-tree | 1.310 | 1.295 | 1.390 |
| tree-compressed-zstd | 1.614 | 1.622 | 0.971 |
| source-tree-file-list | 1.041 | 1.044 | 1.190 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.493 | 0.470 | 0.947 | 0.981 | 0.518 | 1.077 | 0.355 |
| large-literal | 2.147 | 2.036 | 2.926 | 2.975 | 2.186 | 2.983 | 3.892 |
| large-no-match | 1.995 | 1.845 | 2.648 | 2.774 | 2.088 | 2.842 | 5.357 |
| large-literals | 2.938 | 2.571 | 3.567 | 3.414 | 2.892 | 3.855 | 5.481 |
| large-regex | 2.440 | 2.376 | 3.291 | 3.420 | 2.602 | 3.215 | 2.065 |
| common-count-lines | 2.489 | 2.415 | 3.329 | 3.312 | 5.944 | 11.846 | 6.956 |
| common-output | 65.225 | 65.460 | 64.908 | 66.403 | 66.118 | 78.791 | 72.663 |
| common-prefixed-output | 129.722 | 129.968 | 129.915 | 129.995 | 137.450 | 159.519 | 149.831 |
| standard-input | 2.125 | 2.066 | 3.006 | 3.010 | 2.476 | 3.423 | 3.907 |
| tree-one-thread | 1.173 | 1.158 | 1.865 | 1.858 | 1.285 | 2.467 | 1.017 |
| tree-four-threads | 1.145 | 1.083 | 1.744 | 1.705 | 1.213 | 2.716 | — |
| tree-sparse-one-thread | 2.560 | 2.464 | 3.229 | 3.243 | 2.903 | 3.718 | 2.517 |
| tree-sparse-four-threads | 1.620 | 1.573 | 2.233 | 2.253 | 1.821 | 4.213 | — |
| tree-sparse-line-count | 1.719 | 1.690 | 2.397 | 2.402 | 1.903 | 3.919 | — |
| tree-sparse-file-list | 1.173 | 1.163 | 1.824 | 1.809 | 1.231 | 2.806 | — |
| tree-dense-one-thread | 53.701 | 56.530 | 57.486 | 58.444 | 57.035 | 66.502 | 66.961 |
| tree-dense-four-threads | 58.502 | 57.826 | 59.114 | 60.005 | 59.816 | 63.356 | — |
| repo-fn-output | 2.245 | 2.098 | 3.030 | 3.022 | 2.310 | 7.167 | 9.736 |
| repo-fn-file-list | 1.462 | 1.440 | 2.213 | 2.245 | 1.490 | 6.461 | 1.323 |
| repo-fn-line-count | 1.661 | 1.600 | 2.443 | 2.496 | 1.799 | 6.607 | — |
| kujo-source-tree | 1.949 | 1.843 | 2.718 | 2.785 | 2.028 | 5.570 | — |
| tree-compressed-gzip | 1.826 | 1.783 | 2.661 | 2.658 | 2.397 | 10.401 | — |
| tree-compressed-zstd | 1.371 | 1.366 | 2.217 | 2.161 | 1.464 | 12.268 | — |
| fixed-pattern-file-1000 | 0.973 | 0.910 | 1.625 | 1.677 | 2.602 | 4.675 | 0.987 |
| fixed-pattern-file-10000 | 1.741 | 1.775 | 2.545 | 2.586 | 7.188 | 12.385 | 5.105 |
| source-tree-file-list | 1.597 | 1.509 | 2.416 | 2.449 | 1.789 | 2.334 | 1.637 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 89 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-verify-isolated-prefixed-output-memory-reduction-001`.

- [Raw standard CI benchmark](evidence/prefixed-file-capacity-linux.json)
- [Raw controls and traces](evidence/prefixed-file-capacity-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
