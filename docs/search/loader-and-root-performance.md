# Loader and root traversal measurements

Standalone Kujo rg at `5b6d5ec27b7f071cf2083f3941feea100ab1e82f` won
153/156 Linux x64 comparisons with Blood bgrep 0.1.7. So did
[prior Kujo](directory-window-performance.md) at
`504fe1ab2520b9fb57f6e861a120490456aaca60` on the same runners.
Four of six passes swept all 26. Three workloads saved at least half
the time in every pass. The geometric mean of the 156 time ratios
gave 26.852% savings against Blood and 1.369% against prior Kujo.
The previous 0.023% used an earlier baseline on different runners.

## Changes and limits

- Pack the built-in type table into a read-only string at compile time.
  Decode only during type registration. A test compares the original
  names and globs in order. Both builds reduced Linux x64 relative
  relocations from 12,108 to 10,826 (10.6%). Startup improved against
  prior Kujo in three passes and regressed in three.
- Reuse the live Linux root iterator for subtree scheduling, replaying
  up to 64 entries before continuing the stream. In both sparse
  four-thread traces openat calls fell from 1,350 to 1,349 and
  getdents64 from 131 to 130. Descriptor checks and EOF reads remain.
- Run 136 lost twice on matching file names and once on Zstandard.
  Its repo file listing trace includes 162 fstat calls. Opened-file
  validation protects against replaced files and stdout aliases.
  Zstandard made 27 futex calls versus 19 for prior Kujo, with the
  same 84 positional reads. These separate traces include waiting
  time and do not establish the cause of individual timing differences.
- Median startup across the three pass medians on run 136 was 0.954 ms
  against 0.973 ms for Blood. The half-time target was 0.487 ms.
  The separate true-process control took 0.775 ms. It uses a different
  executable and is a scale reference only. No overhead was subtracted.

## Scores

Use the [qualification workflow](../../.github/workflows/native-search-qualification.yml)
with worker EOF batching off. Rust 1.96 locked release, runtime-network,
search-rg and search-pcre2. Follow the [timing protocol](isolated-timing.md)
with two warmups, 11 measured samples per tool and rotating order.
The shuffled legacy control is separate. Each raw gzip JSON contains
all four reports, overhead controls, syscall traces, worker profiles,
relative relocation counts (prior, current) and differential totals.

| ID | CI | Kujo rg wins | Prior rg wins | kujo grep wins | Legacy rg wins | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| 135 | [Packed types and live root](https://github.com/kujolang/kujo/actions/runs/50400308102) | 26 / 26 / 26 | 26 / 26 / 26 | 7 / 8 / 8 | 26 | [Raw](evidence/loader-135.json.gz) |
| 136 | [Packed types and live root](https://github.com/kujolang/kujo/actions/runs/50400348293) | 24 / 26 / 25 | 26 / 26 / 23 | 8 / 8 / 8 | 26 | [Raw](evidence/loader-136.json.gz) |

Time saved is 100 × (1 − Kujo rg median / comparator median).
Positive values favor Kujo. Each workload has six paired observations.

| Workload | Wins | Median vs Blood | Minimum vs Blood | Median vs prior Kujo |
| --- | ---: | ---: | ---: | ---: |
| startup | 6 | +4.80% | +0.83% | +1.98% |
| large-literal | 6 | +12.65% | +10.21% | +1.20% |
| large-no-match | 6 | +20.62% | +13.12% | +1.60% |
| large-literals | 6 | +19.02% | +12.47% | +1.92% |
| large-regex | 6 | +17.23% | +10.35% | +0.77% |
| common-count-lines | 6 | +61.55% | +60.60% | +2.17% |
| common-output | 6 | +38.02% | +37.34% | +0.90% |
| common-prefixed-output | 6 | +34.66% | +32.32% | -1.23% |
| standard-input | 6 | +20.51% | +14.92% | +0.63% |
| tree-one-thread | 6 | +9.34% | +3.43% | +0.70% |
| tree-four-threads | 6 | +7.91% | +4.96% | +1.53% |
| tree-sparse-one-thread | 6 | +10.93% | +6.66% | +0.93% |
| tree-sparse-four-threads | 6 | +12.88% | +7.43% | +1.47% |
| tree-sparse-line-count | 6 | +13.44% | +9.06% | +1.30% |
| tree-sparse-file-list | 6 | +7.53% | +4.07% | +3.15% |
| tree-dense-one-thread | 6 | +31.99% | +30.97% | +0.46% |
| tree-dense-four-threads | 6 | +23.22% | +19.92% | +1.50% |
| repo-fn-output | 6 | +12.00% | +5.83% | +1.91% |
| repo-fn-file-list | 4 | +3.16% | -0.95% | +0.42% |
| repo-fn-line-count | 6 | +11.33% | +8.23% | -0.05% |
| kujo-source-tree | 6 | +7.09% | +3.60% | +1.39% |
| tree-compressed-gzip | 6 | +37.30% | +35.85% | +1.61% |
| tree-compressed-zstd | 5 | +3.53% | -2.94% | -3.25% |
| fixed-pattern-file-1000 | 6 | +70.85% | +69.23% | +2.03% |
| fixed-pattern-file-10000 | 6 | +78.78% | +78.25% | +2.17% |
| source-tree-file-list | 6 | +12.63% | +8.88% | +0.52% |

## Time saved against prior Kujo by pass

| ID | Pass | Startup | Tree serial | Sparse serial | Sparse parallel | Sparse count | Repo listing |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 135 | 1 | +6.01% | +1.83% | -0.58% | +3.22% | +5.13% | +3.79% |
| 135 | 2 | +4.87% | +1.27% | +3.28% | +4.88% | +2.95% | +0.09% |
| 135 | 3 | -3.27% | +2.66% | -0.99% | +2.23% | +2.01% | +3.45% |
| 136 | 1 | +4.32% | +0.13% | +1.18% | -0.76% | -1.02% | -1.26% |
| 136 | 2 | -0.36% | -0.52% | +2.83% | +0.62% | +0.58% | +0.75% |
| 136 | 3 | -4.64% | -0.59% | +0.67% | +0.70% | +0.54% | -0.03% |

## Compatibility with ripgrep 16.0.0 (669cb4c755)

| ID | Platform | Job | Passed | Failed | Skipped |
| --- | --- | --- | ---: | ---: | ---: |
| 135 | linux-arm64 | success | 255 | 0 | 0 |
| 135 | linux-x64 | success | 255 | 0 | 0 |
| 135 | macos-arm64 | success | 242 | 0 | 1 |
| 135 | macos-x64 | success | 242 | 0 | 1 |
| 135 | windows-x64 | success | 238 | 0 | 3 |
| 136 | linux-arm64 | success | 255 | 0 | 0 |
| 136 | linux-x64 | success | 255 | 0 | 0 |
| 136 | macos-arm64 | success | 242 | 0 | 1 |
| 136 | macos-x64 | success | 242 | 0 | 1 |
| 136 | windows-x64 | success | 238 | 0 | 3 |

macOS skipped the invalid UTF-8 filename. Windows skipped POSIX byte paths
and lacked lz4 and uncompress. Local checks passed 98 search tests,
three type-table tests and three timing tests. Shipcheck passed with
four advisories. RunLedger receipt
`2026-12-18-gpt-6-qualify-relocation-free-type-data-and-one-pass-root-scheduling-against-previous-kujo-and-blood-001`.
