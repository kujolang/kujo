# Native search pattern preparation and affix matching

[CI run 49858465205](https://github.com/kujolang/kujo/actions/runs/49858465205) compared
optimized `c4d4a685180bb9882304f715ae1bfd42665e2c6f` with `c174248600c1335832d9fbaa0ebb80c3282bb60d` on one Linux x64 runner
(AMD EPYC 7763 64-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 25/26 | 26/26 | 13/17 |
| New Kujo rg | 24/26 | 25/26 | 14/17 |
| Prior kujo grep | 5/26 | 24/26 | 9/17 |
| New kujo grep | 7/26 | 23/26 | 10/17 |

Kujo rg gained none and lost `common-prefixed-output` against Blood
on this runner. Blood led or tied on `large-literal`, `common-prefixed-output`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.859 | 3.864 | 3.835 |
| tree-one-thread | 3.057 | 3.039 | 3.088 |
| common-prefixed-output | 63.552 | 85.494 | 71.684 |
| repo-fn-output | 4.485 | 4.514 | 4.720 |
| repo-fn-file-list | 3.076 | 3.090 | 3.182 |
| source-tree-file-list | 3.685 | 3.713 | 3.894 |
| tree-sparse-one-thread | 10.752 | 10.683 | 10.890 |
| tree-sparse-four-threads | 5.296 | 5.314 | 5.498 |
| tree-dense-four-threads | 24.541 | 40.065 | 44.651 |
| kujo-source-tree | 4.173 | 4.202 | 4.385 |

## Changes under test

Sorted pattern input retains first occurrence order without building a
second string table. The first inversion initializes the membership set
from previous distinct entries. Short equal-width dictionary suffixes
are stored inline, with identical key widths guaranteed by construction.
Larger suffixes keep the boxed representation.

Small sets of literal prefix or suffix checks use direct byte comparisons
for up to four affixes of up to 128 bytes. Longer or larger sets keep
the automaton. The first trial also probes for NUL and up to two required
bytes when counting small groups of literals. Every covered expression
must contain at least one probe byte. Partial lines are still joined and
searched. Benchmark scenarios, timing, comparison tools, worker settings,
sinks and pass criteria remain unchanged.

## Interpreting the measurements

The time saving is 100 × (1 − Kujo time / Blood time). A negative
value means a slowdown. A speedup of 1.5× saves 33.3% of elapsed time
and 2× saves 50%. Timing intervals below resample the 11 paired rounds
10,000 times, using Python Random seed 36120 per workload. These are
descriptive intervals without multiple comparison correction.

The largest gain over the existing executable was the 10,000-pattern
case at 40.20% less time. The paired intervals for both pattern-file
cases excluded parity. The other 24 intervals included parity. The two
standalone losses to Blood were large literal and prefixed output.
The separate focused replay reversed both results. The primary suite
remains authoritative.

The two-anchor count change did not justify its complexity. It saved
4.26% in the large multiple-literal scenario, but its paired interval
included parity. Late false candidates on the larger local input took
29.110 ms versus 27.792 ms before. The [follow-up](compact-patterns.md)
removes this change and retains the regression fixtures.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.409 | 1.460 | 3.52% | 1.04× | 2.82% | 0.951–1.012 |
| large-literal | 3.864 | 3.835 | -0.77% | 0.99× | -0.13% | 0.949–1.053 |
| large-no-match | 3.815 | 4.093 | 6.79% | 1.07× | -0.15% | 0.955–1.035 |
| large-literals | 3.914 | 4.144 | 5.56% | 1.06× | 4.26% | 0.905–1.005 |
| large-regex | 4.212 | 4.361 | 3.43% | 1.04× | -0.18% | 0.968–1.032 |
| common-count-lines | 4.154 | 8.558 | 51.46% | 2.06× | -0.75% | 0.990–1.045 |
| common-output | 26.120 | 44.332 | 41.08% | 1.70× | -3.80% | 0.664–1.409 |
| common-prefixed-output | 85.494 | 71.684 | -19.27% | 0.84× | -34.53% | 0.831–1.847 |
| standard-input | 3.911 | 4.369 | 10.47% | 1.12× | -1.19% | 0.943–1.032 |
| tree-one-thread | 3.039 | 3.088 | 1.57% | 1.02× | 0.58% | 0.974–1.030 |
| tree-four-threads | 2.769 | 2.822 | 1.86% | 1.02× | 0.28% | 0.958–1.037 |
| tree-sparse-one-thread | 10.683 | 10.890 | 1.90% | 1.02× | 0.64% | 0.984–1.008 |
| tree-sparse-four-threads | 5.314 | 5.498 | 3.33% | 1.03× | -0.35% | 0.995–1.029 |
| tree-sparse-line-count | 5.327 | 5.570 | 4.36% | 1.05× | 0.03% | 0.980–1.022 |
| tree-sparse-file-list | 2.647 | 2.773 | 4.55% | 1.05× | 0.75% | 0.967–1.002 |
| tree-dense-one-thread | 24.711 | 26.619 | 7.17% | 1.08× | -4.66% | 0.902–1.367 |
| tree-dense-four-threads | 40.065 | 44.651 | 10.27% | 1.11× | -63.25% | 0.596–1.941 |
| repo-fn-output | 4.514 | 4.720 | 4.36% | 1.05× | -0.64% | 0.969–1.027 |
| repo-fn-file-list | 3.090 | 3.182 | 2.88% | 1.03× | -0.46% | 0.978–1.044 |
| repo-fn-line-count | 3.523 | 3.928 | 10.32% | 1.12× | -1.20% | 0.982–1.051 |
| kujo-source-tree | 4.202 | 4.385 | 4.17% | 1.04× | -0.71% | 0.983–1.040 |
| tree-compressed-gzip | 3.411 | 4.039 | 15.55% | 1.18× | 2.14% | 0.945–1.006 |
| tree-compressed-zstd | 2.690 | 2.753 | 2.31% | 1.02× | 1.40% | 0.961–1.047 |
| fixed-pattern-file-1000 | 1.857 | 5.996 | 69.03% | 3.23× | 9.86% | 0.879–0.941 |
| fixed-pattern-file-10000 | 3.572 | 16.647 | 78.54% | 4.66× | 40.20% | 0.587–0.619 |
| source-tree-file-list | 3.713 | 3.894 | 4.65% | 1.05× | -0.76% | 0.976–1.052 |

## Supplementary local measurements

An isolated Intel macOS module harness compared optimized snapshots
from before and after the first trial. Three warmups preceded 21
alternating measurements. Commands ran end to end, including process
startup and capturing output. Exit codes, stderr and sorted records had
to agree. A second check used approximately 48 MiB per dictionary scan,
three warmups and 17 samples. These local tests use a different corpus
and are excluded from the CI score.

| Local sample | Before ms | Trial ms |
| --- | ---: | ---: |
| 1000-sorted | 13.346 | 13.253 |
| 1000-shuffled | 13.281 | 13.291 |
| 1000-duplicates | 12.966 | 13.050 |
| 10000-sorted | 23.655 | 16.618 |
| 10000-shuffled | 23.071 | 21.720 |
| 10000-duplicates | 14.756 | 15.129 |
| two-absent | 14.465 | 14.879 |
| two-frequent | 25.231 | 25.457 |
| two-false-positive | 18.524 | 19.662 |
| repo-list | 16.758 | 17.982 |
| repo-output | 20.217 | 19.918 |
| repo-count | 25.456 | 25.544 |
| absent | 24.798 | 24.672 |
| frequent | 194.409 | 197.638 |
| false-positive | 63.664 | 62.719 |
| sparse | 27.418 | 27.105 |
| late-false-positive | 27.792 | 29.110 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 3.449 | 3.142 | 3.316 | 0.890–0.941 |
| tree-sparse-one-thread | 11.885 | 10.556 | 10.667 | 0.878–0.899 |
| tree-sparse-four-threads | 5.615 | 5.208 | 5.479 | 0.892–0.946 |
| tree-sparse-line-count | 5.829 | 5.357 | 5.652 | 0.891–0.955 |
| kujo-source-tree | 4.496 | 4.228 | 4.469 | 0.934–0.993 |
| source-tree-file-list | 3.975 | 3.643 | 3.968 | 0.891–0.956 |
| tree-dense-four-threads | 26.510 | 42.788 | 27.328 | 0.530–1.791 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 82.561 | 49.315 |
| regular | kujo-rg | 83.659 | 48.995 |
| regular | bgrep | 97.065 | 57.198 |
| tmpfs | prior-kujo-rg | 30.705 | 30.416 |
| tmpfs | kujo-rg | 30.508 | 30.225 |
| tmpfs | bgrep | 37.748 | 37.447 |
| discard | prior-kujo-rg | 11.379 | 11.187 |
| discard | kujo-rg | 11.184 | 11.023 |
| discard | bgrep | 18.529 | 18.331 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.780 | 3.807 | 3.860 |
| common-prefixed-output | 47.979 | 47.945 | 55.920 |
| tree-one-thread | 2.866 | 2.836 | 2.905 |
| tree-sparse-one-thread | 10.358 | 10.404 | 10.477 |
| tree-sparse-four-threads | 15.143 | 15.106 | 15.170 |
| tree-sparse-line-count | 15.394 | 15.233 | 15.659 |
| tree-dense-one-thread | 22.193 | 21.942 | 25.229 |
| tree-dense-four-threads | 32.165 | 31.983 | 25.320 |
| repo-fn-output | 8.935 | 8.885 | 8.348 |
| repo-fn-file-list | 5.292 | 5.362 | 5.010 |
| kujo-source-tree | 4.002 | 3.973 | 4.186 |
| source-tree-file-list | 3.336 | 3.379 | 3.595 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.450 | 1.409 | 2.783 | 2.812 | 1.460 | 2.610 | 0.979 |
| large-literal | 3.859 | 3.864 | 5.493 | 5.454 | 3.835 | 5.757 | 5.911 |
| large-no-match | 3.809 | 3.815 | 5.245 | 5.301 | 4.093 | 5.625 | 7.983 |
| large-literals | 4.088 | 3.914 | 5.630 | 5.478 | 4.144 | 6.487 | 9.533 |
| large-regex | 4.204 | 4.212 | 5.757 | 5.675 | 4.361 | 5.857 | 3.324 |
| common-count-lines | 4.123 | 4.154 | 5.590 | 5.641 | 8.558 | 23.194 | 11.638 |
| common-output | 25.164 | 26.120 | 26.528 | 26.888 | 44.332 | 54.796 | 53.560 |
| common-prefixed-output | 63.552 | 85.494 | 93.063 | 71.139 | 71.684 | 135.761 | 91.000 |
| standard-input | 3.865 | 3.911 | 5.476 | 5.436 | 4.369 | 5.815 | 6.018 |
| tree-one-thread | 3.057 | 3.039 | 4.442 | 4.489 | 3.088 | 6.494 | 2.696 |
| tree-four-threads | 2.777 | 2.769 | 4.235 | 4.268 | 2.822 | 6.358 | — |
| tree-sparse-one-thread | 10.752 | 10.683 | 12.273 | 12.219 | 10.890 | 14.269 | 11.105 |
| tree-sparse-four-threads | 5.296 | 5.314 | 6.866 | 6.708 | 5.498 | 9.162 | — |
| tree-sparse-line-count | 5.328 | 5.327 | 6.990 | 6.859 | 5.570 | 8.740 | — |
| tree-sparse-file-list | 2.667 | 2.647 | 4.102 | 4.166 | 2.773 | 4.704 | — |
| tree-dense-one-thread | 23.610 | 24.711 | 30.438 | 25.840 | 26.619 | 41.321 | 48.313 |
| tree-dense-four-threads | 24.541 | 40.065 | 25.855 | 38.598 | 44.651 | 30.067 | — |
| repo-fn-output | 4.485 | 4.514 | 6.047 | 6.094 | 4.720 | 12.454 | 13.782 |
| repo-fn-file-list | 3.076 | 3.090 | 4.638 | 4.719 | 3.182 | 11.642 | 3.128 |
| repo-fn-line-count | 3.481 | 3.523 | 5.063 | 5.037 | 3.928 | 11.934 | — |
| kujo-source-tree | 4.173 | 4.202 | 5.729 | 5.684 | 4.385 | 10.299 | — |
| tree-compressed-gzip | 3.486 | 3.411 | 4.956 | 5.043 | 4.039 | 20.654 | — |
| tree-compressed-zstd | 2.728 | 2.690 | 4.335 | 4.214 | 2.753 | 29.011 | — |
| fixed-pattern-file-1000 | 2.060 | 1.857 | 3.617 | 3.331 | 5.996 | 9.366 | 2.052 |
| fixed-pattern-file-10000 | 5.973 | 3.572 | 7.505 | 5.127 | 16.647 | 25.362 | 10.291 |
| source-tree-file-list | 3.685 | 3.713 | 5.178 | 5.212 | 3.894 | 5.089 | 3.791 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 251 | 0 | 0 | success |
| linux-x64 | 251 | 0 | 0 | success |
| macos-arm64 | — | — | — | cancelled |
| macos-x64 | 238 | 0 | 1 | success |
| windows-x64 | 234 | 0 | 3 | success |

GitHub could not assign a macOS ARM64 runner on either attempt for
this superseded trial. The follow-up build passed on that platform.
The local search harness passed 71 tests. The vendored globset library
passed 356 tests, including overlapping affixes on each side of the
cutoff. New differential fixtures cover CRLF word lists, first occurrence
ordering, Unicode literal counts and recursive overrides. The general
walker control passed 251 cases. Independent review
checked byte coverage, fixed-width padding, stable order and affix matching.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-measure-native-search-pattern-preparation-and-repository-traversal-savings-001`.

- [Raw standard CI benchmark](evidence/pattern-and-affix-preparation-linux.json)
- [Raw controls and traces](evidence/pattern-and-affix-preparation-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
