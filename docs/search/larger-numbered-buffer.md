# Larger numbered output buffer

[CI run 50048652959](https://github.com/kujolang/kujo/actions/runs/50048652959) compared
optimized `4ce9ebdf0840b4a7cc0c83b0c059842bc935f8da` with `f01504a5dd9cd510b29c0f885bc588c0f4fc8a7c` on one Linux x64 runner
(INTEL(R) XEON(R) PLATINUM 8573C). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 13/17 |
| New Kujo rg | 23/26 | 26/26 | 13/17 |
| Prior kujo grep | 7/26 | 24/26 | 10/17 |
| New kujo grep | 7/26 | 24/26 | 10/17 |

Kujo rg gained `repo-fn-output` and lost `tree-four-threads`, `repo-fn-file-list`, `tree-compressed-zstd` against Blood
on this runner. Blood led or tied on `tree-four-threads`, `repo-fn-file-list`, `tree-compressed-zstd`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.139 | 2.986 | 3.628 |
| large-no-match | 2.637 | 2.580 | 3.504 |
| large-regex | 3.220 | 3.141 | 3.990 |
| common-count-lines | 3.466 | 3.526 | 9.646 |
| repo-fn-output | 4.855 | 4.666 | 4.794 |
| repo-fn-file-list | 2.437 | 2.500 | 2.462 |
| tree-compressed-zstd | 2.144 | 2.221 | 2.193 |
| tree-four-threads | 2.077 | 2.103 | 2.085 |

## Changes under test

The [medium read and block split experiment](numbered-output-blocks.md)
was removed while retaining short write, sink failure and read boundary
tests. This change isolates a 1 MiB buffer for redirected numbered and
byte-offset output versus the original 512 KiB. One outer buffer is
allocated per CLI invocation. No changes to pipe, terminal or worker
spool budgets. No new dependencies or external integration changes.

## Same-runner repeatability

The primary score is always the first suite. Two additional complete runs
use the same pinned binaries, arguments, environment, sample counts and
output checks. Percentages use unrounded medians from each run. The
last column is the median of three savings, never the best trial.
The separate walker experiment does not count toward these scores.

Rejected. Standalone scores were 23, 24 and 25 against Blood. Both
previous output losses became wins on all three passes. The prior Kujo
build also won those workloads and was faster in all six comparisons.
Dense single-worker output went from 29 writes to 15, prefixed output
from 64 to 32. The larger buffer did not earn back its extra memory.
Repository listing lost all three passes. File-list mode does not use
the larger buffer. The main comparison cannot attribute this to I/O size.

| Case | Primary Kujo rg ms | Primary Blood ms | Saved 1 | Saved 2 | Saved 3 | Median saving |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.932 | 0.960 | 2.96% | 1.95% | 3.88% | 2.96% |
| large-literal | 2.986 | 3.628 | 17.69% | 13.24% | 11.33% | 13.24% |
| large-no-match | 2.580 | 3.504 | 26.37% | 25.21% | 26.36% | 26.36% |
| large-literals | 3.298 | 3.996 | 17.46% | 19.41% | 17.89% | 17.89% |
| large-regex | 3.141 | 3.990 | 21.27% | 20.73% | 22.77% | 21.27% |
| common-count-lines | 3.526 | 9.646 | 63.45% | 62.76% | 62.36% | 62.76% |
| common-output | 80.659 | 86.390 | 6.63% | 8.90% | 8.37% | 8.37% |
| common-prefixed-output | 165.943 | 201.823 | 17.78% | 4.29% | 3.68% | 4.29% |
| standard-input | 2.780 | 3.722 | 25.32% | 23.05% | 23.23% | 23.23% |
| tree-one-thread | 1.894 | 1.952 | 3.01% | -1.15% | 2.37% | 2.37% |
| tree-four-threads | 2.103 | 2.085 | -0.84% | 0.44% | 0.29% | 0.29% |
| tree-sparse-one-thread | 4.595 | 4.950 | 7.16% | 5.52% | 4.99% | 5.52% |
| tree-sparse-four-threads | 3.140 | 3.382 | 7.16% | 7.30% | 7.73% | 7.30% |
| tree-sparse-line-count | 3.152 | 3.376 | 6.64% | 7.45% | 8.75% | 7.45% |
| tree-sparse-file-list | 2.029 | 2.151 | 5.69% | 3.69% | 4.60% | 4.60% |
| tree-dense-one-thread | 74.278 | 77.448 | 4.09% | 3.44% | 3.98% | 3.98% |
| tree-dense-four-threads | 74.639 | 76.954 | 3.01% | 3.60% | 1.95% | 3.01% |
| repo-fn-output | 4.666 | 4.794 | 2.67% | 2.12% | 8.17% | 2.67% |
| repo-fn-file-list | 2.500 | 2.462 | -1.55% | -0.72% | -3.08% | -1.55% |
| repo-fn-line-count | 2.792 | 3.015 | 7.41% | 7.27% | 6.57% | 7.27% |
| kujo-source-tree | 2.892 | 3.013 | 4.04% | 4.02% | 3.47% | 4.02% |
| tree-compressed-gzip | 2.714 | 3.617 | 24.97% | 23.16% | 25.03% | 24.97% |
| tree-compressed-zstd | 2.221 | 2.193 | -1.27% | 3.60% | 2.30% | 2.30% |
| fixed-pattern-file-1000 | 1.425 | 4.127 | 65.47% | 63.76% | 66.09% | 65.47% |
| fixed-pattern-file-10000 | 2.737 | 12.290 | 77.73% | 77.42% | 77.43% | 77.43% |
| source-tree-file-list | 2.475 | 2.716 | 8.88% | 7.29% | 8.94% | 8.88% |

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
| repo-fn-output | 390 / 17 | 390 / 17 | 4 / 205 |
| repo-fn-file-list | 4 / 184 | 4 / 184 | 4 / 174 |
| tree-compressed-zstd | 84 / 15 | 84 / 15 | 4 / 122 |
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
| startup | 0.932 | 0.960 | 2.96% | 1.03× | -1.41% | 0.957–1.051 |
| large-literal | 2.986 | 3.628 | 17.69% | 1.21× | 4.87% | 0.721–1.124 |
| large-no-match | 2.580 | 3.504 | 26.37% | 1.36× | 2.13% | 0.962–1.035 |
| large-literals | 3.298 | 3.996 | 17.46% | 1.21× | 1.30% | 0.962–1.015 |
| large-regex | 3.141 | 3.990 | 21.27% | 1.27× | 2.43% | 0.949–1.057 |
| common-count-lines | 3.526 | 9.646 | 63.45% | 2.74× | -1.74% | 0.936–1.101 |
| common-output | 80.659 | 86.390 | 6.63% | 1.07× | -1.36% | 0.992–1.040 |
| common-prefixed-output | 165.943 | 201.823 | 17.78% | 1.22× | -0.21% | 0.988–2.639 |
| standard-input | 2.780 | 3.722 | 25.32% | 1.34× | 1.65% | 0.964–1.012 |
| tree-one-thread | 1.894 | 1.952 | 3.01% | 1.03× | 1.86% | 0.957–1.014 |
| tree-four-threads | 2.103 | 2.085 | -0.84% | 0.99× | -1.25% | 0.971–1.041 |
| tree-sparse-one-thread | 4.595 | 4.950 | 7.16% | 1.08× | -1.22% | 0.989–1.034 |
| tree-sparse-four-threads | 3.140 | 3.382 | 7.16% | 1.08× | -0.71% | 0.995–1.044 |
| tree-sparse-line-count | 3.152 | 3.376 | 6.64% | 1.07× | 0.21% | 0.985–1.026 |
| tree-sparse-file-list | 2.029 | 2.151 | 5.69% | 1.06× | -0.54% | 0.973–1.053 |
| tree-dense-one-thread | 74.278 | 77.448 | 4.09% | 1.04× | -1.31% | 1.004–1.028 |
| tree-dense-four-threads | 74.639 | 76.954 | 3.01% | 1.03× | -0.34% | 0.991–1.017 |
| repo-fn-output | 4.666 | 4.794 | 2.67% | 1.03× | 3.89% | 0.812–1.164 |
| repo-fn-file-list | 2.500 | 2.462 | -1.55% | 0.98× | -2.61% | 0.969–1.067 |
| repo-fn-line-count | 2.792 | 3.015 | 7.41% | 1.08× | -0.25% | 0.971–1.042 |
| kujo-source-tree | 2.892 | 3.013 | 4.04% | 1.04× | 0.63% | 0.945–1.049 |
| tree-compressed-gzip | 2.714 | 3.617 | 24.97% | 1.33× | 0.72% | 0.960–1.036 |
| tree-compressed-zstd | 2.221 | 2.193 | -1.27% | 0.99× | -3.58% | 1.017–1.131 |
| fixed-pattern-file-1000 | 1.425 | 4.127 | 65.47% | 2.90× | -2.02% | 0.964–1.052 |
| fixed-pattern-file-10000 | 2.737 | 12.290 | 77.73% | 4.49× | -0.29% | 0.971–1.023 |
| source-tree-file-list | 2.475 | 2.716 | 8.88% | 1.10× | -0.45% | 0.968–1.025 |

## Same-binary walker control

A separate invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.119 | 2.001 | 2.122 | 0.903–0.960 |
| tree-sparse-one-thread | 5.417 | 4.586 | 4.918 | 0.834–0.866 |
| tree-sparse-four-threads | 3.441 | 3.154 | 3.513 | 0.880–0.964 |
| tree-sparse-line-count | 3.544 | 3.236 | 3.567 | 0.868–0.965 |
| kujo-source-tree | 3.230 | 3.047 | 3.275 | 0.914–0.997 |
| source-tree-file-list | 2.622 | 2.521 | 2.778 | 0.954–0.989 |
| tree-dense-four-threads | 74.650 | 75.280 | 77.736 | 0.993–1.044 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 153.966 | 30.089 |
| regular | kujo-rg | 157.775 | 31.116 |
| regular | bgrep | 164.016 | 39.248 |
| tmpfs | prior-kujo-rg | 19.379 | 19.188 |
| tmpfs | kujo-rg | 20.135 | 19.958 |
| tmpfs | bgrep | 27.806 | 27.626 |
| discard | prior-kujo-rg | 7.120 | 7.049 |
| discard | kujo-rg | 7.255 | 7.159 |
| discard | bgrep | 15.553 | 15.455 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.941 | 3.989 | 4.112 |
| large-no-match | 2.464 | 2.466 | 3.252 |
| large-regex | 2.910 | 2.917 | 3.625 |
| common-prefixed-output | 30.373 | 31.684 | 38.823 |
| tree-one-thread | 1.686 | 1.682 | 1.780 |
| tree-four-threads | 3.185 | 3.225 | 3.226 |
| tree-sparse-one-thread | 4.360 | 4.351 | 4.750 |
| tree-sparse-four-threads | 7.806 | 7.795 | 8.253 |
| tree-sparse-line-count | 7.978 | 8.080 | 8.619 |
| tree-dense-one-thread | 13.667 | 14.384 | 17.449 |
| tree-dense-four-threads | 22.242 | 22.225 | 17.895 |
| repo-fn-output | 6.336 | 6.400 | 6.249 |
| repo-fn-file-list | 3.917 | 3.880 | 3.732 |
| kujo-source-tree | 2.569 | 2.614 | 2.738 |
| tree-compressed-zstd | 3.252 | 3.233 | 1.850 |
| source-tree-file-list | 2.217 | 2.208 | 2.422 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 0.919 | 0.932 | 1.888 | 1.898 | 0.960 | 1.932 | 0.640 |
| large-literal | 3.139 | 2.986 | 4.443 | 4.511 | 3.628 | 4.859 | 6.150 |
| large-no-match | 2.637 | 2.580 | 3.691 | 3.719 | 3.504 | 3.895 | 8.338 |
| large-literals | 3.342 | 3.298 | 4.465 | 4.517 | 3.996 | 5.568 | 8.864 |
| large-regex | 3.220 | 3.141 | 4.351 | 4.386 | 3.990 | 4.309 | 2.713 |
| common-count-lines | 3.466 | 3.526 | 4.562 | 4.738 | 9.646 | 17.258 | 10.072 |
| common-output | 79.579 | 80.659 | 81.468 | 80.051 | 86.390 | 99.904 | 92.018 |
| common-prefixed-output | 165.592 | 165.943 | 169.723 | 167.775 | 201.823 | 203.778 | 202.212 |
| standard-input | 2.826 | 2.780 | 3.912 | 3.890 | 3.722 | 4.680 | 5.952 |
| tree-one-thread | 1.929 | 1.894 | 2.813 | 2.852 | 1.952 | 3.763 | 1.693 |
| tree-four-threads | 2.077 | 2.103 | 3.097 | 3.141 | 2.085 | 5.186 | — |
| tree-sparse-one-thread | 4.540 | 4.595 | 5.703 | 5.731 | 4.950 | 6.507 | 4.604 |
| tree-sparse-four-threads | 3.118 | 3.140 | 4.193 | 4.197 | 3.382 | 5.889 | — |
| tree-sparse-line-count | 3.159 | 3.152 | 4.177 | 4.184 | 3.376 | 6.590 | — |
| tree-sparse-file-list | 2.018 | 2.029 | 3.013 | 3.031 | 2.151 | 3.920 | — |
| tree-dense-one-thread | 73.317 | 74.278 | 74.867 | 75.302 | 77.448 | 88.890 | 87.819 |
| tree-dense-four-threads | 74.387 | 74.639 | 76.154 | 76.674 | 76.954 | 80.058 | — |
| repo-fn-output | 4.855 | 4.666 | 5.888 | 5.786 | 4.794 | 11.281 | 15.237 |
| repo-fn-file-list | 2.437 | 2.500 | 3.591 | 3.578 | 2.462 | 9.229 | 2.312 |
| repo-fn-line-count | 2.785 | 2.792 | 3.921 | 3.985 | 3.015 | 9.526 | — |
| kujo-source-tree | 2.910 | 2.892 | 4.061 | 4.051 | 3.013 | 7.889 | — |
| tree-compressed-gzip | 2.734 | 2.714 | 3.825 | 3.925 | 3.617 | 15.101 | — |
| tree-compressed-zstd | 2.144 | 2.221 | 3.414 | 3.363 | 2.193 | 20.162 | — |
| fixed-pattern-file-1000 | 1.397 | 1.425 | 2.417 | 2.455 | 4.127 | 7.060 | 1.529 |
| fixed-pattern-file-10000 | 2.729 | 2.737 | 3.826 | 3.879 | 12.290 | 21.110 | 8.612 |
| source-tree-file-list | 2.464 | 2.475 | 3.529 | 3.574 | 2.716 | 3.420 | 2.683 |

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
checks and 4 advisory warnings. RunLedger receipt `2026-12-17-gpt-6-reduce-regular-numbered-output-write-count-001`.

- [Raw standard CI benchmark](evidence/larger-numbered-buffer-linux.json)
- [Raw controls and traces](evidence/larger-numbered-buffer-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
