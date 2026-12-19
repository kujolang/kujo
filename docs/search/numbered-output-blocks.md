# Numbered output blocks and medium reads

[CI run 50044694662](https://github.com/kujolang/kujo/actions/runs/50044694662) compared
optimized `39684ebd41699fe186d40f899e5f6fec945f65eb` with `f01504a5dd9cd510b29c0f885bc588c0f4fc8a7c` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 12/17 |
| New Kujo rg | 24/26 | 26/26 | 12/17 |
| Prior kujo grep | 6/26 | 24/26 | 10/17 |
| New kujo grep | 5/26 | 24/26 | 10/17 |

Kujo rg gained none and lost `tree-dense-one-thread`, `repo-fn-file-list` against Blood
on this runner. Blood led or tied on `tree-dense-one-thread`, `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 2.450 | 2.462 | 2.508 |
| large-no-match | 2.386 | 2.236 | 2.541 |
| large-regex | 2.947 | 3.154 | 3.251 |
| common-count-lines | 2.941 | 2.841 | 6.239 |
| repo-fn-output | 1.769 | 1.773 | 1.793 |
| repo-fn-file-list | 1.248 | 1.297 | 1.264 |
| tree-compressed-zstd | 1.134 | 1.170 | 1.186 |
| tree-four-threads | 1.107 | 1.104 | 1.193 |

## Changes under test

The Unix reader tries the existing five-window read at 640 KiB
(two full physical windows) instead of 1 MiB. This can require another
256 KiB plus alignment padding per worker for medium files. Logical
64 KiB windows, decoder fallback, descriptor checks and real EOF probes
remain unchanged. The CLI splits small records across full buffers for
ordinary regular files. Pipes, terminals and spools retain previous
flush boundaries. No new dependencies, threads or unsafe operations.

P1 evidence from [the previous run](repeated-search-qualification.md)
showed 124 positioned reads on the dense single-worker case. This run
reduced them to 44 against 124 for the same-runner baseline, including
startup. The regular output still required 29 writes. Short-write,
failure, rollover and medium-file tests cover BOM, binary bytes and
appends around the new threshold. The review covered only the search
I/O paths. No changes to API, agent context or external projects.
Local macOS harness command uses Rust 1.96 cargo test --locked --offline
--bin kujo-round28-reference with checkout search modules and static PCRE2.
The linked workflow reproduces the CI build and benchmark.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

This combination was rejected. Kujo rg scored 24, 24 and 25 wins.
Dense single-worker output lost to the prior build across all three
passes. Primary wall time rose from 52.984 to 58.974 ms despite fewer
reads. The separate tmpfs replay took 4.785 ms. Prefixed output was
close to parity with the prior build. The trial cannot isolate the
effects of the two changes.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.557 | 0.577 | 3.50% | 4.42% | 4.51% | 4.42% |
| large-literal | 2.462 | 2.508 | 1.82% | 7.68% | 3.43% | 3.43% |
| large-no-match | 2.236 | 2.541 | 12.01% | 18.36% | 12.84% | 12.84% |
| large-literals | 2.655 | 2.911 | 8.78% | 6.23% | 5.80% | 6.23% |
| large-regex | 3.154 | 3.251 | 3.00% | 11.06% | 12.52% | 11.06% |
| common-count-lines | 2.841 | 6.239 | 54.47% | 64.70% | 61.82% | 61.82% |
| common-output | 65.931 | 68.469 | 3.71% | 3.76% | 6.37% | 3.76% |
| common-prefixed-output | 130.389 | 136.936 | 4.78% | -0.01% | 5.64% | 4.78% |
| standard-input | 1.686 | 1.977 | 14.68% | 17.09% | 10.77% | 14.68% |
| tree-one-thread | 1.105 | 1.205 | 8.27% | 4.51% | 3.89% | 4.51% |
| tree-four-threads | 1.104 | 1.193 | 7.51% | 4.16% | 4.95% | 4.95% |
| tree-sparse-one-thread | 2.399 | 2.790 | 14.01% | 12.06% | 11.03% | 12.06% |
| tree-sparse-four-threads | 1.463 | 1.634 | 10.50% | 13.25% | 11.24% | 11.24% |
| tree-sparse-line-count | 1.495 | 1.664 | 10.16% | 10.70% | 7.08% | 10.16% |
| tree-sparse-file-list | 1.043 | 1.086 | 3.93% | 1.46% | 5.39% | 3.93% |
| tree-dense-one-thread | 58.974 | 58.875 | -0.17% | -2.46% | 2.41% | -0.17% |
| tree-dense-four-threads | 56.514 | 59.054 | 4.30% | 0.98% | 2.72% | 2.72% |
| repo-fn-output | 1.773 | 1.793 | 1.07% | 3.02% | -0.30% | 1.07% |
| repo-fn-file-list | 1.297 | 1.264 | -2.60% | 1.95% | 2.38% | 1.95% |
| repo-fn-line-count | 1.657 | 1.777 | 6.71% | 6.03% | 5.44% | 6.03% |
| kujo-source-tree | 1.857 | 1.976 | 5.99% | 2.55% | 1.32% | 2.55% |
| tree-compressed-gzip | 1.396 | 1.963 | 28.87% | 28.00% | 29.29% | 28.87% |
| tree-compressed-zstd | 1.170 | 1.186 | 1.40% | 0.45% | 6.52% | 1.40% |
| fixed-pattern-file-1000 | 0.799 | 2.208 | 63.80% | 64.51% | 66.54% | 64.51% |
| fixed-pattern-file-10000 | 1.490 | 6.307 | 76.37% | 76.00% | 76.24% | 76.24% |
| source-tree-file-list | 1.355 | 1.508 | 10.17% | 11.72% | 10.16% | 10.17% |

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
| repo-fn-output | 390 / 18 | 382 / 18 | 4 / 205 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |
| tree-four-threads | 4 / 201 | 4 / 201 | 4 / 198 |

| Build | Repository payload | EOF | End seeks |
| --- | ---: | ---: | ---: |
| kujo-rg | 216 | 162 | 0 |
| bgrep | 194 | 4 | 0 |

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.



| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.557 | 0.577 | 3.50% | 1.04× | -2.84% | 0.912–1.106 |
| large-literal | 2.462 | 2.508 | 1.82% | 1.02× | -0.48% | 0.919–1.069 |
| large-no-match | 2.236 | 2.541 | 12.01% | 1.14× | 6.28% | 0.910–1.016 |
| large-literals | 2.655 | 2.911 | 8.78% | 1.10× | 2.99% | 0.922–1.018 |
| large-regex | 3.154 | 3.251 | 3.00% | 1.03× | -6.99% | 1.006–3.815 |
| common-count-lines | 2.841 | 6.239 | 54.47% | 2.20× | 3.41% | 0.932–1.006 |
| common-output | 65.931 | 68.469 | 3.71% | 1.04× | 0.07% | 0.972–1.028 |
| common-prefixed-output | 130.389 | 136.936 | 4.78% | 1.05× | 0.11% | 0.993–1.001 |
| standard-input | 1.686 | 1.977 | 14.68% | 1.17× | 1.24% | 0.955–1.132 |
| tree-one-thread | 1.105 | 1.205 | 8.27% | 1.09× | 0.00% | 0.959–1.076 |
| tree-four-threads | 1.104 | 1.193 | 7.51% | 1.08× | 0.30% | 0.928–1.072 |
| tree-sparse-one-thread | 2.399 | 2.790 | 14.01% | 1.16× | 0.46% | 0.968–1.026 |
| tree-sparse-four-threads | 1.463 | 1.634 | 10.50% | 1.12× | 2.27% | 0.969–1.000 |
| tree-sparse-line-count | 1.495 | 1.664 | 10.16% | 1.11× | -0.21% | 0.971–1.013 |
| tree-sparse-file-list | 1.043 | 1.086 | 3.93% | 1.04× | -1.98% | 0.991–1.061 |
| tree-dense-one-thread | 58.974 | 58.875 | -0.17% | 1.00× | -11.31% | 1.002–1.208 |
| tree-dense-four-threads | 56.514 | 59.054 | 4.30% | 1.04× | 3.43% | 0.887–1.037 |
| repo-fn-output | 1.773 | 1.793 | 1.07% | 1.01× | -0.27% | 0.965–1.032 |
| repo-fn-file-list | 1.297 | 1.264 | -2.60% | 0.97× | -3.95% | 0.985–1.074 |
| repo-fn-line-count | 1.657 | 1.777 | 6.71% | 1.07× | -4.19% | 0.958–1.091 |
| kujo-source-tree | 1.857 | 1.976 | 5.99% | 1.06× | 1.76% | 0.941–1.027 |
| tree-compressed-gzip | 1.396 | 1.963 | 28.87% | 1.41× | 0.28% | 0.924–1.045 |
| tree-compressed-zstd | 1.170 | 1.186 | 1.40% | 1.01× | -3.13% | 0.471–1.085 |
| fixed-pattern-file-1000 | 0.799 | 2.208 | 63.80% | 2.76× | -1.95% | 0.962–1.074 |
| fixed-pattern-file-10000 | 1.490 | 6.307 | 76.37% | 4.23× | 1.28% | 0.961–1.015 |
| source-tree-file-list | 1.355 | 1.508 | 10.17% | 1.11× | -1.72% | 0.954–1.102 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.056 | 0.976 | 1.047 | 0.907–0.973 |
| tree-sparse-one-thread | 2.683 | 2.242 | 2.525 | 0.831–0.846 |
| tree-sparse-four-threads | 1.590 | 1.443 | 1.632 | 0.879–0.930 |
| tree-sparse-line-count | 1.601 | 1.448 | 1.599 | 0.891–0.915 |
| kujo-source-tree | 1.412 | 1.349 | 1.424 | 0.919–0.972 |
| source-tree-file-list | 1.221 | 1.145 | 1.289 | 0.892–0.959 |
| tree-dense-four-threads | 56.312 | 59.185 | 58.378 | 0.972–1.068 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 120.259 | 15.204 |
| regular | kujo-rg | 120.277 | 14.802 |
| regular | bgrep | 126.015 | 20.087 |
| tmpfs | prior-kujo-rg | 9.801 | 9.757 |
| tmpfs | kujo-rg | 9.669 | 9.598 |
| tmpfs | bgrep | 14.645 | 14.555 |
| discard | prior-kujo-rg | 3.647 | 3.608 |
| discard | kujo-rg | 3.600 | 3.569 |
| discard | bgrep | 8.654 | 8.598 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.271 | 1.288 | 1.316 |
| large-no-match | 1.222 | 1.234 | 1.444 |
| large-regex | 1.568 | 1.570 | 1.703 |
| common-prefixed-output | 15.478 | 16.313 | 20.858 |
| tree-one-thread | 0.769 | 0.767 | 0.831 |
| tree-four-threads | 1.374 | 1.369 | 1.423 |
| tree-sparse-one-thread | 2.099 | 2.112 | 2.352 |
| tree-sparse-four-threads | 3.558 | 3.525 | 3.972 |
| tree-sparse-line-count | 3.443 | 3.405 | 3.875 |
| tree-dense-one-thread | 6.028 | 6.435 | 7.968 |
| tree-dense-four-threads | 11.350 | 11.753 | 9.367 |
| repo-fn-output | 2.797 | 2.912 | 2.776 |
| repo-fn-file-list | 1.679 | 1.654 | 1.652 |
| kujo-source-tree | 1.199 | 1.210 | 1.268 |
| tree-compressed-zstd | 1.543 | 1.563 | 0.921 |
| source-tree-file-list | 0.954 | 0.958 | 1.105 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.541 | 0.557 | 1.185 | 1.134 | 0.577 | 1.223 | 0.359 |
| large-literal | 2.450 | 2.462 | 3.281 | 3.372 | 2.508 | 3.459 | 4.112 |
| large-no-match | 2.386 | 2.236 | 3.116 | 3.070 | 2.541 | 3.127 | 5.456 |
| large-literals | 2.737 | 2.655 | 3.786 | 3.692 | 2.911 | 4.224 | 5.575 |
| large-regex | 2.947 | 3.154 | 4.020 | 4.000 | 3.251 | 3.783 | 2.502 |
| common-count-lines | 2.941 | 2.841 | 3.771 | 3.741 | 6.239 | 12.148 | 7.054 |
| common-output | 65.980 | 65.931 | 66.926 | 66.018 | 68.469 | 81.074 | 72.933 |
| common-prefixed-output | 130.536 | 130.389 | 130.964 | 130.496 | 136.936 | 160.476 | 150.494 |
| standard-input | 1.708 | 1.686 | 2.438 | 2.535 | 1.977 | 2.778 | 3.386 |
| tree-one-thread | 1.105 | 1.105 | 1.751 | 1.789 | 1.205 | 2.342 | 0.945 |
| tree-four-threads | 1.107 | 1.104 | 1.855 | 1.873 | 1.193 | 2.821 | — |
| tree-sparse-one-thread | 2.410 | 2.399 | 3.056 | 3.054 | 2.790 | 3.532 | 2.361 |
| tree-sparse-four-threads | 1.496 | 1.463 | 1.969 | 1.981 | 1.634 | 4.252 | — |
| tree-sparse-line-count | 1.492 | 1.495 | 1.993 | 2.012 | 1.664 | 4.264 | — |
| tree-sparse-file-list | 1.023 | 1.043 | 1.505 | 1.487 | 1.086 | 2.593 | — |
| tree-dense-one-thread | 52.984 | 58.974 | 57.033 | 60.615 | 58.875 | 63.774 | 66.577 |
| tree-dense-four-threads | 58.518 | 56.514 | 59.328 | 59.508 | 59.054 | 63.356 | — |
| repo-fn-output | 1.769 | 1.773 | 2.420 | 2.441 | 1.793 | 6.376 | 8.519 |
| repo-fn-file-list | 1.248 | 1.297 | 1.857 | 1.841 | 1.264 | 6.043 | 1.200 |
| repo-fn-line-count | 1.591 | 1.657 | 2.532 | 2.444 | 1.777 | 6.713 | — |
| kujo-source-tree | 1.890 | 1.857 | 2.656 | 2.697 | 1.976 | 5.487 | — |
| tree-compressed-gzip | 1.400 | 1.396 | 1.995 | 2.000 | 1.963 | 8.996 | — |
| tree-compressed-zstd | 1.134 | 1.170 | 1.859 | 1.789 | 1.186 | 10.843 | — |
| fixed-pattern-file-1000 | 0.784 | 0.799 | 1.306 | 1.340 | 2.208 | 4.047 | 0.852 |
| fixed-pattern-file-10000 | 1.510 | 1.490 | 2.081 | 2.067 | 6.307 | 10.982 | 4.297 |
| source-tree-file-list | 1.332 | 1.355 | 2.096 | 2.118 | 1.508 | 2.041 | 1.456 |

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
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-align-redirected-numbered-output-and-widen-medium-reads-001`.

- [Raw standard CI benchmark](evidence/numbered-output-blocks-linux.json)
- [Raw controls and traces](evidence/numbered-output-blocks-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
