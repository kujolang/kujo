# Match listing and Zstandard search

Standalone Kujo rg at `3e7334344194d449216d6976e023f1b31e6acca7` won 156/156
comparisons against Blood bgrep 0.1.7 and 156/156 against ripgrep
16.0.0 (669cb4c755, PCRE2) across two Linux x64 jobs on AMD EPYC
9V74 CPUs. Both shuffled controls also swept Blood. The built-in
kujo grep won 7/26 against Blood on each final pass.

The geometric mean of 156 elapsed-time ratios gives 20.105% savings
against Blood and a **0.493% slowdown** against [prior Kujo](loader-and-root-performance.md)
at `0976621ee704fd8a1711dc78a5bc592858a6efdd`. Prior Kujo won 155/156
on the same runners, losing once on sparse single-thread search.
Only two workloads saved half the time on every pass. Counting lines
reached 50.43% at the median but dipped to 49.96%. Do not infer a
general speedup or a consistent sweep across processor families.

## Trials

| ID | CI | Kujo rg wins | Prior rg wins | kujo grep wins | Legacy rg wins | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| 137 | [Small pool wakeups](https://github.com/kujolang/kujo/actions/runs/50414503117) | 26 / 26 / 26 | 26 / 26 / 26 | 7 / 7 / 7 | 24 | [Raw](evidence/pool-137.json.gz) |
| 138 | [Small pool wakeups](https://github.com/kujolang/kujo/actions/runs/50414539090) | 25 / 25 / 23 | 25 / 24 / 25 | 7 / 7 / 8 | 24 | [Raw](evidence/pool-138.json.gz) |
| 139 | [Single block](https://github.com/kujolang/kujo/actions/runs/50418762300) | 26 / 26 / 26 | 26 / 25 / 26 | 7 / 7 / 7 | 26 | [Raw](evidence/block-139.json.gz) |
| 140 | [Single block](https://github.com/kujolang/kujo/actions/runs/50418796415) | 26 / 26 / 26 | 26 / 26 / 26 | 7 / 7 / 7 | 26 | [Raw](evidence/block-140.json.gz) |

The first trial at `2c5a774b` woke multiple idle workers when the queue
could supply two tasks per peer. It won 151/156 compared with 152/156
for prior Kujo. Repository listing improved in all six paired passes
(median 1.46%), but Zstandard lost three times to Blood. Reverted
the broadcast in `6a1787ad` and retained multi-waiter tests.

The final build uses three automatic workers on four-CPU Linux hosts
for files with or without matches. Explicit positive thread counts
and plain --files are unchanged. Both final listing traces show two
clone3 calls versus three before. Fewer thread launches saved resources
but listing took 1.25% longer at the paired median. Controls with
explicit worker counts favored four on these two machines. Across the
two trials the direction changed. A universal optimum is unproven.

For dictionary-free Zstandard streams with no declared size and one
final block, Kujo checks the header, block length and optional checksum
extent before calling the decoder. Other layouts use general frame
planning. Decoder validation, window limits, NUL checks, EOF reads and
custom helpers remain intact. Independent review found no blocker.
The shortcut reduced isolated frame planning from 44.135 to 10.469 ns
on Intel macOS (Rust 1.96 release, 12 frames, 10,000 loops per sample,
two warmups, 20 alternating samples). This saves about 1.35 microseconds
over 40 eligible frames before parallelism. End-to-end Zstandard took
2.85% longer against prior Kujo. Neither target workload showed a
repeatable end-to-end gain despite both sweeping Blood in the final runs.

## Final standalone scores

Each percentage is 100 × (1 − Kujo rg median / comparator median).
Positive values favor current Kujo. Each row summarizes six passes.

| Workload | Wins | Median vs Blood | Minimum vs Blood | Median vs prior Kujo |
| --- | ---: | ---: | ---: | ---: |
| startup | 6 | +4.36% | +2.77% | -0.61% |
| large-literal | 6 | +5.58% | +0.16% | -0.62% |
| large-no-match | 6 | +8.88% | +7.06% | -1.30% |
| large-literals | 6 | +5.64% | +0.27% | -1.83% |
| large-regex | 6 | +5.02% | +1.48% | -0.71% |
| common-count-lines | 6 | +50.43% | +49.96% | -0.19% |
| common-output | 6 | +24.30% | +23.37% | -0.40% |
| common-prefixed-output | 6 | +25.14% | +24.32% | -0.79% |
| standard-input | 6 | +10.47% | +6.62% | -1.09% |
| tree-one-thread | 6 | +2.59% | +0.53% | -0.75% |
| tree-four-threads | 6 | +6.25% | +4.43% | +0.38% |
| tree-sparse-one-thread | 6 | +1.19% | +0.53% | -0.59% |
| tree-sparse-four-threads | 6 | +4.49% | +3.12% | +0.12% |
| tree-sparse-line-count | 6 | +3.45% | +2.23% | +0.00% |
| tree-sparse-file-list | 6 | +5.94% | +5.22% | +0.33% |
| tree-dense-one-thread | 6 | +23.61% | +21.92% | +0.26% |
| tree-dense-four-threads | 6 | +18.21% | +15.21% | +0.03% |
| repo-fn-output | 6 | +6.68% | +5.34% | -0.25% |
| repo-fn-file-list | 6 | +1.55% | +0.47% | -1.25% |
| repo-fn-line-count | 6 | +9.83% | +6.58% | -2.00% |
| kujo-source-tree | 6 | +2.19% | +1.42% | -0.70% |
| tree-compressed-gzip | 6 | +28.30% | +26.13% | +0.08% |
| tree-compressed-zstd | 6 | +3.25% | +2.36% | -2.85% |
| fixed-pattern-file-1000 | 6 | +70.49% | +69.62% | -1.86% |
| fixed-pattern-file-10000 | 6 | +78.76% | +78.13% | +0.67% |
| source-tree-file-list | 6 | +7.44% | +6.08% | -0.30% |

## Change against paired prior Kujo

| ID | Pass | Startup | Zstandard | Sparse serial | Sparse parallel | Sparse count | Repo listing |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 137 | 1 | +1.15% | -1.31% | +0.02% | -0.12% | -0.67% | +1.77% |
| 137 | 2 | +0.55% | -0.05% | -0.02% | +0.02% | -0.43% | +0.52% |
| 137 | 3 | +2.86% | +2.38% | -0.10% | -0.16% | -0.13% | +2.17% |
| 138 | 1 | +1.13% | -4.67% | -1.12% | +0.09% | -2.31% | +1.02% |
| 138 | 2 | -1.55% | -2.28% | -0.62% | -1.07% | +0.19% | +2.48% |
| 138 | 3 | -2.08% | +2.52% | +0.52% | +0.20% | -0.78% | +1.15% |
| 139 | 1 | -0.30% | -3.32% | -1.16% | +0.48% | +0.10% | -3.77% |
| 139 | 2 | +2.47% | -2.48% | +1.05% | -0.57% | +2.79% | -0.56% |
| 139 | 3 | -1.27% | +3.69% | -0.87% | +0.66% | +0.85% | -0.41% |
| 140 | 1 | -0.92% | -4.05% | -1.81% | -0.96% | -0.65% | -1.35% |
| 140 | 2 | +0.06% | -3.23% | -0.06% | +0.77% | -0.14% | -1.16% |
| 140 | 3 | -0.92% | +2.51% | -0.30% | -0.25% | -0.10% | -1.57% |

## Verification

| ID | Platform | Job | Passed | Failed | Skipped |
| --- | --- | --- | ---: | ---: | ---: |
| 137 | linux-arm64 | success | 255 | 0 | 0 |
| 137 | linux-x64 | success | 255 | 0 | 0 |
| 137 | macos-arm64 | success | 242 | 0 | 1 |
| 137 | macos-x64 | success | 242 | 0 | 1 |
| 137 | windows-x64 | success | 238 | 0 | 3 |
| 138 | linux-arm64 | success | 255 | 0 | 0 |
| 138 | linux-x64 | success | 255 | 0 | 0 |
| 138 | macos-arm64 | success | 242 | 0 | 1 |
| 138 | macos-x64 | success | 242 | 0 | 1 |
| 138 | windows-x64 | success | 238 | 0 | 3 |
| 139 | linux-arm64 | success | 255 | 0 | 0 |
| 139 | linux-x64 | success | 255 | 0 | 0 |
| 139 | macos-arm64 | success | 242 | 0 | 1 |
| 139 | macos-x64 | success | 242 | 0 | 1 |
| 139 | windows-x64 | success | 238 | 0 | 3 |
| 140 | linux-arm64 | success | 255 | 0 | 0 |
| 140 | linux-x64 | success | 255 | 0 | 0 |
| 140 | macos-arm64 | success | 242 | 0 | 1 |
| 140 | macos-x64 | success | 242 | 0 | 1 |
| 140 | windows-x64 | success | 238 | 0 | 3 |

macOS skipped the invalid UTF-8 name. Windows skipped POSIX byte paths
and lacked lz4 and uncompress. Local final checks passed 99 search tests
and 221 ignore tests with Kujo's walkdir patch. A separate 90-frame
check covered truncation and trailing data. Shipcheck passed with four
advisories. RunLedger receipt `2026-12-18-gpt-6-qualify-small-worker-pool-wakeups-and-match-listing-against-paired-kujo-and-blood-001`.

Reproduce via the [qualification workflow](../../.github/workflows/native-search-qualification.yml)
at the tested commit, with experimental EOF batching off. The unchanged
[timing protocol](isolated-timing.md) uses two warmups, 11 measured
samples and rotating order. The bundles include samples, platform totals,
worker controls and separate syscall traces. To rerun the local planning
control extract the three micro files from block-139.json.gz under
local_frame_check into a temporary directory, maintaining their paths.
Run `cargo +1.96.0 run --release --locked --manifest-path micro/Cargo.toml`.
