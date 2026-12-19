# Directory sampling and read alignment

Standalone Kujo rg at `3ded28b84348f14e71490fe8fbc711a3f5c82264` won 156/156
against Blood bgrep 0.1.7 on two Linux x64 runners. The paired Kujo
baseline `b06c8eaa01f6c5508fe0258c380bb3e6ae4c8a3e` won 155/156.
The geometric mean of the 156 time ratios gives 21.105% savings
against Blood and 0.023% against prior Kujo. This is effectively flat
against prior Kujo. Three workloads cleared 50% in every pass.
The smallest win was 0.59%. A sweep on other machines is not assured.

## Decisions

- Linux uses borrowed directory names and entry types to decide whether
  to schedule whole subtrees. The bounded 64-entry sample excludes dot
  entries. Unknown types do not count toward the width threshold. The
  real traversal still resolves them and checks descriptors and symlinks.
- Unix directory scans reuse a 64-byte-aligned window per worker, costing
  at most 63 padding bytes. Buffer lengths, binary probes, explicit file
  inputs and EOF checks are unchanged. Sparse four-thread search improved
  in five of six paired passes. Sparse single-thread search improved in
  two. The individual effects of sampling and alignment were not isolated.
- The first trial aligned all ordinary buffers. The next also checked
  execute access before metadata when looking for compressed-file helpers.
  That trial's median paired savings were −1.80% for Zstandard and −1.69%
  for gzip. The final build restored metadata-first resolution and kept
  the custom executable precedence test. Only directory inputs use the
  new alignment. Git fetch retries retain commit verification.

## Scores

The [isolated timing protocol](isolated-timing.md) is unchanged. Each
run has three scored passes and one separate shared-file control. Both
entry points are compared to Blood in the table. The first four rows
are intermediate trials and excluded from final percentages.

