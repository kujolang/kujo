# Retained build and rejected traversal experiment

The retained build is the `before_kujo_rg` column, commit `c1b93095`.
Its production sources match [the previous qualification](aligned-bulk-buffers.md).
It won all 26 median comparisons against Blood in this run, after winning
24 on the previous runner. Three savings exceeded 50%. The geometric
mean time ratio was 0.7904. Several intervals include parity. This is
one full sweep, with no selection of individual cases from different runs.

| Workload | Retained rg ms | Blood ms | Time saved | Retained/Blood interval |
| --- | ---: | ---: | ---: | ---: |
| startup | 0.454 | 0.487 | 6.80% | 0.865–0.962 |
| large-literal | 1.599 | 1.650 | 3.09% | 0.919–1.004 |
| large-no-match | 1.356 | 1.681 | 19.33% | 0.697–0.933 |
| large-literals | 1.743 | 1.882 | 7.36% | 0.899–0.946 |
| large-regex | 1.763 | 1.958 | 9.95% | 0.858–0.911 |
| common-count-lines | 1.662 | 4.964 | 66.52% | 0.329–0.362 |
| common-output | 62.337 | 66.015 | 5.57% | 0.862–1.003 |
| common-prefixed-output | 129.278 | 137.174 | 5.76% | 0.941–0.977 |
| standard-input | 1.466 | 1.790 | 18.08% | 0.792–0.882 |
| tree-one-thread | 0.949 | 1.036 | 8.46% | 0.885–0.982 |
| tree-four-threads | 0.970 | 1.029 | 5.79% | 0.923–0.969 |
| tree-sparse-one-thread | 2.284 | 2.526 | 9.57% | 0.866–0.914 |
| tree-sparse-four-threads | 1.459 | 1.662 | 12.25% | 0.864–0.901 |
| tree-sparse-line-count | 1.460 | 1.639 | 10.96% | 0.870–0.904 |
| tree-sparse-file-list | 0.992 | 1.053 | 5.75% | 0.916–0.980 |
| tree-dense-one-thread | 51.963 | 60.768 | 14.49% | 0.827–0.946 |
| tree-dense-four-threads | 58.028 | 58.720 | 1.18% | 0.966–1.019 |
| repo-fn-output | 1.788 | 1.917 | 6.72% | 0.896–0.969 |
| repo-fn-file-list | 1.234 | 1.281 | 3.63% | 0.908–0.991 |
| repo-fn-line-count | 1.384 | 1.572 | 11.98% | 0.816–0.912 |
| kujo-source-tree | 1.441 | 1.539 | 6.41% | 0.921–1.000 |
| tree-compressed-gzip | 1.339 | 1.981 | 32.42% | 0.641–0.713 |
| tree-compressed-zstd | 1.109 | 1.249 | 11.21% | 0.870–0.966 |
| fixed-pattern-file-1000 | 0.750 | 2.253 | 66.73% | 0.313–0.339 |
| fixed-pattern-file-10000 | 1.455 | 6.220 | 76.61% | 0.222–0.240 |
| source-tree-file-list | 1.179 | 1.329 | 11.32% | 0.859–0.911 |

Intervals use the paired bootstrap procedure below with Blood as reference.
The remaining tables call the retained build prior and the rejected
experiment new. The five-platform results below apply to the experiment.
The retained code has its own five-platform results in the previous report.

## Rejected experiment

