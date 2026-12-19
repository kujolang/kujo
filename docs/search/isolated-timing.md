# Search timing with independent output files

Standalone Kujo rg at `814d84b5560fb0ea83591a7963c873dda3fb4637` won all
156 comparisons against bgrep 0.1.7 across six Linux x64 passes. The
paired baseline `2845dd2efc32ce4bd1f144e148ec3559fd27557b` won 155.
The two historical shared-file runs scored 24/26 each. These results
support repeatability on these runners only. The smallest margin was
0.04%, and three workloads consistently saved at least half the time.

## Measurement

The [previous experiment](output-launch-control.md) showed that identical
binaries could have materially different launch times when opening the
previous command's output with truncation. Each new trial unlinks the
harness-owned output file before starting the timer. The timed spawn still
creates and opens a regular file and the program writes its full output.
This isolates the direct cost of removing the previous file. It does not
eliminate scheduler noise, background writeback or cache effects.

After two warmups the harness rotates a shuffled order, reshuffling after
each cycle. Over 11 samples each tool appears in each position either
floor(11/N) or ceil(11/N) times for N tools. The three suite seeds are
20261211, 20261212 and 20261213. The fourth suite uses the original
shuffle, seed and shared file and is excluded from the new scores. No
time is subtracted from recorded samples. Workloads, arguments, result
checks, pinned ripgrep 16.0.0 oracle and Blood binary remain unchanged.