| ID | CI | Kujo rg wins | Prior rg wins | kujo grep wins | Legacy rg wins | Evidence |
| --- | --- | --- | --- | --- | ---: | --- |
| 129 | [Aligned windows](https://github.com/kujolang/kujo/actions/runs/50378426232) | 25 / 26 / 25 | 25 / 26 / 26 | 7 / 7 / 7 | 26 | [Raw](evidence/alignment-129.json.gz) |
| 130 | [Aligned windows](https://github.com/kujolang/kujo/actions/runs/50378471097) | 25 / 26 / 26 | 26 / 26 / 25 | 7 / 8 / 8 | 25 | [Raw](evidence/alignment-130.json.gz) |
| 131 | [Decoder lookup](https://github.com/kujolang/kujo/actions/runs/50386842747) | 23 / 25 / 26 | 25 / 26 / 25 | 7 / 7 / 7 | 23 | [Raw](evidence/alignment-131.json.gz) |
| 132 | [Decoder lookup](https://github.com/kujolang/kujo/actions/runs/50386854870) | 25 / 26 / 25 | 26 / 25 / 24 | 8 / 8 / 8 | 26 | [Raw](evidence/alignment-132.json.gz) |
| 133 | [Directory only](https://github.com/kujolang/kujo/actions/runs/50392254246) | 26 / 26 / 26 | 26 / 26 / 25 | 7 / 7 / 7 | 26 | [Raw](evidence/alignment-133.json.gz) |
| 134 | [Directory only](https://github.com/kujolang/kujo/actions/runs/50392293859) | 26 / 26 / 26 | 26 / 26 / 26 | 7 / 7 / 7 | 23 | [Raw](evidence/alignment-134.json.gz) |

Each pass compares median wall time from 11 interleaved samples after
two warmups. The following percentages summarize the six passes of
runs 133 and 134. Savings equal 100 × (1 − candidate / reference).
A negative value in the last column indicates slower performance than
the previous Kujo build.

| Workload | Wins | Median vs Blood | Minimum vs Blood | Median vs prior Kujo |
| --- | ---: | ---: | ---: | ---: |
| startup | 6 | +2.59% | +1.27% | -0.52% |
| large-literal | 6 | +6.75% | +3.13% | -0.40% |
| large-no-match | 6 | +10.82% | +8.28% | -0.26% |
| large-literals | 6 | +8.65% | +6.09% | +1.00% |
| large-regex | 6 | +8.15% | +4.78% | +0.02% |
| common-count-lines | 6 | +57.52% | +56.48% | +1.31% |
| common-output | 6 | +25.74% | +24.84% | +0.30% |
| common-prefixed-output | 6 | +25.70% | +25.09% | -0.33% |
| standard-input | 6 | +12.22% | +10.47% | -1.21% |
| tree-one-thread | 6 | +1.83% | +1.46% | -0.14% |
| tree-four-threads | 6 | +5.25% | +3.91% | -0.04% |
| tree-sparse-one-thread | 6 | +1.28% | +0.59% | -0.20% |
| tree-sparse-four-threads | 6 | +4.07% | +3.83% | +0.34% |
| tree-sparse-line-count | 6 | +3.64% | +2.53% | +0.44% |
| tree-sparse-file-list | 6 | +5.74% | +4.64% | +0.22% |
| tree-dense-one-thread | 6 | +24.10% | +23.70% | +0.26% |
| tree-dense-four-threads | 6 | +19.88% | +18.02% | -0.07% |
| repo-fn-output | 6 | +6.61% | +5.42% | +0.52% |
| repo-fn-file-list | 6 | +2.20% | +0.97% | +0.39% |
| repo-fn-line-count | 6 | +10.17% | +8.45% | -0.43% |
| kujo-source-tree | 6 | +4.22% | +1.97% | +0.26% |
| tree-compressed-gzip | 6 | +28.86% | +26.16% | -0.07% |
| tree-compressed-zstd | 6 | +3.38% | +2.51% | -0.58% |
| fixed-pattern-file-1000 | 6 | +70.96% | +70.20% | -0.67% |
| fixed-pattern-file-10000 | 6 | +79.18% | +78.47% | -0.90% |
| source-tree-file-list | 6 | +6.96% | +5.79% | +0.34% |

## Where time went

In a separate trace of sparse serial listing on run 133, Kujo made
2,533 reads, 1,349 opens, 1,349 closes and 1,281 fstat calls across
1,280 files. Blood made 2,530 reads, 1,411 opens and 1,411 closes.
These are process-wide syscall counts. Dropping descriptor checks
would compromise regular-file validation and output-file exclusion.
Skipping EOF reads risks losing appended data. Both checks remain.

For startup on run 133, the median of the three workload medians was
1.127 ms for Kujo and 1.168 ms for Blood. A 50% saving would require
0.584 ms. The separate true-process control measured 0.741 ms. The
control uses a different executable and output setup and is only a
scale comparison. None of its time was subtracted from the benchmark.

## Paired change by pass

| ID | Pass | Sparse serial | Sparse parallel | Sparse count | Tree serial | Repo listing | Zstandard |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 129 | 1 | -0.18% | +0.35% | -0.12% | +0.25% | -1.12% | -4.40% |
| 129 | 2 | -0.77% | +0.41% | +0.35% | -2.50% | +1.01% | -1.84% |
| 129 | 3 | -0.01% | -1.34% | +0.95% | +0.97% | +1.62% | +5.54% |
| 130 | 1 | -0.64% | -0.47% | +2.08% | +0.53% | -2.11% | -8.13% |
| 130 | 2 | +2.93% | +2.50% | +2.04% | +4.22% | +2.45% | -6.59% |
| 130 | 3 | +0.56% | -0.08% | +2.80% | -0.54% | +3.96% | +9.27% |
| 131 | 1 | +0.20% | +0.05% | +0.38% | -0.97% | -0.58% | -7.61% |
| 131 | 2 | +0.27% | +1.72% | +2.54% | -0.59% | +0.65% | -1.20% |
| 131 | 3 | -0.09% | +0.40% | +1.12% | +0.35% | +0.44% | +5.80% |
| 132 | 1 | +0.34% | +0.37% | +0.18% | -1.14% | -0.55% | -6.60% |
| 132 | 2 | +0.77% | +1.27% | +1.18% | +1.01% | +2.80% | -2.39% |
| 132 | 3 | +0.50% | +0.26% | -0.33% | -3.09% | +2.79% | +2.74% |
| 133 | 1 | +0.48% | +1.52% | +0.68% | +0.72% | +0.10% | -2.36% |
| 133 | 2 | +0.53% | +1.07% | +1.06% | +1.46% | +1.10% | -0.40% |
| 133 | 3 | -0.28% | +0.50% | +0.20% | -0.62% | +1.77% | +5.98% |
| 134 | 1 | -0.67% | -0.46% | -0.06% | -1.05% | +0.68% | -1.68% |
| 134 | 2 | -0.37% | +0.11% | -0.30% | +0.34% | -0.21% | -0.75% |
| 134 | 3 | -0.12% | +0.19% | +0.88% | -1.18% | -0.74% | +2.59% |

## Verification

| ID | Platform | Job | Passed | Failed | Skipped |
| --- | --- | --- | ---: | ---: | ---: |
| 129 | linux-arm64 | success | 255 | 0 | 0 |
| 129 | linux-x64 | success | 255 | 0 | 0 |
| 129 | macos-arm64 | success | 242 | 0 | 1 |
| 129 | macos-x64 | success | 242 | 0 | 1 |
| 129 | windows-x64 | success | 238 | 0 | 3 |
| 130 | linux-arm64 | success | 255 | 0 | 0 |
| 130 | linux-x64 | success | 255 | 0 | 0 |
| 130 | macos-arm64 | success | 242 | 0 | 1 |
| 130 | macos-x64 | success | 242 | 0 | 1 |
| 130 | windows-x64 | success | 238 | 0 | 3 |
| 131 | linux-arm64 | success | 255 | 0 | 0 |
| 131 | linux-x64 | success | 255 | 0 | 0 |
| 131 | macos-arm64 | success | 242 | 0 | 1 |
| 131 | macos-x64 | success | 242 | 0 | 1 |
| 131 | windows-x64 | success | 238 | 0 | 3 |
| 132 | linux-arm64 | success | 255 | 0 | 0 |
| 132 | linux-x64 | success | 255 | 0 | 0 |
| 132 | macos-arm64 | success | 242 | 0 | 1 |
| 132 | macos-x64 | success | 242 | 0 | 1 |
| 132 | windows-x64 | success | 238 | 0 | 3 |
| 133 | linux-arm64 | success | 255 | 0 | 0 |
| 133 | linux-x64 | success | 255 | 0 | 0 |
| 133 | macos-arm64 | success | 242 | 0 | 1 |
| 133 | macos-x64 | success | 242 | 0 | 1 |
| 133 | windows-x64 | success | 238 | 0 | 3 |
| 134 | linux-arm64 | success | 255 | 0 | 0 |
| 134 | linux-x64 | success | 255 | 0 | 0 |
| 134 | macos-arm64 | success | 242 | 0 | 1 |
| 134 | macos-x64 | success | 242 | 0 | 1 |
| 134 | windows-x64 | success | 238 | 0 | 3 |

The local harness passed 98 search tests. Three timing tests passed.
Shipcheck passed with four advisories. RunLedger receipt
`2026-12-18-gpt-6-profile-narrow-blood-margins-and-qualify-directory-sampling-and-read-alignment-001`.

Run the [qualification workflow](../../.github/workflows/native-search-qualification.yml)
with experimental EOF batching disabled to reproduce. Each gzip JSON
bundle includes four benchmark reports, differential totals, focused
traces, worker profiles and overhead controls. To inspect a bundle,
use `gzip -dc docs/search/evidence/alignment-133.json.gz | jq '.reports[].metadata.kujo_commit'`.
