# Kujo vs Grace and Ichor

[Byte buffers and hardware acceleration](linux-bytes/README.md) covers CRC32C, the sieve, Base64 and application checks.

[Floating-point execution](linux-float/README.md) covers N-body, spectral norm, Mandelbrot and application scoring.

[Sparse dictionary performance](linux-dict/README.md) compares each VM change, loop timings and application results.

[Modular fills and integer dictionary follow-up](linux-fills/README.md) compares the two affected workloads against the previous main, Grace and Ichor, with application checks.

[Complete 17-workload Linux comparison](linux-17/README.md) · [Time and memory scorecard](linux-17/medians.md)

[Numeric and sort rerun](linux-numeric/README.md) compares the optimized VM with main, the previous branch, 1.11.0, Grace and Ichor. [All Kujo rounds](linux-numeric/rounds.md) show the differences by workload.

[Optimized Linux rerun](linux-optimized/README.md) compares the updated VM with fresh Grace, Ichor and Kujo release measurements.

[See the matched before-and-after runtime measurements](IMPROVEMENTS.md) for subsequent Kujo optimizations.

On this Intel Linux guest, Kujo 1.11.0 with automatic JIT had the lowest median time for SHA-256 and beat Ichor on Base64. Grace led the other seven tests. Kujo paid a large memory cost for sorting and JSON. For code that runs today, the largest gains came from eliminating repeated work.

## Same-machine results

Median wall time in milliseconds, lower is better. Bold indicates the lowest local median. The last two columns reproduce the [published Ryzen 7 9700X results](https://github.com/egoist/grace/blob/v0.3.6/bench/results_ichor.json) for context only.

| Workload | Kujo | Grace | Ichor | Published Grace | Published Ichor |
|---|---:|---:|---:|---:|---:|
| SHA-256, 64 MiB | **1,023.27** | 1,474.17 | 5,678.43 | 27.424 | 602.622 |
| Base64 round trip, 32 MiB | 401.64 | **76.04** | 1,084.68 | 8.348 | 110.381 |
| JSON, 100k objects | 773.01 | **36.84** | 123.34 | 4.978 | 15.175 |
| Sort, 2M integers | 3,643.78 | **77.14** | 232.32 | 8.504 | 28.380 |
| Collatz, 1 through 1M | 5,300.92 | **333.25** | 1,063.40 | 75.585 | 205.334 |
| LCG, 50M steps | 3,030.83 | **1.22** | 2.78 | 0.081 | 0.248 |
| Mandelbrot, 2000² × 200 | 87,922.26 | **381.03** | 9,852.07 | 81.749 | 2,299.008 |
| Vector sum, 500 × 1M | 8,752.35 | **12.12** | 31.63 | 2.029 | 3.003 |

[Raw samples](samples.csv) · [Time and memory by engine](medians.md) · [Reproduction and port differences](REPRODUCE.md)

The [original benchmark](https://github.com/egoist/grace/blob/v0.3.6/bench/vs_ichor.py) covers 17 workloads. This subset covers four library operations and four numerical kernels. Churn, CRC32C, hashmap, heap, n-body, quicksort, sieve, spectral norm and sum_proved remain unmeasured. The poster's 4.21× geometric mean applies only to its original pair and full suite.

## Where to improve Kujo

1. **Keep integer data compact through sort.** Kujo used 551 MiB peak RSS versus 15–17 MiB for the native entries. The whole run includes array construction, sorting, validation and teardown. Profile those phases separately on current main. The [packed VM path](../radix-cat/PACKED.md) already handles some local arrays. Check whether concatenation, calling sort or enabling the JIT forces expansion. Extend packed storage through sorting while preserving the input array and mixed-type ordering rules.
2. **Avoid building unused JSON objects.** Kujo used 223 MiB versus 17 MiB for Grace and 10 MiB for Ichor to read and count a 7.8 MB array. Test a validating streaming count when only the length is needed. Preserve malformed-input, nesting, numeric and size checks. Benchmark full field access separately before claiming a general parser improvement.
3. **Measure numeric loop promotion.** Mandelbrot took 87.9 seconds versus 0.38 seconds for Grace and 9.85 seconds for Ichor. The same Kujo LCG took 22,340 ms in the VM and 3,031 ms with automatic JIT, a 7.4× improvement. Ichor took 410 ms with algorithm optimization disabled. Check which operations leave compiled code in Collatz and Mandelbrot. Test specialization for checked integer arithmetic and floating-point loops with exits before adding workload-specific optimizations.
4. **Separate buffer construction from codec time.** Kujo peaked at 132 MiB for SHA-256 and 111 MiB for Base64. Profile the cost of concatenating blocks and investigate a bounded byte builder. Test codec throughput independently using prebuilt inputs.

## What changes in application code

- [Jump ahead in the LCG](jump.kujo) if only the final state matters. Composing powers of the transformation reduces 50 million transitions to 26 loop iterations. The median fell from 3,031 ms to 52.48 ms (57.7×), including startup.
- [Move the sum outside the loop](hoisted.kujo) when the vector stays fixed and arithmetic is exact. The median fell from 8,752 ms to 676 ms (12.9×). Peak RSS stayed near 276 MiB because both versions still construct the array.

These are separate source-level experiments. Grace and Ichor can optimize these patterns during compilation. Silent overflow, observable intermediate values, mutations or floating-point rounding can invalidate such rewrites in other programs.

## Measurement limits

Measured December 30, 2026 in Colima, Ubuntu Linux 6.8.0-117 x86-64, Intel Core i7-9750H, six virtual CPUs. The guest exposed AVX2 and lacked SHA-NI. This matters for the SHA result. Repeat on a SHA-enabled machine before assuming the ranking transfers.

Kujo used the [official Linux x64 release](https://github.com/kujolang/kujo/releases/tag/v1.11.0) with experimental `run --auto-jit`. Grace 0.3.6 and [Ichor tag v0.4.1](https://github.com/yetone/ichor/tree/v0.4.1) used native release builds. Ichor reports 0.4.0 internally, as recorded upstream. Native build time is excluded. Kujo pays for loading source, compiling bytecode and any JIT work in each process.

Grace's Linux timer measures process launch through exit and peak RSS. Three trials per entry, no excluded warm-up, rotating order for the primary entries. The jump control and vector cases ran in a second batch. The original uses a warm-up and five or seven alternating rounds. The host was shared and some runs varied substantially. For example, Kujo Base64 ranged from 393 to 722 ms. Treat small differences and launch-dominated timings cautiously.
