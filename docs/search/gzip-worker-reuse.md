# Gzip worker reuse and end-to-end search costs

[CI run 50087601851](https://github.com/kujolang/kujo/actions/runs/50087601851) compared
optimized `4d4f824f0648897ae98e0025012dc77debbc2f4f` with `39962a5763dad8c4a7fc40a8af58bc6d7ea6aea9` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 24/26 | 26/26 | 14/17 |
| New Kujo rg | 26/26 | 26/26 | 14/17 |
| Prior kujo grep | 7/26 | 23/26 | 10/17 |
| New kujo grep | 7/26 | 22/26 | 10/17 |

Kujo rg gained `large-literal`, `tree-sparse-one-thread` and lost none against Blood
on this runner. Blood led or tied on none.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.904 | 2.852 | 2.903 |
| large-no-match | 2.700 | 2.826 | 3.015 |
| large-regex | 3.421 | 3.285 | 3.589 |
| common-count-lines | 4.064 | 4.002 | 7.775 |
| repo-fn-output | 3.467 | 3.485 | 3.588 |
| repo-fn-file-list | 2.575 | 2.540 | 2.599 |
| tree-compressed-gzip | 2.808 | 2.406 | 3.363 |
| tree-compressed-zstd | 2.216 | 2.228 | 2.318 |
| tree-sparse-one-thread | 9.065 | 8.942 | 8.975 |

## Implementation and scope

The [previous winner](prefixed-file-capacity.md) is the paired baseline.
The scored scenarios, inputs, reference executables, commands, sample
counts and verification logic are unchanged. The production change is
confined to Unix native gzip searches. No new dependencies, permissions,
unsafe operations, public APIs or changes to uncompressed matching.

P1 finding. Reconstructing a streaming decoder for each small gzip
file spent time on allocations and copies. The new path reuses one
flate2 DEFLATE decoder per active gzip worker and fills the spare capacity
of an existing vector. It handles a single member with no optional header
fields. The trailer size is an untrusted allocation hint capped at 1 MiB.
The spare byte distinguishes output exhaustion from stream end. The
decoder must finish, consume every payload byte, produce exactly the
declared length and match the trailer CRC32. On any ambiguity the code
clears partial output and retries the original bounded multi-member
reader. Helper precedence, binary policy and the original descriptor
offset are preserved. Invalid input may require both decode attempts.

The [initial trial](https://github.com/kujolang/kujo/actions/runs/50080746330)
used initialized output slices and cut gzip time 10.00% versus the
paired baseline. It scored 23/26 in each pass on EPYC 7763. Review
flagged needless initialization based on a potentially forged size.
The retained implementation uses the safe decompress_vec API instead.
Tests cover malformed DEFLATE followed by valid input, CRC and size
corruption, trailing bytes, binary and oversized inputs, optional names,
multiple members and reuse. The local harness imports the checkout
search sources with Rust 1.96 and static PCRE2. Run the linked workflow
for full repository verification.

## Unscored controls

These are medians of 11 Linux measurements after two warmups, taken
after the scored suites. GNU dd read the same large input to the null
device with 320 KiB blocks. A separate dd invocation copied 33,488,904
bytes of captured prefixed output to a regular file in 256 KiB blocks.
The profiler checked each copy by SHA-256. The tools have different
implementations, so these timings provide context, not hard lower bounds.
No overhead was subtracted from scores.

| Control | Median ms |
| --- | ---: |
| Spawn /usr/bin/true | 0.743 |
| Prior Kujo rg version | 1.275 |
| Kujo rg version | 1.183 |
| Blood version | 1.305 |
| Read 17,281,248 bytes | 3.357 |
| Copy prefixed bytes | 114.876 |

The 50% targets for startup, large literal and prefixed output are
0.578, 1.452 and 78.122 ms respectively. Even the corresponding
unscored controls took longer on this runner. A decoder optimization
cannot close those gaps.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Standalone Kujo rg won 26, 25 and 25 cases versus Blood. The previously
winning build won 24 each time. Every case the prior build won was
also won by the new build in the corresponding pass. Single-thread
sparse search was the only loss in the repeats, by 3.44% and 0.50%.
The primary interval versus prior Kujo for this workload includes parity.
The built-in command won 7, 6 and 6 cases versus Blood.

Time saved against Blood by geometric mean was 16.47%, 16.40% and
16.53%. Against the previous Kujo build it was 1.52%, 1.79% and 1.82%.
Gzip improved 14.32%, 13.09% and 14.13% against that build. Its primary
paired ratio interval was 0.824–0.886. Only the two large pattern
dictionaries reached 50% savings against Blood in every run. Common
line counting also reached that mark in both repeats.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.106 | 1.155 | 4.22% | 3.52% | 3.46% | 3.52% |
| large-literal | 2.852 | 2.903 | 1.75% | 2.43% | 1.76% | 1.76% |
| large-no-match | 2.826 | 3.015 | 6.27% | 1.57% | 8.44% | 6.27% |
| large-literals | 3.286 | 3.626 | 9.39% | 6.40% | 3.35% | 6.40% |
| large-regex | 3.285 | 3.589 | 8.46% | 10.93% | 3.55% | 8.46% |
| common-count-lines | 4.002 | 7.775 | 48.52% | 53.73% | 51.81% | 51.81% |
| common-output | 74.815 | 79.369 | 5.74% | 6.90% | 4.10% | 5.74% |
| common-prefixed-output | 149.087 | 156.244 | 4.58% | 5.00% | 5.09% | 5.00% |
| standard-input | 3.260 | 3.705 | 12.00% | 8.29% | 9.97% | 9.97% |
| tree-one-thread | 2.618 | 2.673 | 2.08% | 2.07% | 1.66% | 2.07% |
| tree-four-threads | 2.242 | 2.298 | 2.42% | 3.81% | 3.21% | 3.21% |
| tree-sparse-one-thread | 8.942 | 8.975 | 0.37% | -3.44% | -0.50% | -0.50% |
| tree-sparse-four-threads | 4.261 | 4.408 | 3.34% | 4.05% | 3.67% | 3.67% |
| tree-sparse-line-count | 4.332 | 4.399 | 1.53% | 2.78% | 1.88% | 1.88% |
| tree-sparse-file-list | 2.113 | 2.194 | 3.66% | 2.44% | 2.12% | 2.44% |
| tree-dense-one-thread | 59.394 | 65.784 | 9.71% | 6.53% | 9.73% | 9.71% |
| tree-dense-four-threads | 64.757 | 66.406 | 2.48% | 3.32% | 3.23% | 3.23% |
| repo-fn-output | 3.485 | 3.588 | 2.86% | 5.43% | 4.70% | 4.70% |
| repo-fn-file-list | 2.540 | 2.599 | 2.28% | 0.88% | 2.49% | 2.28% |
| repo-fn-line-count | 2.768 | 3.025 | 8.49% | 9.08% | 8.85% | 8.85% |
| kujo-source-tree | 3.325 | 3.372 | 1.39% | 1.97% | 1.76% | 1.76% |
| tree-compressed-gzip | 2.406 | 3.363 | 28.45% | 26.90% | 28.11% | 28.11% |
| tree-compressed-zstd | 2.228 | 2.318 | 3.90% | 2.18% | 5.29% | 3.90% |
| fixed-pattern-file-1000 | 1.533 | 4.763 | 67.81% | 68.16% | 68.55% | 68.16% |
| fixed-pattern-file-10000 | 2.784 | 12.383 | 77.52% | 77.34% | 77.77% | 77.52% |
| source-tree-file-list | 2.950 | 3.100 | 4.86% | 5.26% | 6.79% | 5.26% |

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
| tree-compressed-gzip | 84 / 13 | 84 / 13 | 4 / 122 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |
| tree-sparse-one-thread | 4 / 2533 | 4 / 2533 | 4 / 2530 |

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
| startup | 1.106 | 1.155 | 4.22% | 1.04× | 0.93% | 0.963–1.020 |
| large-literal | 2.852 | 2.903 | 1.75% | 1.02× | 1.79% | 0.964–1.010 |
| large-no-match | 2.826 | 3.015 | 6.27% | 1.07× | -4.69% | 0.938–1.075 |
| large-literals | 3.286 | 3.626 | 9.39% | 1.10× | 0.79% | 0.924–1.160 |
| large-regex | 3.285 | 3.589 | 8.46% | 1.09× | 3.96% | 0.914–1.046 |
| common-count-lines | 4.002 | 7.775 | 48.52% | 1.94× | 1.52% | 0.931–1.014 |
| common-output | 74.815 | 79.369 | 5.74% | 1.06× | -2.54% | 0.966–1.096 |
| common-prefixed-output | 149.087 | 156.244 | 4.58% | 1.05× | 0.10% | 0.994–1.002 |
| standard-input | 3.260 | 3.705 | 12.00% | 1.14× | 4.62% | 0.933–1.001 |
| tree-one-thread | 2.618 | 2.673 | 2.08% | 1.02× | 0.93% | 0.970–1.007 |
| tree-four-threads | 2.242 | 2.298 | 2.42% | 1.02× | 0.39% | 0.976–1.003 |
| tree-sparse-one-thread | 8.942 | 8.975 | 0.37% | 1.00× | 1.36% | 0.960–1.021 |
| tree-sparse-four-threads | 4.261 | 4.408 | 3.34% | 1.03× | 0.89% | 0.987–1.007 |
| tree-sparse-line-count | 4.332 | 4.399 | 1.53% | 1.02× | 0.46% | 0.987–1.006 |
| tree-sparse-file-list | 2.113 | 2.194 | 3.66% | 1.04× | 1.18% | 0.972–1.004 |
| tree-dense-one-thread | 59.394 | 65.784 | 9.71% | 1.11× | 6.86% | 0.916–0.993 |
| tree-dense-four-threads | 64.757 | 66.406 | 2.48% | 1.03× | -0.08% | 0.957–1.046 |
| repo-fn-output | 3.485 | 3.588 | 2.86% | 1.03× | -0.52% | 0.972–1.355 |
| repo-fn-file-list | 2.540 | 2.599 | 2.28% | 1.02× | 1.38% | 0.962–1.033 |
| repo-fn-line-count | 2.768 | 3.025 | 8.49% | 1.09× | 2.15% | 0.963–1.029 |
| kujo-source-tree | 3.325 | 3.372 | 1.39% | 1.01× | -0.44% | 0.987–1.026 |
| tree-compressed-gzip | 2.406 | 3.363 | 28.45% | 1.40× | 14.32% | 0.824–0.886 |
| tree-compressed-zstd | 2.228 | 2.318 | 3.90% | 1.04× | -0.52% | 0.982–1.064 |
| fixed-pattern-file-1000 | 1.533 | 4.763 | 67.81% | 3.11× | 0.97% | 0.971–1.022 |
| fixed-pattern-file-10000 | 2.784 | 12.383 | 77.52% | 4.45× | 2.04% | 0.959–0.999 |
| source-tree-file-list | 2.950 | 3.100 | 4.86% | 1.05× | 0.08% | 0.982–1.009 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.774 | 2.573 | 2.687 | 0.908–0.950 |
| tree-sparse-one-thread | 10.280 | 9.246 | 9.300 | 0.863–0.925 |
| tree-sparse-four-threads | 4.613 | 4.262 | 4.453 | 0.916–0.938 |
| tree-sparse-line-count | 4.617 | 4.342 | 4.504 | 0.910–0.951 |
| kujo-source-tree | 3.583 | 3.399 | 3.467 | 0.930–0.976 |
| source-tree-file-list | 3.220 | 2.970 | 3.211 | 0.913–0.947 |
| tree-dense-four-threads | 64.735 | 60.342 | 66.900 | 0.912–1.055 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 139.295 | 37.483 |
| regular | kujo-rg | 139.241 | 37.718 |
| regular | bgrep | 148.474 | 45.082 |
| tmpfs | prior-kujo-rg | 23.398 | 23.214 |
| tmpfs | kujo-rg | 23.371 | 23.202 |
| tmpfs | bgrep | 30.694 | 30.524 |
| discard | prior-kujo-rg | 7.271 | 7.157 |
| discard | kujo-rg | 7.301 | 7.205 |
| discard | bgrep | 14.559 | 14.435 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.986 | 2.961 | 3.004 |
| large-no-match | 3.004 | 2.982 | 3.214 |
| large-regex | 3.557 | 3.520 | 3.678 |
| common-prefixed-output | 37.809 | 37.500 | 44.769 |
| tree-one-thread | 2.334 | 2.312 | 2.386 |
| tree-four-threads | 3.654 | 3.680 | 3.504 |
| tree-sparse-one-thread | 8.678 | 8.657 | 8.730 |
| tree-sparse-four-threads | 12.143 | 12.100 | 12.087 |
| tree-sparse-line-count | 12.371 | 12.361 | 12.192 |
| tree-dense-one-thread | 17.241 | 17.146 | 20.251 |
| tree-dense-four-threads | 24.438 | 24.475 | 20.497 |
| repo-fn-output | 6.598 | 6.532 | 6.366 |
| repo-fn-file-list | 4.126 | 4.110 | 3.895 |
| kujo-source-tree | 3.130 | 3.159 | 3.236 |
| tree-compressed-gzip | 5.574 | 4.270 | 3.088 |
| tree-compressed-zstd | 3.385 | 3.360 | 2.016 |
| source-tree-file-list | 2.812 | 2.820 | 2.967 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.117 | 1.106 | 2.136 | 2.141 | 1.155 | 2.044 | 0.786 |
| large-literal | 2.904 | 2.852 | 4.257 | 4.314 | 2.903 | 4.336 | 4.823 |
| large-no-match | 2.700 | 2.826 | 4.094 | 4.165 | 3.015 | 4.117 | 6.573 |
| large-literals | 3.312 | 3.286 | 4.766 | 4.866 | 3.626 | 5.347 | 8.065 |
| large-regex | 3.421 | 3.285 | 4.989 | 4.970 | 3.589 | 4.543 | 2.906 |
| common-count-lines | 4.064 | 4.002 | 5.447 | 5.440 | 7.775 | 16.456 | 9.490 |
| common-output | 72.963 | 74.815 | 74.064 | 72.453 | 79.369 | 95.547 | 90.396 |
| common-prefixed-output | 149.242 | 149.087 | 149.226 | 149.358 | 156.244 | 192.362 | 188.715 |
| standard-input | 3.418 | 3.260 | 4.818 | 4.838 | 3.705 | 4.903 | 5.259 |
| tree-one-thread | 2.642 | 2.618 | 3.867 | 3.880 | 2.673 | 5.606 | 2.380 |
| tree-four-threads | 2.251 | 2.242 | 3.508 | 3.473 | 2.298 | 5.775 | — |
| tree-sparse-one-thread | 9.065 | 8.942 | 10.317 | 10.357 | 8.975 | 12.032 | 9.297 |
| tree-sparse-four-threads | 4.299 | 4.261 | 5.485 | 5.416 | 4.408 | 7.850 | — |
| tree-sparse-line-count | 4.351 | 4.332 | 5.487 | 5.530 | 4.399 | 7.914 | — |
| tree-sparse-file-list | 2.139 | 2.113 | 3.141 | 3.173 | 2.194 | 3.929 | — |
| tree-dense-one-thread | 63.766 | 59.394 | 62.953 | 63.956 | 65.784 | 75.172 | 75.168 |
| tree-dense-four-threads | 64.707 | 64.757 | 64.580 | 65.300 | 66.406 | 69.233 | — |
| repo-fn-output | 3.467 | 3.485 | 4.698 | 4.721 | 3.588 | 10.042 | 11.792 |
| repo-fn-file-list | 2.575 | 2.540 | 3.888 | 3.969 | 2.599 | 9.681 | 2.698 |
| repo-fn-line-count | 2.829 | 2.768 | 4.104 | 4.071 | 3.025 | 9.813 | — |
| kujo-source-tree | 3.311 | 3.325 | 4.485 | 4.560 | 3.372 | 8.266 | — |
| tree-compressed-gzip | 2.808 | 2.406 | 3.995 | 3.604 | 3.363 | 16.296 | — |
| tree-compressed-zstd | 2.216 | 2.228 | 3.487 | 3.480 | 2.318 | 23.202 | — |
| fixed-pattern-file-1000 | 1.548 | 1.533 | 2.730 | 2.774 | 4.763 | 7.476 | 1.673 |
| fixed-pattern-file-10000 | 2.842 | 2.784 | 4.084 | 4.055 | 12.383 | 19.422 | 8.219 |
| source-tree-file-list | 2.952 | 2.950 | 4.121 | 4.116 | 3.100 | 3.967 | 3.084 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 90 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-verify-gzip-buffer-reuse-and-measure-fixed-search-overhead-001`.

- [Raw standard CI benchmark](evidence/gzip-worker-reuse-linux.json)
- [Raw controls and traces](evidence/gzip-worker-reuse-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
