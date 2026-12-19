# Literal scanning and bounded codec scratch

[Qualification run 49206370545](https://github.com/kujolang/kujo/actions/runs/49206370545)
tested Kujo `df98799a0227bd82b81c4df6593d827a5974acd7` against the baseline `ccc487f0ab5cd80ff97ff434f4ecd22db6707210` on
AMD EPYC 9V74 80-Core Processor. The references were ripgrep 16.0.0
(`669cb4c755db20b26c3af3d923c042ae224c7496`, PCRE2 enabled), Blood `bgrep`
0.1.7, and GNU rgrep on 17 equivalent workloads. The 26 workload definitions,
two warmups, and 11 repetitions were unchanged. The benchmark verified
equivalent results before timing.

| Build | Wins vs Blood | Wins vs ripgrep | Wins vs GNU rgrep |
| --- | ---: | ---: | ---: |
| Prior Kujo rg | 15/26 | 25/26 | 12/17 |
| Kujo rg | 15/26 | 26/26 | 12/17 |
| kujo grep | 5/26 | 20/26 | 10/17 |

Compared with the prior executable on the same runner, Kujo rg gained
none and lost none versus Blood. Blood retained
`large-literal`, `large-no-match`, `tree-one-thread`, `tree-sparse-one-thread`, `tree-sparse-four-threads`, `tree-sparse-line-count`, `tree-dense-one-thread`, `repo-fn-output`, `repo-fn-file-list`, `kujo-source-tree`, `source-tree-file-list`. Results across runner models and storage conditions
remain separate.

The intermediate run on AMD EPYC 7763 64-Core Processor had 18/26 Blood wins for Kujo rg, 18/26 for its prior build, and 4/26 for `kujo grep`. It preceded the complete-block count shortcut and was a separate runner. [Intermediate run](https://github.com/kujolang/kujo/actions/runs/49204618732), [raw samples](evidence/literal-scan-and-codec-scratch-intermediate-linux.json)

## Changes

| Priority | Area | Cost removed | Contract and verification |
| --- | --- | --- | --- |
| P1 | Literal file selection | Skip construction of the general record printer for short literal existence searches. Combine the required-byte and NUL check when there is no preceding overlap. | Preserve descriptor validation, BOM handling, binary offsets, EOF checks, cancellation, helper completion, diagnostics, and output modes. Existing tests compare literal existence to the generic scanner at every tested chunk boundary. |
| P1 | Binary-sensitive line counts | Fuse binary and required-prefix scanning. Skip the matcher and newline search for a prefix-free chunk that ends in a complete record. | Preserve incomplete record bytes until newline or EOF. Tests compare uppercase literal and regex counts, exact offsets, and byte accounting across binary boundaries. |
| P1 | Dense literal output | Check the previous hit column directly before starting a fresh substring search. | On a miss the full search still runs. Record bytes, line numbering, binary handling, and output buffering keep the same contract. |
| P2 | Rule-free serial traversal | Keep the root filters instead of constructing empty descendant ignore matchers. | A new test covers nested roots, explicit ignore files, and glob overrides. Walks that use directory rules or follow symlinks retain their matcher stack. |
| P2 | Native codec scratch | Grow compressed storage on demand. Reuse a modest initial zstd destination and retry at the existing ceiling when needed. | Keep the validated opened descriptor, EOF probe, frame-window limits, NUL checks, and helper fallback. The codec test covers input and output growth, truncated and concatenated frames, and oversized output. |

These changes affect existing search internals. The public CLI, native API,
configuration, schemas, dependencies, and host permissions are unchanged.
The search qualification workflow's comparison revision advances to the
last verified implementation. Compiler, release packaging and ecosystem
integration work were outside this performance pass.

## Hosted wall-clock medians in milliseconds

| Workload | Prior Kujo rg | Kujo rg | kujo grep | Blood | ripgrep | GNU rgrep |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| startup | 1.122 | 1.110 | 2.140 | 1.164 | 2.041 | 0.788 |
| large-literal | 2.982 | 2.998 | 4.470 | 2.934 | 4.322 | 4.854 |
| large-no-match | 3.086 | 3.048 | 4.512 | 2.983 | 4.092 | 6.590 |
| large-literals | 3.218 | 3.176 | 4.682 | 3.305 | 5.192 | 7.909 |
| large-regex | 3.379 | 3.320 | 4.870 | 3.422 | 4.435 | 2.736 |
| common-count-lines | 5.926 | 5.806 | 7.240 | 6.864 | 15.392 | 8.662 |
| common-output | 81.570 | 80.656 | 82.037 | 82.465 | 95.973 | 91.134 |
| common-prefixed-output | 157.593 | 159.382 | 158.372 | 159.709 | 192.300 | 186.660 |
| standard-input | 3.021 | 3.017 | 4.556 | 3.352 | 4.489 | 4.890 |
| tree-one-thread | 2.803 | 2.844 | 3.972 | 2.612 | 5.403 | 2.304 |
| tree-four-threads | 2.218 | 2.208 | 3.392 | 2.246 | 5.644 | — |
| tree-sparse-one-thread | 10.163 | 10.197 | 11.377 | 8.882 | 11.809 | 9.136 |
| tree-sparse-four-threads | 4.627 | 4.618 | 5.783 | 4.406 | 7.284 | — |
| tree-sparse-line-count | 4.705 | 4.711 | 5.986 | 4.426 | 7.979 | — |
| tree-sparse-file-list | 2.091 | 2.109 | 3.269 | 2.208 | 3.934 | — |
| tree-dense-one-thread | 68.393 | 67.288 | 61.627 | 60.310 | 72.064 | 71.874 |
| tree-dense-four-threads | 66.484 | 62.032 | 61.036 | 67.781 | 63.714 | — |
| repo-fn-output | 3.533 | 3.525 | 4.854 | 3.498 | 9.970 | 11.698 |
| repo-fn-file-list | 2.507 | 2.527 | 3.713 | 2.500 | 9.360 | 2.617 |
| repo-fn-line-count | 2.812 | 2.797 | 4.059 | 2.943 | 9.822 | — |
| kujo-source-tree | 3.555 | 3.586 | 4.806 | 3.414 | 8.161 | — |
| tree-compressed-gzip | 2.640 | 2.799 | 4.065 | 3.366 | 16.541 | — |
| tree-compressed-zstd | 2.277 | 2.214 | 3.420 | 2.283 | 23.142 | — |
| fixed-pattern-file-1000 | 1.644 | 1.683 | 2.842 | 4.784 | 7.445 | 1.686 |
| fixed-pattern-file-10000 | 4.704 | 4.707 | 6.014 | 12.682 | 19.959 | 8.392 |
| source-tree-file-list | 3.179 | 3.159 | 4.503 | 3.124 | 3.969 | 3.050 |

Representative median peak RSS in MiB.

| Workload | Prior Kujo rg | Kujo rg | Blood | Ripgrep |
| --- | ---: | ---: | ---: | ---: |
| tree-sparse-one-thread | 4.12 | 4.12 | 4.62 | 6.00 |
| tree-dense-one-thread | 4.50 | 4.50 | 5.38 | 6.38 |
| tree-compressed-zstd | 4.62 | 4.75 | 5.00 | 6.75 |
| repo-fn-file-list | 4.62 | 4.62 | 4.75 | 7.88 |

Selected median CPU times in milliseconds from those same trials.

| Workload | Prior Kujo rg | Kujo rg | Blood |
| --- | ---: | ---: | ---: |
| common-prefixed-output | 45.760 | 43.909 | 47.365 |
| tree-sparse-line-count | 13.918 | 14.001 | 12.304 |
| tree-dense-one-thread | 21.007 | 20.154 | 21.211 |
| tree-dense-four-threads | 31.905 | 29.991 | 21.401 |
| repo-fn-file-list | 4.080 | 4.138 | 3.842 |
| tree-compressed-zstd | 3.537 | 3.383 | 2.086 |

[Benchmark samples and environment](evidence/literal-scan-and-codec-scratch-linux.json),
[repository profiles](evidence/literal-scan-and-codec-scratch-profile.json),
[stdout controls](evidence/literal-scan-and-codec-scratch-stdout.json)

Separate dense numbered-output probes on each runner used byte-identical
results within each comparison. Their wall medians in milliseconds show
the effect of stdout storage on timing.

| Run | Sink | Prior Kujo rg | Kujo rg | Blood |
| --- | --- | ---: | ---: | ---: |
| intermediate | regular | 87.751 | 88.680 | 53.627 |
| intermediate | tmpfs | 33.762 | 32.186 | 35.698 |
| intermediate | discard | 15.379 | 13.700 | 17.235 |
| final | regular | 149.301 | 130.577 | 149.212 |
| final | tmpfs | 28.900 | 26.811 | 30.670 |
| final | discard | 13.081 | 11.046 | 14.715 |

## Scoped Linux controls in milliseconds

These are paired optimized search-component builds in an x86-64 Linux VM.
Each case validates stdout and exit status, then uses five warmups and
31 samples with stdout discarded. The archive controls use system zstd.
They measure local hot-path behavior separately from hosted full executables.
The separate count control uses 61 pairs after five warmups and the final
count code. The scoped parallel sparse count moved from 31.765 ms to
29.356 ms wall time and from 18.886 ms to 18.598 ms CPU time. An
exploratory version credited bytes in an incomplete record
before observing a later NUL. The final shortcut requires a trailing newline.

| Workload | Prior wall | Prior CPU | Candidate wall | Candidate CPU |
| --- | ---: | ---: | ---: | ---: |
| dense-prefixed | 50.965 | 49.255 | 50.787 | 46.281 |
| dense-tree-serial | 51.474 | 23.873 | 47.220 | 23.170 |
| sparse-serial | 30.997 | 17.022 | 22.375 | 16.898 |
| sparse-parallel | 30.121 | 18.304 | 29.458 | 17.906 |
| repo-paths | 12.067 | 8.485 | 12.478 | 8.951 |
| tree-zstd | 11.561 | 6.301 | 12.807 | 6.615 |

A separate syscall control still observed 1,349 opened-handle validations
and 2,530 positional reads on the sparse serial fixture. The rule-free walk
saved one root metadata probe. The zstd control dropped from 22 to 18 memory
mappings and from nine to five unmaps. Its local wall times varied between
sessions. The control binary with the original codec scratch also showed
mixed results. A separate 101-pair probe measured 7.831 to 7.722 ms
median CPU time for gzip and 5.581 to 5.560 ms for zstd against the
previous round's code. Gzip wall time rose in that profile and in the final
hosted run, while the intermediate hosted median fell. This evidence
shows a mixed gzip result.
[Paired measurements and syscall counts](evidence/literal-scan-and-codec-scratch-local.json)

## Verification

| Platform | Pinned-oracle passes | Capability skips |
| --- | ---: | ---: |
| linux-arm64 | 233 | 0 |
| linux-x64 | 233 | 0 |
| macos-arm64 | 231 | 1 |
| macos-x64 | 231 | 1 |
| windows-x64 | 227 | 3 |

Both CLI entry points completed the differential tests with zero failures.
The hosted CLI and native API integration tests also passed. The scoped Mac
search tests passed 62 cases with one added traversal regression. A separate
optimized Mac control matched pinned ripgrep across 150 comparisons. The
vendored walker tests passed 219 cases. Shipcheck passed
16/16.

Use the qualification workflow to build the locked release executables
and reproduce the same workload definitions. The local controls use the
same source implementations with a scoped executable and are diagnostic.
[Qualification workflow](../../.github/workflows/native-search-qualification.yml)

RunLedger receipt
`2026-12-14-gpt-6-qualify-sparse-literal-search-and-native-codec-scratch-changes-against-blood-001`.
