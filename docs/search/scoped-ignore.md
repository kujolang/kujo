# Scoped ignore rules and small wildcard groups

This round compared `48d30dc64621a4d00a4f61d7a170fd2a4c84b522` with `49e96e2848723394c4fe8d48ca597e834030685e` on
`kujolang/kujo`, branch `codex/native-search`. Both Kujo entry points
were built with the same Rust release configuration. The comparator set
was pinned ripgrep 16.0.0, Blood bgrep 0.1.7, and GNU grep 3.7.

## Findings and implementation

| Priority | Finding | Change |
| --- | --- | --- |
| P1 | An explicit subtree loaded valid anchored literal rules from its immediate parent even when they named unrelated first components. | For a single Unix subtree whose lexical and canonical paths agree, skip these literals while reading the parent .gitignore. The scoped matcher stays out of the shared ancestor cache. |
| P1 | Small regex groups paid the regex compile cost for single-star patterns that can be evaluated with literal comparisons. | Reuse the same wildcard matcher that handles extension-gated patterns. Keep a bounded direct group and use the regex engine for larger groups and the remaining syntax. |

Scope filtering is enabled for ordinary single-root CLI traversals. Multiple
roots, symlink following, case-insensitive rules, diagnostic logging,
and paths whose lexical spelling differs from the canonical path use the
ordinary ancestor matcher. Nonliteral rules go through the existing parser
with their original line numbers. The scoped path keeps the rule order
within the selected subtree and handles negations, nested ignores and
repository-local exclusions. Native API callers continue to use the same
walker's path and ignore contracts.

A separated Intel macOS scope probe compared the private parent matcher
with the full parent matcher. A synthetic fixture held 5,000 unrelated
anchored literals and selected 29 outputs beneath one subtree. Eleven
interleaved warm measurements returned equal records.

| Synthetic absolute-path workload | Unscoped (ms) | Scoped (ms) |
| --- | ---: | ---: |
| Filenames with matches | 59.89 | 18.16 |
| Match output | 58.17 | 17.46 |

The exact combined Intel macOS implementation moved Kujo’s repository
filename median from 19.95
to 18.04 ms. Match output
moved from 21.77
to 20.53 ms. The local suite used
21 interleaved warm measurements and regular-file output.

A broader greedy matcher and two small-file I/O prototypes produced mixed
repository timings. One I/O prototype removed 43 EOF reads in the
single-thread filename probe. The four-thread filename, output and count
timings showed no reproducible improvement. The current build uses the
existing binary-detection and read paths.

## Linux diagnostic controls

The benchmark runner repeated the checks with ignores enabled and
disabled after collecting the qualification benchmark. Both Kujo builds
and Blood returned equal records on each tested case. The control trials
measured wall-clock medians in milliseconds. Separate `strace` invocations
recorded syscall counts in the raw evidence.

| Workload | Prior Kujo rg | Blood during prior pass | Kujo rg | Blood during current pass |
| --- | ---: | ---: | ---: | ---: |
| Filenames with matches | 2.98 | 1.91 | 2.53 | 1.89 |
| Filenames with matches, --no-ignore | 1.61 | 1.61 | 1.57 | 1.58 |
| Match output | 3.57 | 2.40 | 3.19 | 2.35 |
| Match output, --no-ignore | 2.47 | 2.27 | 2.41 | 2.28 |

With ignores disabled, the new Kujo filename median was
1.57 ms and the Blood median was
1.58 ms. Match output took
2.41 ms in Kujo and
2.28 ms in Blood. The two modes returned
the same records in each control. These results locate most of the
remaining default-search gap in ignore processing on this corpus.

[Raw Linux profiles and local experiments](evidence/scoped-ignore-profile.json)

## Same-runner benchmarks

The runner exposed 4 logical CPUs on an
Intel(R) Xeon(R) 6973P-C. Both Kujo builds used locked Rust 1.96.0 release
profiles. The unchanged qualification harness verified output, diagnostics
and exit status before timing, then ran two warmups and 11 interleaved warm
trials with regular-file stdout. Blood had comparable output on
26 of 26 workloads. These are wall-clock medians in
milliseconds.

