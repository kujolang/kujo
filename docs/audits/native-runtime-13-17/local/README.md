# Intel Mac engineering runs

macOS Darwin 25.6.0, i7-9750H, Rust 1.96.0, Apple Clang 17.0.0,
Go 1.27.4. Shared laptop. CPU speed limit was 51% at launch.
These observations cannot establish rollout eligibility.

## XV · Call sweep

Run `phase15/sweep.sh BASE TRIAL` from the repository root using the full
benchmark path. The release binaries used native-default at a7d2dcaa
and 554f25fc, with hashes in forward-launch.json in that order.
Each size uses twelve rotated processes per implementation. Each process
receives a different seed per round. All outputs matched independent
sequential integer evaluation. For each process discard the first call
and take the median of the next 30, then the median across processes.
The last column amortizes a batch and excludes Kujo entry and timing
overhead. Short kernels are dominated by fixed costs. The two launch
orders had trial/control startup ratios of 1.012 and 1.038 respectively
(the second uses XII as the numerator). Both paired intervals span 1.
Recompute with phase12/launch.kujo and the hashes in each file.

| Steps | XII ns | Trial ns | Speedup | Composed C ns |
|---:|---:|---:|---:|---:|
| 1 | 13987.75 | 14055.5 | 1 | 4.05 |
| 2 | 14218 | 14194 | 1 | 4.63 |
| 4 | 14124.5 | 14119 | 1 | 7.64 |
| 8 | 14444.75 | 14035.5 | 1.03 | 19.39 |
| 16 | 14275 | 14930.75 | 0.96 | 4.83 |
| 32 | 14925.5 | 14593 | 1.02 | 6.37 |
| 64 | 15036.25 | 14748.25 | 1.02 | 11.24 |
| 128 | 15498.75 | 14939.25 | 1.04 | 25.66 |
| 256 | 14734.25 | 14681.75 | 1 | 5.5 |
| 512 | 14765.5 | 14948.75 | 0.99 | 7.68 |
| 1024 | 14869 | 15236.5 | 0.98 | 12.21 |
| 2048 | 14739.5 | 14846.75 | 0.99 | 22.22 |
| 4096 | 14276.25 | 14380.5 | 0.99 | 54.69 |
| 8192 | 14309.25 | 14493.75 | 0.99 | 146.24 |
| 16384 | 14767.75 | 14282 | 1.03 | 3.42 |
| 32768 | 15289.25 | 14112.25 | 1.08 | 5.86 |
| 80000 | 18057.75 | 14560.75 | 1.24 | 352.42 |

## XVII · Standalone build and launch

The [method](../../../../benchmarks/cross-language/native-runtime/phase17/README.md)
uses a prebuilt debug Kujo driver with no default features, optimized
output and runtime integer arguments. All 75 outputs matched.
Medians in ms from cold.jsonl, 15 observations per treatment.

| Tool | Build | Whole process | Executable bytes |
|---|---:|---:|---:|
| Kujo via rustc | 704.934 | 43.439 | 335264 |
| Clang | 242.417 | 42.642 | 8488 |
| Rust | 568.842 | 46.921 | 335376 |
| Go fresh cache | 9075.640 | 44.630 | 2513360 |
| Go reused cache | 450.320 | 43.091 | 2513360 |

The Kujo program took 1.019× the Clang process time on this reduction.
Its build took 2.91× as long as Clang. The compiler example is outside
the shipping CLI. Two compiler tests and 24 VM differential pairs passed.
