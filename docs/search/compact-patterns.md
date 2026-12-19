# Compact pattern dictionaries and direct glob checks

[CI run 49864676611](https://github.com/kujolang/kujo/actions/runs/49864676611) compared
optimized `ec736cde0413715b3704350a2439d041ce0d3b7b` with `c174248600c1335832d9fbaa0ebb80c3282bb60d` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 22/26 | 26/26 | 13/17 |
| New Kujo rg | 24/26 | 26/26 | 14/17 |
| Prior kujo grep | 6/26 | 21/26 | 10/17 |
| New kujo grep | 6/26 | 20/26 | 10/17 |

Kujo rg gained `tree-sparse-one-thread`, `repo-fn-output` and lost none against Blood
on this runner. Blood led or tied on `large-literal`, `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.097 | 3.097 | 2.972 |
| tree-one-thread | 2.544 | 2.570 | 2.577 |
| common-prefixed-output | 159.412 | 161.610 | 162.431 |
| repo-fn-output | 3.701 | 3.610 | 3.640 |
| repo-fn-file-list | 2.577 | 2.552 | 2.543 |
| source-tree-file-list | 2.933 | 2.969 | 3.145 |
| tree-sparse-one-thread | 9.149 | 8.963 | 8.980 |
| tree-sparse-four-threads | 4.228 | 4.255 | 4.386 |
| tree-dense-four-threads | 70.202 | 71.781 | 73.483 |
| kujo-source-tree | 3.373 | 3.376 | 3.491 |

## Changes under test

Sorted pattern input retains first occurrence order without building a
second string table. The first inversion initializes the membership set
from previous distinct entries. Short equal-width dictionary suffixes
are stored inline, with identical key widths guaranteed by construction.
Larger suffixes keep the boxed representation.

Small sets of literal prefix or suffix checks use direct byte comparisons
for up to four affixes of up to 128 bytes. Longer or larger sets keep
the automaton. The [first trial](pattern-and-affix-preparation.md) also used a
two-byte count probe. This revision removed it because it had mixed
results. The count scanner, input reader, output buffering, scheduler,
worker settings and benchmarking methodology match the previous
26-win build. Commands, sinks and pass criteria are unchanged.

## Interpreting the measurements

The time saving is 100 × (1 − Kujo time / Blood time). A negative
value means a slowdown. A speedup of 1.5× saves 33.3% of elapsed time
and 2× saves 50%. Timing intervals below resample the 11 paired rounds
10,000 times, using Python Random seed 36120 per workload. These are
descriptive intervals without multiple comparison correction.

The earlier 26-win build won 22 cases on this runner. The new standalone
executable won 24. Across the 26 cases the geometric mean of Kujo/Blood
time ratios was 0.847, or 15.25% less elapsed time with equal weight per
case. Three cases reached 2×. Dense counting already had that advantage.
The separate walker control also gave the default executable 24 wins,
with losses on large literal and sparse single-thread search. Margins
below 1% were sensitive to run conditions.

Both pattern files improved over prior Kujo. In the local 10,000-pattern
test, sorting mattered. Sorted input fell from 22.352 to 16.197 ms,
shuffled input from 22.266 to 20.653 ms and duplicate-heavy input
from 14.782 to 14.695 ms. These gains do not generalize to ordinary
single-pattern searches.

Zstd and filtered source listing took 2.15% and 1.23% longer than prior
Kujo. Their nominal 95% intervals for new/prior time were above 1.
Those differences warrant repeat measurements before attributing them
to the changes. The results do not establish regression-free performance.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.126 | 1.170 | 3.77% | 1.04× | 1.34% | 0.954–1.026 |
| large-literal | 3.097 | 2.972 | -4.21% | 0.96× | -0.00% | 0.960–1.055 |
| large-no-match | 3.383 | 3.616 | 6.45% | 1.07× | -0.34% | 0.896–1.048 |
| large-literals | 3.335 | 3.509 | 4.95% | 1.05× | -0.03% | 0.974–1.020 |
| large-regex | 3.320 | 3.532 | 6.00% | 1.06× | 2.68% | 0.937–1.015 |
| common-count-lines | 3.312 | 6.922 | 52.15% | 2.09× | -2.98% | 0.989–1.186 |
| common-output | 74.802 | 79.607 | 6.04% | 1.06× | 1.08% | 0.975–1.038 |
| common-prefixed-output | 161.610 | 162.431 | 0.51% | 1.01× | -1.38% | 0.691–1.164 |
| standard-input | 3.071 | 3.461 | 11.28% | 1.13× | -0.77% | 0.985–1.036 |
| tree-one-thread | 2.570 | 2.577 | 0.27% | 1.00× | -1.04% | 1.000–1.034 |
| tree-four-threads | 2.232 | 2.258 | 1.18% | 1.01× | 0.73% | 0.973–1.008 |
| tree-sparse-one-thread | 8.963 | 8.980 | 0.19% | 1.00× | 2.04% | 0.963–7.113 |
| tree-sparse-four-threads | 4.255 | 4.386 | 2.98% | 1.03× | -0.65% | 0.997–1.015 |
| tree-sparse-line-count | 4.345 | 4.414 | 1.58% | 1.02× | -0.16% | 0.990–1.011 |
| tree-sparse-file-list | 2.134 | 2.206 | 3.27% | 1.03× | -1.37% | 0.986–1.019 |
| tree-dense-one-thread | 70.135 | 72.156 | 2.80% | 1.03× | 0.44% | 0.985–1.008 |
| tree-dense-four-threads | 71.781 | 73.483 | 2.32% | 1.02× | -2.25% | 0.999–1.034 |
| repo-fn-output | 3.610 | 3.640 | 0.82% | 1.01× | 2.48% | 0.694–1.005 |
| repo-fn-file-list | 2.552 | 2.543 | -0.38% | 1.00× | 0.95% | 0.970–1.006 |
| repo-fn-line-count | 2.807 | 2.982 | 5.85% | 1.06× | -0.34% | 0.990–1.010 |
| kujo-source-tree | 3.376 | 3.491 | 3.29% | 1.03× | -0.09% | 0.988–1.037 |
| tree-compressed-gzip | 2.831 | 3.403 | 16.83% | 1.20× | -2.02% | 0.973–1.117 |
| tree-compressed-zstd | 2.232 | 2.345 | 4.80% | 1.05× | -2.15% | 1.001–1.064 |
| fixed-pattern-file-1000 | 1.529 | 4.841 | 68.41% | 3.17× | 9.27% | 0.866–0.971 |
| fixed-pattern-file-10000 | 2.853 | 12.963 | 77.99% | 4.54× | 39.26% | 0.597–0.624 |
| source-tree-file-list | 2.969 | 3.145 | 5.59% | 1.06× | -1.23% | 1.003–1.018 |

## Supplementary local measurements

An isolated Intel macOS module harness compared optimized snapshots
from the prior and final builds. Three warmups preceded 21
alternating measurements. Commands ran end to end, including process
startup and capturing output. Exit codes, stderr and sorted records had
to agree. A second check used approximately 48 MiB per dictionary scan,
three warmups and 17 samples. These local tests use a different corpus
and are excluded from the CI score.

| Local sample | Before ms | Trial ms |
| --- | ---: | ---: |
| 1000-sorted | 13.532 | 12.952 |
| 1000-shuffled | 13.937 | 14.022 |
| 1000-duplicates | 13.065 | 13.121 |
| 10000-sorted | 22.352 | 16.197 |
| 10000-shuffled | 22.266 | 20.653 |
| 10000-duplicates | 14.782 | 14.695 |
| two-absent | 14.250 | 14.208 |
| two-frequent | 26.182 | 26.375 |
| two-false-positive | 19.852 | 19.641 |
| repo-list | 21.797 | 21.148 |
| repo-output | 22.594 | 22.125 |
| repo-count | 26.041 | 25.863 |
| absent | 28.105 | 29.088 |
| frequent | 196.718 | 198.332 |
| false-positive | 67.696 | 67.739 |
| sparse | 29.450 | 27.948 |
| late-false-positive | 27.883 | 28.461 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 3.017 | 2.779 | 2.883 | 0.907–0.961 |
| tree-sparse-one-thread | 11.193 | 10.003 | 9.996 | 0.881–0.904 |
| tree-sparse-four-threads | 5.256 | 4.822 | 5.009 | 0.900–0.932 |
| tree-sparse-line-count | 4.928 | 4.566 | 4.832 | 0.910–0.950 |
| kujo-source-tree | 3.992 | 3.753 | 3.887 | 0.926–0.981 |
| source-tree-file-list | 3.421 | 3.202 | 3.409 | 0.922–0.958 |
| tree-dense-four-threads | 70.278 | 70.695 | 72.194 | 0.983–1.056 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 147.964 | 40.300 |
| regular | kujo-rg | 149.773 | 40.250 |
| regular | bgrep | 153.914 | 46.112 |
| tmpfs | prior-kujo-rg | 25.734 | 25.472 |
| tmpfs | kujo-rg | 25.786 | 25.547 |
| tmpfs | bgrep | 31.603 | 31.365 |
| discard | prior-kujo-rg | 9.646 | 9.527 |
| discard | kujo-rg | 9.563 | 9.417 |
| discard | bgrep | 15.345 | 15.174 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.765 | 3.823 | 3.799 |
| common-prefixed-output | 40.085 | 40.391 | 45.855 |
| tree-one-thread | 2.377 | 2.375 | 2.446 |
| tree-sparse-one-thread | 9.454 | 9.473 | 9.783 |
| tree-sparse-four-threads | 12.238 | 12.256 | 12.290 |
| tree-sparse-line-count | 12.458 | 12.408 | 12.364 |
| tree-dense-one-thread | 18.502 | 18.527 | 20.927 |
| tree-dense-four-threads | 26.945 | 26.911 | 21.166 |
| repo-fn-output | 7.049 | 7.024 | 6.621 |
| repo-fn-file-list | 4.272 | 4.265 | 3.985 |
| kujo-source-tree | 3.336 | 3.360 | 3.470 |
| source-tree-file-list | 2.832 | 2.844 | 2.995 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.142 | 1.126 | 2.147 | 2.167 | 1.170 | 2.053 | 0.800 |
| large-literal | 3.097 | 3.097 | 4.514 | 4.518 | 2.972 | 4.389 | 4.985 |
| large-no-match | 3.371 | 3.383 | 4.802 | 4.946 | 3.616 | 4.393 | 7.096 |
| large-literals | 3.334 | 3.335 | 4.777 | 4.768 | 3.509 | 5.210 | 7.950 |
| large-regex | 3.411 | 3.320 | 4.940 | 4.943 | 3.532 | 4.432 | 2.756 |
| common-count-lines | 3.217 | 3.312 | 4.864 | 4.647 | 6.922 | 15.506 | 8.617 |
| common-output | 75.617 | 74.802 | 77.296 | 77.268 | 79.607 | 95.542 | 89.379 |
| common-prefixed-output | 159.412 | 161.610 | 158.630 | 159.834 | 162.431 | 196.021 | 189.845 |
| standard-input | 3.047 | 3.071 | 4.521 | 4.607 | 3.461 | 4.570 | 5.049 |
| tree-one-thread | 2.544 | 2.570 | 3.680 | 3.712 | 2.577 | 5.420 | 2.331 |
| tree-four-threads | 2.248 | 2.232 | 3.422 | 3.479 | 2.258 | 5.701 | — |
| tree-sparse-one-thread | 9.149 | 8.963 | 10.091 | 10.330 | 8.980 | 11.826 | 9.245 |
| tree-sparse-four-threads | 4.228 | 4.255 | 5.526 | 5.435 | 4.386 | 7.861 | — |
| tree-sparse-line-count | 4.338 | 4.345 | 5.553 | 5.546 | 4.414 | 7.382 | — |
| tree-sparse-file-list | 2.105 | 2.134 | 3.206 | 3.260 | 2.206 | 3.921 | — |
| tree-dense-one-thread | 70.444 | 70.135 | 72.565 | 72.712 | 72.156 | 86.159 | 82.939 |
| tree-dense-four-threads | 70.202 | 71.781 | 71.957 | 72.878 | 73.483 | 76.165 | — |
| repo-fn-output | 3.701 | 3.610 | 5.074 | 5.134 | 3.640 | 10.198 | 11.891 |
| repo-fn-file-list | 2.577 | 2.552 | 3.909 | 3.848 | 2.543 | 9.521 | 2.667 |
| repo-fn-line-count | 2.798 | 2.807 | 4.165 | 4.081 | 2.982 | 9.769 | — |
| kujo-source-tree | 3.373 | 3.376 | 4.667 | 4.680 | 3.491 | 8.357 | — |
| tree-compressed-gzip | 2.775 | 2.831 | 4.152 | 3.989 | 3.403 | 16.973 | — |
| tree-compressed-zstd | 2.185 | 2.232 | 3.610 | 3.646 | 2.345 | 24.499 | — |
| fixed-pattern-file-1000 | 1.685 | 1.529 | 2.942 | 2.779 | 4.841 | 7.502 | 1.682 |
| fixed-pattern-file-10000 | 4.697 | 2.853 | 6.042 | 4.219 | 12.963 | 20.264 | 8.773 |
| source-tree-file-list | 2.933 | 2.969 | 4.199 | 4.188 | 3.145 | 4.019 | 3.129 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 251 | 0 | 0 | success |
| linux-x64 | 251 | 0 | 0 | success |
| macos-arm64 | 238 | 0 | 1 | success |
| macos-x64 | 238 | 0 | 1 | success |
| windows-x64 | 234 | 0 | 3 | success |

The local search harness passed 71 tests. The vendored globset library
passed 356 tests, including overlapping affixes on each side of the
cutoff. New differential fixtures cover CRLF word lists, first occurrence
ordering, Unicode literal counts and recursive overrides. The general
walker control passed 251 cases. Independent review
checked byte coverage, fixed-width padding, stable order and affix matching.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-measure-native-search-pattern-preparation-and-repository-traversal-savings-001`.

- [Raw standard CI benchmark](evidence/compact-patterns-linux.json)
- [Raw controls and traces](evidence/compact-patterns-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