| Workload | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.93 | 1.96 | 1.16 | 1.13 | 1.56 | 0.82 | 0.55 |
| large-literal | 4.67 | 4.59 | 3.51 | 3.53 | 3.60 | 2.66 | 4.95 |
| large-no-match | 4.32 | 4.24 | 3.11 | 3.10 | 3.28 | 2.78 | 6.71 |
| large-literals | 4.56 | 4.51 | 3.42 | 3.31 | 5.16 | 3.31 | 7.20 |
| large-regex | 4.88 | 4.82 | 3.69 | 3.59 | 3.83 | 3.34 | 2.43 |
| common-count-lines | 9.99 | 9.77 | 8.62 | 8.56 | 15.09 | 8.58 | 8.92 |
| common-output | 80.12 | 81.69 | 80.18 | 79.83 | 86.15 | 75.06 | 78.27 |
| common-prefixed-output | 154.57 | 156.06 | 154.86 | 154.52 | 170.68 | 149.30 | 169.36 |
| standard-input | 5.07 | 5.06 | 4.00 | 3.84 | 4.65 | 3.78 | 5.44 |
| tree-one-thread | 3.49 | 3.52 | 2.42 | 2.38 | 3.41 | 1.89 | 1.60 |
| tree-four-threads | 3.55 | 3.48 | 2.44 | 2.40 | 4.84 | 2.01 | — |
| tree-sparse-one-thread | 6.05 | 5.98 | 4.82 | 4.82 | 5.55 | 4.21 | 3.93 |
| tree-sparse-four-threads | 4.45 | 4.51 | 3.33 | 3.30 | 6.18 | 3.10 | — |
| tree-sparse-line-count | 4.81 | 4.77 | 3.57 | 3.54 | 6.11 | 3.23 | — |
| tree-sparse-file-list | 3.12 | 3.05 | 2.06 | 1.99 | 3.95 | 1.99 | — |
| tree-dense-one-thread | 65.44 | 67.05 | 65.11 | 66.23 | 68.30 | 62.94 | 69.40 |
| tree-dense-four-threads | 61.68 | 62.02 | 61.87 | 58.76 | 61.39 | 60.55 | — |
| repo-fn-output | 5.65 | 5.29 | 4.43 | 4.04 | 9.19 | 3.19 | 11.71 |
| repo-fn-file-list | 4.47 | 4.16 | 3.35 | 2.94 | 8.53 | 2.19 | 2.03 |
| repo-fn-line-count | 4.89 | 4.51 | 3.68 | 3.34 | 8.95 | 2.82 | — |
| kujo-source-tree | 4.60 | 4.46 | 3.49 | 3.36 | 6.49 | 2.67 | — |
| tree-compressed-gzip | 4.81 | 4.70 | 3.67 | 3.49 | 12.91 | 3.10 | — |
| tree-compressed-zstd | 4.54 | 4.40 | 3.23 | 3.18 | 18.01 | 1.98 | — |
| fixed-pattern-file-1000 | 3.61 | 3.70 | 2.58 | 2.51 | 5.90 | 3.52 | 1.47 |
| fixed-pattern-file-10000 | 12.24 | 12.03 | 11.05 | 11.09 | 16.92 | 10.36 | 7.67 |
| source-tree-file-list | 3.43 | 3.45 | 2.36 | 2.43 | 2.91 | 2.30 | 2.30 |

| Selected workload | Prior Kujo rg (ms) | Kujo rg (ms) | Change | Kujo rg / Blood time |
| --- | ---: | ---: | ---: | ---: |
| repo-fn-file-list | 3.35 | 2.94 | -12.0% | 1.35× |
| repo-fn-output | 4.43 | 4.04 | -8.8% | 1.27× |
| repo-fn-line-count | 3.68 | 3.34 | -9.1% | 1.18× |
| tree-dense-four-threads | 61.87 | 58.76 | -5.0% | 0.97× |

| Command | Lower median than ripgrep | Lower median than Blood | Lower median than GNU rgrep |
| --- | ---: | ---: | ---: |
| `kujo grep` | 17/26 | 0/26 | 7/17 |
| Kujo `rg` | 26/26 | 3/26 | 8/17 |

| Peak RSS (MiB) | Prior kujo grep | kujo grep | Prior Kujo rg | Kujo rg | Ripgrep | Blood bgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| common-count-lines | 10.25 | 10.25 | 5.12 | 5.12 | 22.62 | 4.75 |
| repo-fn-output | 11.50 | 11.25 | 6.38 | 6.00 | 7.88 | 6.12 |
| repo-fn-line-count | 11.38 | 11.00 | 6.12 | 5.88 | 7.88 | 5.88 |
| tree-sparse-line-count | 9.62 | 9.62 | 4.75 | 4.75 | 6.25 | 4.75 |
| tree-dense-four-threads | 17.88 | 17.88 | 13.00 | 13.00 | 14.25 | 5.50 |

## Verification

- The hosted matrix passed 1,060 pinned-ripgrep comparisons in
  5 jobs covering linux-arm64, linux-x64, macos-arm64, macos-x64, windows-x64, with 5 capability skips and zero failures.
  Each job also ran the CLI and native API contract tests.
- The first Intel macOS runner could not resolve the pinned Rust toolchain
  download. A job-only retry ran the same commit. The Linux benchmark
  evidence came from the first attempt.
- A local Intel macOS build on Rust 1.96.0 ran both real binaries. It passed
  17 CLI tests, six native API tests, and 212 pinned-ripgrep comparisons
  with one filesystem capability skip. Vendor tests passed 353 globset tests
  and five doctests with Arbitrary and Serde enabled and 222 ignore tests
  and seven doctests.
- The scoped prototype passed 72 scoped/unscoped invocations, 54 pinned
  ripgrep comparisons, and 36 forced multi-root cache comparisons. The
  production CLI contract tests exact rule precedence for both absolute
  and relative subtree inputs.
- `cargo fmt --check`, `git diff --check`, and ShipCheck passed. ShipCheck
  issued four warnings.

Rebuild both revisions with the qualification workflow's feature set.
Use `scripts/native_search_verify.py benchmark` with the binaries and
arguments in the raw benchmark report. The Linux workflow runs
`scripts/native_search_profile.py` on each build after timing.

[Qualification run](https://github.com/kujolang/kujo/actions/runs/49112196258) · [Raw benchmark evidence](evidence/scoped-ignore-linux.json) · [Previous round](search-setup-output.md)

RunLedger `2026-12-13-gpt-6-reduce-scoped-ignore-and-file-search-costs-against-blood-001`.
