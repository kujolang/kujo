# Linux directory scheduling and descriptor-relative traversal

[CI run 50183846989](https://github.com/kujolang/kujo/actions/runs/50183846989) compared
optimized `c8cb067e1cd228596eaefccdcc08c7ee714e8094` with `1b4a8f06d082370a37953629933ea789924e3ce8` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 24/26 | 26/26 | 14/17 |
| Candidate Kujo rg | 24/26 | 26/26 | 14/17 |
| Prior kujo grep | 3/26 | 24/26 | 10/17 |
| Candidate kujo grep | 5/26 | 22/26 | 10/17 |

Kujo rg gained `tree-dense-four-threads`, `tree-compressed-zstd` and lost `common-prefixed-output`, `tree-dense-one-thread` against Blood
on this runner. Blood led or tied on `common-prefixed-output`, `tree-dense-one-thread`.

| Workload | Prior Kujo rg ms | Candidate Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| tree-four-threads | 2.637 | 2.542 | 2.716 |
| tree-dense-one-thread | 22.575 | 26.889 | 25.434 |
| tree-dense-four-threads | 39.205 | 24.984 | 28.209 |
| startup | 1.334 | 1.330 | 1.365 |
| large-literal | 3.208 | 3.226 | 3.310 |
| large-no-match | 3.127 | 3.071 | 3.427 |
| large-regex | 3.648 | 3.710 | 3.955 |
| common-count-lines | 3.460 | 3.454 | 7.881 |
| repo-fn-output | 4.214 | 4.185 | 4.364 |
| repo-fn-file-list | 2.942 | 2.976 | 2.984 |
| tree-compressed-gzip | 3.005 | 2.992 | 3.898 |
| tree-compressed-zstd | 2.582 | 2.559 | 2.578 |
| tree-sparse-one-thread | 10.095 | 10.074 | 10.291 |

## Implementation and scope

The [previous build](serial-transfer-windows.md) is the paired baseline.
The repository listing workload finds files containing a literal with
`-l`. It reads file contents, unlike `--files`.

The [initial trial](https://github.com/kujolang/kujo/actions/runs/50178864988)
sampled the root in a separate directory read and assigned entire subtrees
to workers when it found at least two directories per thread. This helped
four-thread search by 1.80%, 2.64% and 0.57% against its paired baseline,
but hurt repository listing by 7.04%, 3.34% and 7.05%. The trial won
24/26 against Blood on all three passes. The baseline won 26/26 three
times on that runner. The repository trace showed one additional openat,
getdents64 and fstat with no reduction in reads.

The revised Linux walker uses the already buffered root listing when
discovering ignore rules. It considers up to 64 entries and keeps file
stealing on mixed roots where files equal or outnumber directories.
On sufficiently wide directory-heavy roots, workers receive the parent
ignore stack and enumerate their own subtrees. Streaming no-ignore roots
retain their bounded preview. Stdout identity is initialized once on
first handoff. Serial and parallel rule-free walks open child directories
relative to a live parent. Overlong paths retain full-path diagnostics.
File type validation, no-follow checks and live EOF probes remain enabled.

### Process-wide system calls in separate replays

The columns count openat, getdents64, fstat and read respectively.
Relative opens can shorten kernel path resolution without reducing call
counts. These traces do not time individual path components.

| Workload | Prior Kujo rg | Candidate Kujo rg | Blood |
| --- | --- | --- | --- |
| repo-fn-file-list | 189 / 28 / 162 / 184 | 189 / 28 / 162 / 184 | 195 / 28 / 0 / 174 |
| tree-four-threads | 213 / 26 / 192 / 201 | 213 / 26 / 193 / 201 | 217 / 26 / 0 / 198 |
| tree-sparse-one-thread | 1349 / 130 / 1281 / 2533 | 1349 / 130 / 1281 / 2533 | 1411 / 130 / 0 / 2530 |

### Dense serial output control

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 39.299 | 20.874 |
| regular | kujo-rg | 41.838 | 20.950 |
| regular | bgrep | 33.256 | 24.661 |
| tmpfs | prior-kujo-rg | 13.056 | 12.923 |
| tmpfs | kujo-rg | 13.046 | 12.920 |
| tmpfs | bgrep | 17.208 | 17.039 |
| discard | prior-kujo-rg | 4.373 | 4.280 |
| discard | kujo-rg | 4.390 | 4.280 |
| discard | bgrep | 8.394 | 8.248 |

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Standalone Kujo rg won 24, 25 and 22 of 26 against Blood. The paired
baseline won 24, 24 and 25. All three targeted workloads beat Blood
in every pass. Relative to the paired build, four-thread search saved
3.61%, 3.09% and 2.71%. Sparse serial saved 0.20%, −0.05% and 0.44%.
Repository listing saved −1.18%, −0.81% and 0.29%. Neither listing
nor sparse serial shows a repeatable improvement over prior Kujo.
Only line counting and the two large pattern files saved at least 50%
in every pass. Geometric mean savings against Blood were 16.85%,
17.48% and 12.71%. Dense single-thread output lost all three passes.

An [intermediate build](https://github.com/kujolang/kujo/actions/runs/50183688677)
scored 24, 24 and 23. Review found that disabling individual ignore
sources left the master ignore switch enabled, preventing streaming
roots from delegating subtrees. Both sparse parallel listing and
counting lost on all three passes there. The final build checks the
individual switches and tests streaming and buffered roots separately.
Different runners limit comparisons between builds across CI runs.

The [second qualification](subtree-rule-handoff-repeat.md) ran the same
revision and achieved 25, 24 and 24 wins. Across six passes, 22 workloads
always won. All losses involved output. In both dense serial controls
Kujo used less CPU than Blood but took longer on a regular file. Kujo
won both tmpfs controls. Prefixed output lost five scored passes but
won both separate regular-file replays. This is evidence of timing
sensitivity to the output destination and run conditions. It does not
identify a single cause or justify excluding any timed samples.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.330 | 1.365 | 2.59% | 2.62% | 2.37% | 2.59% |
| large-literal | 3.226 | 3.310 | 2.53% | 0.63% | 2.83% | 2.53% |
| large-no-match | 3.071 | 3.427 | 10.39% | 10.24% | 9.39% | 10.24% |
| large-literals | 3.558 | 3.772 | 5.67% | 7.38% | 7.51% | 7.38% |
| large-regex | 3.710 | 3.955 | 6.19% | 5.05% | 6.18% | 6.18% |
| common-count-lines | 3.454 | 7.881 | 56.17% | 56.06% | 56.25% | 56.17% |
| common-output | 27.850 | 32.028 | 13.04% | 2.05% | -14.72% | 2.05% |
| common-prefixed-output | 91.444 | 71.668 | -27.59% | 19.11% | -30.68% | -27.59% |
| standard-input | 3.201 | 3.679 | 13.01% | 11.11% | 13.79% | 13.01% |
| tree-one-thread | 2.911 | 2.974 | 2.10% | 1.07% | 1.15% | 1.15% |
| tree-four-threads | 2.542 | 2.716 | 6.40% | 5.68% | 6.33% | 6.33% |
| tree-sparse-one-thread | 10.074 | 10.291 | 2.11% | 2.34% | 2.57% | 2.34% |
| tree-sparse-four-threads | 5.021 | 5.231 | 4.02% | 3.74% | 3.87% | 3.87% |
| tree-sparse-line-count | 5.081 | 5.322 | 4.53% | 4.62% | 3.48% | 4.53% |
| tree-sparse-file-list | 2.477 | 2.613 | 5.20% | 6.85% | 4.88% | 5.20% |
| tree-dense-one-thread | 26.889 | 25.434 | -5.72% | -22.51% | -56.33% | -22.51% |
| tree-dense-four-threads | 24.984 | 28.209 | 11.43% | 18.52% | -59.33% | 11.43% |
| repo-fn-output | 4.185 | 4.364 | 4.10% | 6.46% | 6.61% | 6.46% |
| repo-fn-file-list | 2.976 | 2.984 | 0.27% | 1.28% | 1.55% | 1.28% |
| repo-fn-line-count | 3.265 | 3.707 | 11.94% | 10.86% | 10.72% | 10.86% |
| kujo-source-tree | 3.788 | 4.007 | 5.46% | 4.30% | 5.83% | 5.46% |
| tree-compressed-gzip | 2.992 | 3.898 | 23.26% | 22.90% | 21.84% | 22.90% |
| tree-compressed-zstd | 2.559 | 2.578 | 0.73% | 1.40% | 2.00% | 1.40% |
| fixed-pattern-file-1000 | 1.713 | 5.662 | 69.75% | 69.34% | 70.17% | 69.75% |
| fixed-pattern-file-10000 | 3.284 | 16.012 | 79.49% | 78.88% | 79.12% | 79.12% |
| source-tree-file-list | 3.355 | 3.555 | 5.64% | 5.02% | 5.55% | 5.55% |

## Read calls in the focused replay

Each cell reports process-wide pread64 / read calls from strace, including
startup. The two syscall types are separate. Repository file reads are
also classified by descriptor below. The profiling step now checks
tree-four-threads. The additional trace is outside the timed suite.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| tree-four-threads | 4 / 201 | 4 / 201 | 4 / 198 |
| tree-dense-one-thread | 124 / 7 | 124 / 7 | 4 / 50 |
| tree-dense-four-threads | 124 / 7 | 124 / 7 | 4 / 50 |
| large-literal | 72 / 5 | 72 / 5 | 4 / 70 |
| large-no-match | 72 / 5 | 72 / 5 | 4 / 70 |
| large-regex | 72 / 11 | 72 / 11 | 4 / 70 |
| repo-fn-output | 390 / 18 | 390 / 17 | 4 / 205 |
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
| startup | 1.330 | 1.365 | 2.59% | 1.03× | 0.29% | 0.962–1.025 |
| large-literal | 3.226 | 3.310 | 2.53% | 1.03× | -0.56% | 0.954–1.028 |
| large-no-match | 3.071 | 3.427 | 10.39% | 1.12× | 1.79% | 0.951–1.009 |
| large-literals | 3.558 | 3.772 | 5.67% | 1.06× | -0.47% | 0.970–1.025 |
| large-regex | 3.710 | 3.955 | 6.19% | 1.07× | -1.70% | 0.989–1.028 |
| common-count-lines | 3.454 | 7.881 | 56.17% | 2.28× | 0.17% | 0.960–1.037 |
| common-output | 27.850 | 32.028 | 13.04% | 1.15× | -15.20% | 0.637–1.292 |
| common-prefixed-output | 91.444 | 71.668 | -27.59% | 0.78× | -87.17% | 0.545–1.989 |
| standard-input | 3.201 | 3.679 | 13.01% | 1.15× | -0.86% | 0.980–1.049 |
| tree-one-thread | 2.911 | 2.974 | 2.10% | 1.02× | 1.35% | 0.974–1.003 |
| tree-four-threads | 2.542 | 2.716 | 6.40% | 1.07× | 3.61% | 0.702–0.989 |
| tree-sparse-one-thread | 10.074 | 10.291 | 2.11% | 1.02× | 0.20% | 0.986–1.008 |
| tree-sparse-four-threads | 5.021 | 5.231 | 4.02% | 1.04× | 0.16% | 0.988–1.004 |
| tree-sparse-line-count | 5.081 | 5.322 | 4.53% | 1.05× | -0.19% | 0.994–1.050 |
| tree-sparse-file-list | 2.477 | 2.613 | 5.20% | 1.05× | 0.28% | 0.980–1.024 |
| tree-dense-one-thread | 26.889 | 25.434 | -5.72% | 0.95× | -19.11% | 0.909–1.806 |
| tree-dense-four-threads | 24.984 | 28.209 | 11.43% | 1.13× | 36.27% | 0.506–1.836 |
| repo-fn-output | 4.185 | 4.364 | 4.10% | 1.04× | 0.70% | 0.964–1.005 |
| repo-fn-file-list | 2.976 | 2.984 | 0.27% | 1.00× | -1.18% | 1.001–1.019 |
| repo-fn-line-count | 3.265 | 3.707 | 11.94% | 1.14× | -0.52% | 0.981–1.019 |
| kujo-source-tree | 3.788 | 4.007 | 5.46% | 1.06× | -0.27% | 0.973–1.020 |
| tree-compressed-gzip | 2.992 | 3.898 | 23.26% | 1.30× | 0.46% | 0.969–1.079 |
| tree-compressed-zstd | 2.559 | 2.578 | 0.73% | 1.01× | 0.90% | 0.982–1.026 |
| fixed-pattern-file-1000 | 1.713 | 5.662 | 69.75% | 3.31× | -1.54% | 0.967–1.056 |
| fixed-pattern-file-10000 | 3.284 | 16.012 | 79.49% | 4.88× | 0.08% | 0.986–1.017 |
| source-tree-file-list | 3.355 | 3.555 | 5.64% | 1.06× | -0.85% | 0.989–1.035 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 2.963 | 2.931 | 3.020 | 0.963–1.007 |
| tree-four-threads | 2.557 | 2.463 | 2.635 | 0.943–0.984 |
| tree-one-thread | 3.137 | 2.888 | 2.968 | 0.910–0.929 |
| tree-sparse-one-thread | 11.460 | 10.072 | 10.333 | 0.866–0.886 |
| tree-sparse-four-threads | 5.438 | 4.993 | 5.189 | 0.811–0.929 |
| tree-sparse-line-count | 5.473 | 5.042 | 5.268 | 0.917–0.928 |
| kujo-source-tree | 3.946 | 3.713 | 3.915 | 0.928–0.954 |
| source-tree-file-list | 3.524 | 3.274 | 3.482 | 0.916–0.941 |
| tree-dense-four-threads | 26.646 | 43.942 | 26.759 | 0.914–2.033 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 82.111 | 44.945 |
| regular | kujo-rg | 89.497 | 45.029 |
| regular | bgrep | 94.437 | 54.316 |
| tmpfs | prior-kujo-rg | 27.154 | 26.957 |
| tmpfs | kujo-rg | 27.279 | 27.083 |
| tmpfs | bgrep | 36.126 | 35.967 |
| discard | prior-kujo-rg | 8.336 | 8.230 |
| discard | kujo-rg | 8.346 | 8.242 |
| discard | bgrep | 17.361 | 17.240 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | Candidate Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.466 | 3.509 | 3.558 |
| large-no-match | 3.360 | 3.367 | 3.615 |
| large-regex | 3.578 | 3.541 | 3.848 |
| common-prefixed-output | 44.659 | 45.181 | 55.333 |
| tree-one-thread | 2.724 | 2.733 | 2.826 |
| tree-four-threads | 4.560 | 4.275 | 4.383 |
| tree-sparse-one-thread | 9.775 | 9.726 | 10.050 |
| tree-sparse-four-threads | 14.330 | 14.333 | 14.537 |
| tree-sparse-line-count | 14.712 | 14.674 | 14.963 |
| tree-dense-one-thread | 20.422 | 20.488 | 24.314 |
| tree-dense-four-threads | 28.823 | 28.662 | 24.925 |
| repo-fn-output | 8.105 | 8.024 | 7.872 |
| repo-fn-file-list | 5.059 | 5.047 | 4.716 |
| kujo-source-tree | 3.535 | 3.552 | 3.732 |
| tree-compressed-gzip | 5.775 | 5.752 | 3.618 |
| tree-compressed-zstd | 4.057 | 4.101 | 2.368 |
| source-tree-file-list | 3.111 | 3.113 | 3.312 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | Candidate Kujo rg | Prior kujo grep | Candidate kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.334 | 1.330 | 2.538 | 2.527 | 1.365 | 2.429 | 0.935 |
| large-literal | 3.208 | 3.226 | 4.650 | 4.705 | 3.310 | 4.965 | 5.366 |
| large-no-match | 3.127 | 3.071 | 4.602 | 4.615 | 3.427 | 4.790 | 7.366 |
| large-literals | 3.541 | 3.558 | 4.919 | 4.968 | 3.772 | 5.869 | 8.985 |
| large-regex | 3.648 | 3.710 | 5.182 | 5.207 | 3.955 | 5.203 | 2.995 |
| common-count-lines | 3.460 | 3.454 | 4.918 | 4.936 | 7.881 | 22.771 | 10.925 |
| common-output | 24.175 | 27.850 | 32.298 | 27.630 | 32.028 | 54.699 | 53.097 |
| common-prefixed-output | 48.856 | 91.444 | 73.263 | 68.224 | 71.668 | 135.113 | 91.786 |
| standard-input | 3.173 | 3.201 | 4.737 | 4.758 | 3.679 | 5.024 | 5.346 |
| tree-one-thread | 2.951 | 2.911 | 4.194 | 4.227 | 2.974 | 6.261 | 2.635 |
| tree-four-threads | 2.637 | 2.542 | 3.939 | 3.906 | 2.716 | 6.040 | — |
| tree-sparse-one-thread | 10.095 | 10.074 | 11.411 | 11.390 | 10.291 | 13.380 | 10.465 |
| tree-sparse-four-threads | 5.029 | 5.021 | 6.310 | 6.295 | 5.231 | 8.187 | — |
| tree-sparse-line-count | 5.071 | 5.081 | 6.453 | 6.328 | 5.322 | 8.890 | — |
| tree-sparse-file-list | 2.484 | 2.477 | 3.688 | 3.746 | 2.613 | 5.446 | — |
| tree-dense-one-thread | 22.575 | 26.889 | 30.625 | 30.600 | 25.434 | 40.355 | 49.883 |
| tree-dense-four-threads | 39.205 | 24.984 | 40.322 | 43.796 | 28.209 | 43.365 | — |
| repo-fn-output | 4.214 | 4.185 | 5.625 | 5.548 | 4.364 | 12.032 | 13.561 |
| repo-fn-file-list | 2.942 | 2.976 | 4.321 | 4.314 | 2.984 | 11.071 | 2.995 |
| repo-fn-line-count | 3.248 | 3.265 | 4.683 | 4.638 | 3.707 | 11.487 | — |
| kujo-source-tree | 3.778 | 3.788 | 5.196 | 5.293 | 4.007 | 9.696 | — |
| tree-compressed-gzip | 3.005 | 2.992 | 4.406 | 4.304 | 3.898 | 19.699 | — |
| tree-compressed-zstd | 2.582 | 2.559 | 3.915 | 3.958 | 2.578 | 28.945 | — |
| fixed-pattern-file-1000 | 1.687 | 1.713 | 2.994 | 3.020 | 5.662 | 8.865 | 1.906 |
| fixed-pattern-file-10000 | 3.286 | 3.284 | 4.627 | 4.644 | 16.012 | 24.783 | 9.471 |
| source-tree-file-list | 3.326 | 3.355 | 4.655 | 4.781 | 3.555 | 4.575 | 3.477 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

Independent review identified a diagnostic issue for vanished subtrees.
The fix has a Linux regression test. All 93 local macOS x64 search
harness tests and 220 ignore library tests passed. Linux CI also
exercises wide and mixed roots. The general walker control passed
255 differential cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-accelerate-linux-listing-and-sparse-searches-using-descriptor-relative-traversal-001`.

- [Raw standard CI benchmark](evidence/subtree-rule-handoff-linux.json)
- [Raw controls and traces](evidence/subtree-rule-handoff-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