[CI run 49962431158](https://github.com/kujolang/kujo/actions/runs/49962431158) compared
optimized `d4ad627ee9fbf93b745ea56f17c9034454928063` with `c1b93095db500e8f6fc972563d8898c2d8dcdabb` on one Linux x64 runner
(AMD EPYC 9V45 96-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 13/17 |
| New Kujo rg | 24/26 | 26/26 | 13/17 |
| Prior kujo grep | 6/26 | 24/26 | 10/17 |
| New kujo grep | 6/26 | 24/26 | 10/17 |

Kujo rg gained none and lost `startup`, `repo-fn-file-list` against Blood
on this runner. Blood led or tied on `startup`, `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.599 | 1.636 | 1.650 |
| large-no-match | 1.356 | 1.430 | 1.681 |
| large-regex | 1.763 | 1.781 | 1.958 |
| common-count-lines | 1.662 | 1.756 | 4.964 |
| repo-fn-output | 1.788 | 1.825 | 1.917 |
| repo-fn-file-list | 1.234 | 1.301 | 1.281 |
| tree-compressed-zstd | 1.109 | 1.144 | 1.249 |
| tree-four-threads | 0.970 | 0.965 | 1.029 |
| tree-sparse-one-thread | 2.284 | 2.263 | 2.526 |

## Changes under test

The [previous qualification](aligned-bulk-buffers.md) lost the sparse
single-thread tree and repository match listing by less than 0.5%.
Linux directory enumeration now checks for a trailing separator once per
directory. Names from getdents are individual path components. Copying
their raw bytes preserves non-UTF-8 names and the supplied spelling of
the parent path. The same openat, descriptor checks, stdout exclusion
and EOF checks still apply. The Linux test checks both plain and
repeated-separator roots with an invalid UTF-8 leaf.

After a parked worker gets work, it checks for remaining queued items
before passing a wakeup on to another sleeper. This includes the worker's
own queue and the original source of a steal. Producers continue to
notify independently. The registration protocol, stop condition, queue
ordering and worker limits are unchanged. The observation is only a
scheduling hint. No entry is selected or discarded based on it.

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
| repo-fn-output | 389 / 17 | 389 / 18 | 4 / 204 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |
| tree-four-threads | 4 / 201 | 4 / 201 | 4 / 198 |
| tree-sparse-one-thread | 4 / 2533 | 4 / 2533 | 4 / 2530 |

| Build | Repository payload | EOF | End seeks |
| --- | ---: | ---: | ---: |
| kujo-rg | 223 | 162 | 0 |
| bgrep | 193 | 4 | 0 |

## Time saved by the rejected experiment

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.

The candidate lost startup and repository listing. It won 24 of 26 versus 26 for the prior build. Both changes were reverted together in 5b881b59. The measurements do not isolate the cause of each difference.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.488 | 0.487 | -0.13% | 1.00× | -7.44% | 1.031–1.115 |
| large-literal | 1.636 | 1.650 | 0.86% | 1.01× | -2.30% | 0.982–1.066 |
| large-no-match | 1.430 | 1.681 | 14.92% | 1.18× | -5.47% | 0.933–1.110 |
| large-literals | 1.770 | 1.882 | 5.94% | 1.06× | -1.53% | 0.981–1.053 |
| large-regex | 1.781 | 1.958 | 9.04% | 1.10× | -1.01% | 0.996–1.045 |
| common-count-lines | 1.756 | 4.964 | 64.62% | 2.83× | -5.67% | 0.980–1.098 |
| common-output | 65.573 | 66.015 | 0.67% | 1.01× | -5.19% | 0.918–1.093 |
| common-prefixed-output | 129.469 | 137.174 | 5.62% | 1.06× | -0.15% | 1.000–1.017 |
| standard-input | 1.527 | 1.790 | 14.69% | 1.17× | -4.14% | 0.970–1.078 |
| tree-one-thread | 0.955 | 1.036 | 7.86% | 1.09× | -0.66% | 0.935–1.056 |
| tree-four-threads | 0.965 | 1.029 | 6.25% | 1.07× | 0.49% | 0.957–1.048 |
| tree-sparse-one-thread | 2.263 | 2.526 | 10.39% | 1.12× | 0.91% | 0.987–1.007 |
| tree-sparse-four-threads | 1.477 | 1.662 | 11.18% | 1.13× | -1.23% | 0.998–1.033 |
| tree-sparse-line-count | 1.463 | 1.639 | 10.78% | 1.12× | -0.20% | 0.991–1.030 |
| tree-sparse-file-list | 1.002 | 1.053 | 4.83% | 1.05× | -0.97% | 0.986–1.030 |
| tree-dense-one-thread | 58.523 | 60.768 | 3.69% | 1.04× | -12.62% | 1.029–1.164 |
| tree-dense-four-threads | 55.931 | 58.720 | 4.75% | 1.05× | 3.61% | 0.939–1.035 |
| repo-fn-output | 1.825 | 1.917 | 4.83% | 1.05× | -2.03% | 0.978–1.065 |
| repo-fn-file-list | 1.301 | 1.281 | -1.53% | 0.98× | -5.36% | 1.009–1.099 |
| repo-fn-line-count | 1.417 | 1.572 | 9.91% | 1.11× | -2.36% | 1.000–1.078 |
| kujo-source-tree | 1.502 | 1.539 | 2.41% | 1.02× | -4.27% | 0.988–1.066 |
| tree-compressed-gzip | 1.461 | 1.981 | 26.28% | 1.36× | -9.09% | 0.974–1.186 |
| tree-compressed-zstd | 1.144 | 1.249 | 8.39% | 1.09× | -3.18% | 0.979–1.098 |
| fixed-pattern-file-1000 | 0.740 | 2.253 | 67.17% | 3.05× | 1.33% | 0.952–1.146 |
| fixed-pattern-file-10000 | 1.488 | 6.220 | 76.08% | 4.18× | -2.24% | 0.998–1.057 |
| source-tree-file-list | 1.232 | 1.329 | 7.30% | 1.08× | -4.54% | 1.014–1.080 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 1.060 | 1.006 | 1.126 | 0.904–0.988 |
| tree-sparse-one-thread | 2.926 | 2.411 | 2.851 | 0.809–0.876 |
| tree-sparse-four-threads | 1.706 | 1.538 | 1.734 | 0.880–0.936 |
| tree-sparse-line-count | 1.726 | 1.513 | 1.829 | 0.848–0.989 |
| kujo-source-tree | 1.698 | 1.625 | 1.818 | 0.913–1.002 |
| source-tree-file-list | 1.358 | 1.223 | 1.445 | 0.879–0.958 |
| tree-dense-four-threads | 55.724 | 58.639 | 57.551 | 0.969–1.080 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 119.321 | 17.349 |
| regular | kujo-rg | 119.350 | 16.806 |
| regular | bgrep | 125.192 | 21.579 |
| tmpfs | prior-kujo-rg | 10.380 | 10.270 |
| tmpfs | kujo-rg | 10.349 | 10.282 |
| tmpfs | bgrep | 15.243 | 15.163 |
| discard | prior-kujo-rg | 4.467 | 4.425 |
| discard | kujo-rg | 4.468 | 4.422 |
| discard | bgrep | 9.404 | 9.366 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 1.779 | 1.861 | 1.944 |
| large-no-match | 1.812 | 1.835 | 2.129 |
| large-regex | 2.136 | 2.177 | 2.407 |
| common-prefixed-output | 16.557 | 16.544 | 21.369 |
| tree-one-thread | 0.772 | 0.782 | 0.839 |
| tree-four-threads | 1.392 | 1.402 | 1.437 |
| tree-sparse-one-thread | 2.109 | 2.137 | 2.412 |
| tree-sparse-four-threads | 3.439 | 3.406 | 3.862 |
| tree-sparse-line-count | 3.540 | 3.548 | 3.946 |
| tree-dense-one-thread | 7.082 | 7.434 | 9.357 |
| tree-dense-four-threads | 11.124 | 11.157 | 9.443 |
| repo-fn-output | 2.934 | 2.957 | 2.962 |
| repo-fn-file-list | 1.698 | 1.720 | 1.687 |
| kujo-source-tree | 1.268 | 1.301 | 1.324 |
| tree-compressed-zstd | 1.577 | 1.588 | 0.931 |
| source-tree-file-list | 0.961 | 0.997 | 1.099 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.454 | 0.488 | 0.882 | 0.876 | 0.487 | 1.044 | 0.327 |
| large-literal | 1.599 | 1.636 | 2.341 | 2.377 | 1.650 | 2.556 | 3.422 |
| large-no-match | 1.356 | 1.430 | 2.095 | 2.120 | 1.681 | 2.320 | 4.732 |
| large-literals | 1.743 | 1.770 | 2.500 | 2.502 | 1.882 | 3.158 | 4.583 |
| large-regex | 1.763 | 1.781 | 2.570 | 2.557 | 1.958 | 2.549 | 1.438 |
| common-count-lines | 1.662 | 1.756 | 2.439 | 2.488 | 4.964 | 10.661 | 5.964 |
| common-output | 62.337 | 65.573 | 62.864 | 65.971 | 66.015 | 75.277 | 68.470 |
| common-prefixed-output | 129.278 | 129.469 | 129.331 | 129.458 | 137.174 | 157.220 | 149.311 |
| standard-input | 1.466 | 1.527 | 2.229 | 2.264 | 1.790 | 2.572 | 3.221 |
| tree-one-thread | 0.949 | 0.955 | 1.382 | 1.396 | 1.036 | 2.014 | 0.890 |
| tree-four-threads | 0.970 | 0.965 | 1.377 | 1.419 | 1.029 | 2.415 | — |
| tree-sparse-one-thread | 2.284 | 2.263 | 2.698 | 2.707 | 2.526 | 3.259 | 2.310 |
| tree-sparse-four-threads | 1.459 | 1.477 | 1.910 | 1.909 | 1.662 | 3.448 | — |
| tree-sparse-line-count | 1.460 | 1.463 | 1.909 | 1.900 | 1.639 | 3.606 | — |
| tree-sparse-file-list | 0.992 | 1.002 | 1.399 | 1.402 | 1.053 | 2.586 | — |
| tree-dense-one-thread | 51.963 | 58.523 | 56.643 | 60.324 | 60.768 | 65.524 | 65.092 |
| tree-dense-four-threads | 58.028 | 55.931 | 59.346 | 58.801 | 58.720 | 61.690 | — |
| repo-fn-output | 1.788 | 1.825 | 2.479 | 2.483 | 1.917 | 6.439 | 8.735 |
| repo-fn-file-list | 1.234 | 1.301 | 1.825 | 1.854 | 1.281 | 6.029 | 1.180 |
| repo-fn-line-count | 1.384 | 1.417 | 2.118 | 2.040 | 1.572 | 6.264 | — |
| kujo-source-tree | 1.441 | 1.502 | 2.021 | 2.074 | 1.539 | 4.513 | — |
| tree-compressed-gzip | 1.339 | 1.461 | 2.013 | 2.090 | 1.981 | 9.020 | — |
| tree-compressed-zstd | 1.109 | 1.144 | 1.749 | 1.748 | 1.249 | 10.744 | — |
| fixed-pattern-file-1000 | 0.750 | 0.740 | 1.319 | 1.242 | 2.253 | 4.092 | 0.853 |
| fixed-pattern-file-10000 | 1.455 | 1.488 | 2.099 | 2.113 | 6.220 | 10.862 | 4.261 |
| source-tree-file-list | 1.179 | 1.232 | 1.739 | 1.742 | 1.329 | 1.731 | 1.380 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review found no blocking issues. All 83 local macOS x64 search harness tests passed, including anchor
order, split matches, file windows and binary offsets. The general
walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-qualify-sibling-path-reuse-and-worker-wakeups-001`.

- [Raw standard CI benchmark](evidence/sibling-paths-linux.json)
- [Raw controls and traces](evidence/sibling-paths-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
