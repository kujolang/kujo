# Wide sparse probes and verified decompressed text

[CI run 49873160950](https://github.com/kujolang/kujo/actions/runs/49873160950) compared
optimized `3741b5938c63f4fe26a55c699ffac7daaa81cdf5` with `a23d4665a32e051721b0eb567f0c977127a4e314` on one Linux x64 runner
(AMD EPYC 9V74 80-Core Processor). Every tool ran the unchanged workload
and passed the output, stderr, and exit-status check before two warmups
and 11 interleaved timed samples. References were bgrep 0.1.7, pinned
ripgrep 16.0.0 (`669cb4c755db20b26c3af3d923c042ae224c7496`) with PCRE2, and GNU rgrep on the 17 equivalent cases.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 26/26 | 26/26 | 14/17 |
| New Kujo rg | 24/26 | 26/26 | 14/17 |
| Prior kujo grep | 6/26 | 21/26 | 10/17 |
| New kujo grep | 6/26 | 21/26 | 10/17 |

Kujo rg gained none and lost `repo-fn-output`, `repo-fn-file-list` against Blood
on this runner. Blood led or tied on `repo-fn-output`, `repo-fn-file-list`.

| Workload | Prior Kujo rg ms | New Kujo rg ms | Blood ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.415 | 3.465 | 3.489 |
| tree-compressed-zstd | 2.220 | 2.306 | 2.342 |
| tree-one-thread | 2.586 | 2.605 | 2.618 |
| common-prefixed-output | 149.414 | 149.357 | 158.822 |
| repo-fn-output | 3.648 | 3.733 | 3.695 |
| repo-fn-file-list | 2.578 | 2.641 | 2.623 |
| source-tree-file-list | 3.093 | 3.132 | 3.201 |
| tree-sparse-one-thread | 8.763 | 8.807 | 9.098 |
| tree-sparse-four-threads | 4.600 | 4.625 | 4.768 |
| tree-dense-four-threads | 64.038 | 64.583 | 66.943 |
| kujo-source-tree | 3.372 | 3.484 | 3.642 |

## Changes under test

The [previous run](compact-patterns.md) suggested slowdowns of 2.15%
for Zstd and 1.23% for filtered source listing. This comparison retests
both against that implementation on one runner. It keeps the full result
checks, opened-file validation, EOF reads and logical binary boundaries.
No benchmark commands, fixtures or timing parameters changed.

Native gzip and Zstd decoding already reject NUL-containing results.
The scanner reuses that check only for direct, BOM-free, untranscoded
slices with no byte limit. This avoids a second pass over the same data.
Binary payloads still fall back to the ordinary helper path.

Filename searches use the same ordered NUL and first-byte probe as counts.
On x86-64 processors with AVX-512BW the new probe processes eight 64-byte
lanes per block, reducing byte minima to one comparison. Only complete
arrays are loaded. The first positive block and tail use memchr to recover
the exact position. Machines without that feature retain AVX2 or memchr.
The runner reported AVX-512BW support: **yes**.

## Time saved by standalone Kujo rg

Savings are 100 × (1 − new median / reference median). Negative numbers
indicate longer execution. Intervals show the 2.5th and 97.5th percentiles
of 10,000 paired bootstrap ratios of new to prior Kujo medians, using
Python Random seed 36120 per case. They are descriptive and unadjusted
for multiple comparisons.

The prior executable won 26 cases against Blood on the same runner and
the candidate won 24. Repository match output and filename selection
fell behind by 1.02% and 0.69%. Only the two pattern-file cases saved
at least half the time. The geometric mean time ratio was 0.852.
Zstd and filtered listing took 3.88% and 1.25% longer than prior Kujo.
The Zstd interval excluded parity. The 0.68% lead over Blood for a
large literal did not translate into an improvement over prior Kujo.
These results did not justify retaining the extra SIMD implementation.

Four additional differential cases and a separate 200-file local check
exposed and verified a correction to binary --files-without-match exit
status. The fix is independent of the experimental byte probes.

| Workload | Kujo rg ms | Blood ms | Saving vs Blood | Speedup | Saving vs prior Kujo | New/prior interval |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.199 | 1.231 | 2.61% | 1.03× | -1.40% | 0.991–1.086 |
| large-literal | 3.465 | 3.489 | 0.68% | 1.01× | -1.45% | 0.978–1.040 |
| large-no-match | 3.481 | 3.691 | 5.69% | 1.06× | -0.20% | 0.980–1.026 |
| large-literals | 3.989 | 4.054 | 1.61% | 1.02× | 0.92% | 0.924–1.048 |
| large-regex | 4.139 | 4.308 | 3.91% | 1.04× | -0.74% | 0.967–1.054 |
| common-count-lines | 4.327 | 7.883 | 45.10% | 1.82× | -5.46% | 1.004–1.092 |
| common-output | 74.880 | 79.099 | 5.33% | 1.06× | -1.26% | 0.983–1.034 |
| common-prefixed-output | 149.357 | 158.822 | 5.96% | 1.06× | 0.04% | 0.968–1.001 |
| standard-input | 3.654 | 3.951 | 7.53% | 1.08× | 0.11% | 0.939–1.030 |
| tree-one-thread | 2.605 | 2.618 | 0.49% | 1.00× | -0.76% | 0.980–1.031 |
| tree-four-threads | 2.267 | 2.309 | 1.85% | 1.02× | -0.52% | 0.962–1.025 |
| tree-sparse-one-thread | 8.807 | 9.098 | 3.20% | 1.03× | -0.49% | 0.994–1.015 |
| tree-sparse-four-threads | 4.625 | 4.768 | 3.00% | 1.03× | -0.55% | 0.991–1.048 |
| tree-sparse-line-count | 4.438 | 4.628 | 4.09% | 1.04× | -0.42% | 0.982–1.022 |
| tree-sparse-file-list | 2.319 | 2.443 | 5.06% | 1.05× | 0.62% | 0.970–1.040 |
| tree-dense-one-thread | 63.111 | 65.587 | 3.77% | 1.04× | 3.40% | 0.961–1.019 |
| tree-dense-four-threads | 64.583 | 66.943 | 3.53% | 1.04× | -0.85% | 0.966–1.029 |
| repo-fn-output | 3.733 | 3.695 | -1.02% | 0.99× | -2.34% | 0.981–1.088 |
| repo-fn-file-list | 2.641 | 2.623 | -0.69% | 0.99× | -2.47% | 1.002–1.048 |
| repo-fn-line-count | 2.895 | 3.034 | 4.60% | 1.05× | -1.94% | 1.004–1.028 |
| kujo-source-tree | 3.484 | 3.642 | 4.33% | 1.05× | -3.31% | 0.963–1.065 |
| tree-compressed-gzip | 2.693 | 3.454 | 22.04% | 1.28× | 5.13% | 0.921–0.994 |
| tree-compressed-zstd | 2.306 | 2.342 | 1.53% | 1.02× | -3.88% | 1.003–1.092 |
| fixed-pattern-file-1000 | 1.548 | 4.829 | 67.93% | 3.12× | 0.32% | 0.961–1.042 |
| fixed-pattern-file-10000 | 2.905 | 12.825 | 77.35% | 4.42× | -1.97% | 0.978–1.044 |
| source-tree-file-list | 3.132 | 3.201 | 2.14% | 1.02× | -1.25% | 0.977–1.052 |

## Local controls

The Intel macOS module harness uses AVX2. Each local case ran three
warmups and 21 alternating before/after pairs with stdout captured.
Exit status, stderr and sorted output records had to agree. These
measurements include startup and are excluded from the CI score.

| Local sample | Prior ms | New ms |
| --- | ---: | ---: |
| large-literal | 16.095 | 15.304 |
| frequent-anchor | 16.209 | 16.212 |
| repo-fn-file-list | 16.326 | 16.778 |
| source-tree-file-list | 20.121 | 19.941 |
| tree-compressed-zstd | 121.096 | 120.389 |

## Same-binary walker control

The second invocation of the suite sets
`KUJO_EXPERIMENT_RAW_DIRECTORY_WALK=0` only for the candidate commands.
This disables the fast path. The comparison columns below put the general
walker first. The interval is the 2.5th to 97.5th percentile of 10,000
paired resamples of default/general wall medians. These are separate
controls and do not contribute to the score.

| Workload | General ms | Default ms | Blood ms | Default/general interval |
| --- | ---: | ---: | ---: | ---: |
| tree-one-thread | 2.832 | 2.601 | 2.794 | 0.889–0.964 |
| tree-sparse-one-thread | 11.254 | 9.986 | 10.118 | 0.875–0.895 |
| tree-sparse-four-threads | 4.701 | 4.290 | 4.541 | 0.881–0.932 |
| tree-sparse-line-count | 4.838 | 4.478 | 4.623 | 0.908–0.966 |
| kujo-source-tree | 4.129 | 3.939 | 4.049 | 0.897–0.986 |
| source-tree-file-list | 3.252 | 3.067 | 3.295 | 0.892–0.964 |
| tree-dense-four-threads | 65.470 | 65.104 | 67.068 | 0.966–1.007 |

## Prefixed output replay

| Sink | Build | Wall ms | CPU ms |
| --- | --- | ---: | ---: |
| regular | prior-kujo-rg | 139.379 | 40.413 |
| regular | kujo-rg | 139.322 | 40.051 |
| regular | bgrep | 146.213 | 45.559 |
| tmpfs | prior-kujo-rg | 25.954 | 25.749 |
| tmpfs | kujo-rg | 25.395 | 25.171 |
| tmpfs | bgrep | 31.041 | 30.840 |
| discard | prior-kujo-rg | 9.075 | 8.920 |
| discard | kujo-rg | 9.449 | 9.277 |
| discard | bgrep | 14.996 | 14.862 |

## Focused replay

| Profiled workload | Prior Kujo CPU ms | New Kujo CPU ms | Blood CPU ms |
| --- | ---: | ---: | ---: |
| large-literal | 3.556 | 3.516 | 3.574 |
| common-prefixed-output | 40.180 | 39.768 | 45.710 |
| tree-one-thread | 2.321 | 2.372 | 2.405 |
| tree-sparse-one-thread | 9.192 | 9.174 | 9.417 |
| tree-sparse-four-threads | 12.208 | 12.157 | 12.104 |
| tree-sparse-line-count | 12.903 | 13.004 | 12.984 |
| tree-dense-one-thread | 18.533 | 18.463 | 20.762 |
| tree-dense-four-threads | 26.873 | 26.448 | 21.093 |
| repo-fn-output | 7.076 | 7.148 | 6.622 |
| repo-fn-file-list | 4.195 | 4.280 | 3.949 |
| kujo-source-tree | 3.508 | 3.502 | 3.564 |
| source-tree-file-list | 2.926 | 3.013 | 3.064 |

## All 26 workload medians in milliseconds

| Workload | Prior Kujo rg | New Kujo rg | Prior kujo grep | New kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.183 | 1.199 | 2.344 | 2.422 | 1.231 | 2.204 | 0.812 |
| large-literal | 3.415 | 3.465 | 4.817 | 4.818 | 3.489 | 4.720 | 5.344 |
| large-no-match | 3.475 | 3.481 | 4.780 | 4.886 | 3.691 | 4.687 | 7.284 |
| large-literals | 4.026 | 3.989 | 5.214 | 5.557 | 4.054 | 5.804 | 8.705 |
| large-regex | 4.109 | 4.139 | 5.605 | 5.627 | 4.308 | 5.111 | 3.497 |
| common-count-lines | 4.104 | 4.327 | 5.576 | 5.761 | 7.883 | 16.485 | 9.672 |
| common-output | 73.951 | 74.880 | 76.410 | 75.326 | 79.099 | 95.243 | 88.414 |
| common-prefixed-output | 149.414 | 149.357 | 154.266 | 154.148 | 158.822 | 189.198 | 184.335 |
| standard-input | 3.658 | 3.654 | 4.940 | 5.138 | 3.951 | 5.164 | 5.555 |
| tree-one-thread | 2.586 | 2.605 | 3.786 | 3.810 | 2.618 | 5.506 | 2.345 |
| tree-four-threads | 2.255 | 2.267 | 3.467 | 3.540 | 2.309 | 5.716 | — |
| tree-sparse-one-thread | 8.763 | 8.807 | 10.075 | 10.014 | 9.098 | 11.627 | 9.038 |
| tree-sparse-four-threads | 4.600 | 4.625 | 5.989 | 6.110 | 4.768 | 8.620 | — |
| tree-sparse-line-count | 4.419 | 4.438 | 5.643 | 5.790 | 4.628 | 8.344 | — |
| tree-sparse-file-list | 2.334 | 2.319 | 3.597 | 3.734 | 2.443 | 4.342 | — |
| tree-dense-one-thread | 65.332 | 63.111 | 66.212 | 66.437 | 65.587 | 77.672 | 77.005 |
| tree-dense-four-threads | 64.038 | 64.583 | 66.103 | 65.746 | 66.943 | 68.184 | — |
| repo-fn-output | 3.648 | 3.733 | 5.128 | 5.104 | 3.695 | 10.396 | 12.136 |
| repo-fn-file-list | 2.578 | 2.641 | 3.837 | 4.141 | 2.623 | 9.853 | 2.739 |
| repo-fn-line-count | 2.840 | 2.895 | 4.127 | 4.219 | 3.034 | 9.850 | — |
| kujo-source-tree | 3.372 | 3.484 | 4.578 | 4.617 | 3.642 | 8.356 | — |
| tree-compressed-gzip | 2.838 | 2.693 | 3.963 | 4.191 | 3.454 | 16.967 | — |
| tree-compressed-zstd | 2.220 | 2.306 | 3.482 | 3.532 | 2.342 | 24.152 | — |
| fixed-pattern-file-1000 | 1.553 | 1.548 | 2.668 | 2.792 | 4.829 | 7.660 | 1.705 |
| fixed-pattern-file-10000 | 2.849 | 2.905 | 4.050 | 4.245 | 12.825 | 20.261 | 8.458 |
| source-tree-file-list | 3.093 | 3.132 | 4.406 | 4.375 | 3.201 | 4.139 | 3.183 |

## Verification

| Platform | Differential passes | Failures | Capability skips | CI result |
| --- | ---: | ---: | ---: | --- |
| linux-arm64 | 255 | 0 | 0 | success |
| linux-x64 | 255 | 0 | 0 | success |
| macos-arm64 | 242 | 0 | 1 | success |
| macos-x64 | 242 | 0 | 1 | success |
| windows-x64 | 238 | 0 | 3 | success |

The local search module harness passed 72 tests. Added cases cover
NUL and candidate placement around the vector boundaries, misaligned
starts, automatic decoding, explicit encodings, BOMs and byte limits.
Independent review checked the runtime feature guard, load bounds,
first-hit ordering and decompressed input eligibility. The general
walker control passed 255 cases.
Shipcheck passed its gate with 12/16
checks and 4 advisory warnings. RunLedger receipt `2026-12-16-gpt-6-qualify-native-search-sparse-probes-and-filtered-listing-002`.

- [Raw standard CI benchmark](evidence/wide-probes-linux.json)
- [Raw controls and traces](evidence/wide-probes-controls.json)
- [Reproduction workflow](../../.github/workflows/native-search-qualification.yml)