| Run | CI | Kujo rg wins | Prior rg wins | kujo grep wins | Legacy Kujo rg wins | Evidence |
| --- | --- | --- | --- | --- | ---: | --- |
| 123 | [256 KiB trial](https://github.com/kujolang/kujo/actions/runs/50354123111) | 26 / 26 / 26 | 26 / 26 / 26 | 7 / 7 / 7 | 24 | [Raw](evidence/isolated-123.json.gz) |
| 124 | [256 KiB trial](https://github.com/kujolang/kujo/actions/runs/50354180531) | 26 / 26 / 26 | 26 / 26 / 26 | 7 / 7 / 7 | 25 | [Raw](evidence/isolated-124.json.gz) |
| 125 | [128 KiB retained](https://github.com/kujolang/kujo/actions/runs/50359803558) | 26 / 26 / 26 | 26 / 26 / 25 | 7 / 7 / 7 | 24 | [Raw](evidence/isolated-125.json.gz) |
| 126 | [128 KiB retained](https://github.com/kujolang/kujo/actions/runs/50359852211) | 26 / 26 / 26 | 26 / 26 / 26 | 7 / 7 / 7 | 24 | [Raw](evidence/isolated-126.json.gz) |

## Final workload scores

Each pass compares median wall times. Savings are 100 × (1 − Kujo / Blood).
The table reports the median and minimum of the six pass percentages from
runs 125 and 126. All six passes include process startup and full output.

| Workload | Wins | Median saved | Minimum saved |
| --- | ---: | ---: | ---: |
| startup | 6 | +4.55% | +2.37% |
| large-literal | 6 | +6.05% | +3.87% |
| large-no-match | 6 | +10.05% | +8.07% |
| large-literals | 6 | +8.78% | +6.27% |
| large-regex | 6 | +8.75% | +6.59% |
| common-count-lines | 6 | +57.64% | +50.97% |
| common-output | 6 | +26.06% | +24.59% |
| common-prefixed-output | 6 | +25.85% | +24.89% |
| standard-input | 6 | +12.24% | +8.69% |
| tree-one-thread | 6 | +1.90% | +1.05% |
| tree-four-threads | 6 | +6.73% | +4.79% |
| tree-sparse-one-thread | 6 | +1.66% | +0.04% |
| tree-sparse-four-threads | 6 | +4.19% | +3.45% |
| tree-sparse-line-count | 6 | +4.06% | +1.76% |
| tree-sparse-file-list | 6 | +6.63% | +1.68% |
| tree-dense-one-thread | 6 | +24.21% | +22.82% |
| tree-dense-four-threads | 6 | +18.31% | +17.52% |
| repo-fn-output | 6 | +7.04% | +5.98% |
| repo-fn-file-list | 6 | +2.25% | +1.89% |
| repo-fn-line-count | 6 | +11.80% | +10.31% |
| kujo-source-tree | 6 | +5.70% | +4.04% |
| tree-compressed-gzip | 6 | +27.05% | +22.94% |
| tree-compressed-zstd | 6 | +2.71% | +0.12% |
| fixed-pattern-file-1000 | 6 | +70.55% | +70.18% |
| fixed-pattern-file-10000 | 6 | +79.70% | +79.33% |
| source-tree-file-list | 6 | +6.83% | +5.93% |

## Engineering decisions

Linux automatic listing now keeps four workers when four are available.
Larger pools retain the prior reduction. Explicit thread counts and
compressed search are unchanged. Listing beat Blood six times, but only
three of the final six passes beat prior Kujo. The change has no established
speed advantage over the baseline.

Trial `9f8d2389` used 256 KiB reads for short single literal counts.
It lost to the prior 128 KiB window on large-literal in all six passes.
The final build retains 128 KiB and the expanded boundary tests. Paired
savings below compare with prior Kujo, so negatives mean slower.

| Run | Pass | Repository listing saved | Large literal saved |
| --- | ---: | ---: | ---: |
| 123 | 1 | +2.58% | -3.76% |
| 123 | 2 | +1.05% | -1.88% |
| 123 | 3 | -0.42% | -0.99% |
| 124 | 1 | -0.86% | -1.60% |
| 124 | 2 | +3.40% | -0.11% |
| 124 | 3 | +0.44% | -4.48% |
| 125 | 1 | -0.62% | +0.39% |
| 125 | 2 | -0.74% | +4.17% |
| 125 | 3 | +0.39% | -1.73% |
| 126 | 1 | +0.22% | -0.48% |
| 126 | 2 | +0.01% | -0.68% |
| 126 | 3 | -0.24% | -0.67% |

## Verification and reproduction

Run `python3 -B scripts/test_native_search_timing.py` and the
[qualification workflow](../../.github/workflows/native-search-qualification.yml)
with worker EOF experiments disabled. Each gzip JSON bundle contains the
three scored reports followed by the legacy report in `reports`, plus
worker profiles, selected traces and verification summaries. For example,
`gzip -dc docs/search/evidence/isolated-125.json.gz | jq '.reports[].stdout_sink'`
shows the protocols. Both final matrices passed. The earlier trial's
macOS ARM64 job was cancelled again on retry. Its second runner passed.

| Run | Platform | Job | Passed | Failed | Skipped |
| --- | --- | --- | ---: | ---: | ---: |
| 123 | linux-arm64 | success | 255 | 0 | 0 |
| 123 | linux-x64 | success | 255 | 0 | 0 |
| 123 | macos-arm64 | cancelled | — | — | — |
| 123 | macos-x64 | success | 242 | 0 | 1 |
| 123 | windows-x64 | success | 238 | 0 | 3 |
| 124 | linux-arm64 | success | 255 | 0 | 0 |
| 124 | linux-x64 | success | 255 | 0 | 0 |
| 124 | macos-arm64 | success | 242 | 0 | 1 |
| 124 | macos-x64 | success | 242 | 0 | 1 |
| 124 | windows-x64 | success | 238 | 0 | 3 |
| 125 | linux-arm64 | success | 255 | 0 | 0 |
| 125 | linux-x64 | success | 255 | 0 | 0 |
| 125 | macos-arm64 | success | 242 | 0 | 1 |
| 125 | macos-x64 | success | 242 | 0 | 1 |
| 125 | windows-x64 | success | 238 | 0 | 3 |
| 126 | linux-arm64 | success | 255 | 0 | 0 |
| 126 | linux-x64 | success | 255 | 0 | 0 |
| 126 | macos-arm64 | success | 242 | 0 | 1 |
| 126 | macos-x64 | success | 242 | 0 | 1 |
| 126 | windows-x64 | success | 238 | 0 | 3 |

Local checks passed 97 search tests and three timing tests. Shipcheck
passed with four warnings. RunLedger receipt
`2026-12-18-gpt-6-balance-benchmark-launch-order-and-test-listing-and-single-literal-read-throughput-001`.
