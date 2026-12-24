# Where the pixel sort spends its time

The [original benchmark](README.md) timed only the histogram, prefix sum and two stable scatter passes. The first run of this experiment used the installed 1.11.0 VM. This follow-up uses the same library VM via the smaller kujo-run executable, built at 2fdebd35 before the dispatch change and 307615a2 after it.

## Patched VM results

| Implementation | Mean | Median | p95 | Time relative to Rust |
| --- | ---: | ---: | ---: | ---: |
| Kujo VM, original arrays | 177.42 ms | 171.50 ms | 205.00 ms | 12.52× |
| Kujo VM, dense dictionaries | 26.06 ms | 25.00 ms | 34.00 ms | 1.84× |
| Optimized Rust | 14.18 ms | 13.88 ms | 19.55 ms | 1.00× |

All 324 measured restores and three warm-ups matched the complete original image. [Raw data](profile-results.json) records every observation. These are sequential runs on the same i7-9750H Mac as the original experiment. The machine reported CPU speed limits and was shared with other workloads. The ratios apply to this workload and host.

The historical 2,270.67 ms mean was 12.8× the patched mean for the unchanged script. That comparison spans two builds and different background load. Switching to dense storage on the patched VM improved the mean by a further factor of 6.8. The generic array representation remains a bottleneck.

## Profile

An installed VM measurement of four sorts including setup and shuffles reported 0.410 ms parsing, 0.432 ms compiling and 41,333 ms inside the VM. Instrumentation and background compilation affected that trace. Do not use its wall time as a benchmark result.

A 10-second macOS sample of the symbolized baseline runner, sampled every 2 ms, showed these top-of-stack counts. The main thread waiting for the VM worker is excluded. The sample covers setup and shuffles as well as sorting.

| Worker location | Samples |
| --- | ---: |
| VM instruction dispatch | 1,402 |
| memmove | 685 |
| Array element writes | 346 |
| Value cloning | 341 |
| Value destruction | 148 |

The three large loops compile to 41, 34 and 36 bytecode instructions per element. Some instructions already execute together. Previously the local fast path stopped at the modulo or division and returned to general dispatch. A dynamic Value occupies 136 bytes in this build, against 8 bytes for a dense integer cell. One million cells occupy about 130 MiB vs 7.6 MiB per buffer. Scatter writes spread across many pages.

On a diagnostic copy, placing clock reads after counting and the first scatter split the first baseline sort into 1,164 ms for initialization and counting, 690 ms for prefix sums plus column distribution and 731 ms for row distribution. The same diagnostic copy after the patch took 29, 65 and 75 ms respectively on its first run. The profile is separate from the 108-run comparison.

## Runtime change

The VM recognizes counted histogram and bucket distribution loops by their local bytecode and data dependencies. It batches at most 4,096 iterations per entry, borrows uniquely owned destination slices and updates integer cells directly. Positive literal division and remainder use a precomputed reciprocal when both operands fit in 32 bits. Wider positive integers use ordinary division.

The first iteration follows normal dispatch. Shared destinations, overlapping local slots, incompatible types and unsupported code shapes retain the generic path. A failed guard resumes at the first incomplete iteration. No partial writes from that iteration have been committed, so normal dispatch preserves exception order. Tracing, cancellable execution and JIT runs retain the existing backedge policy. Dense dictionary profiling disables the dense path.

## Reproduce

From the checkout root on a 64-bit machine, with Rust, Node 22+ and Bash installed, run

```sh
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_PROFILE_RELEASE_STRIP=none CARGO_INCREMENTAL=0
cargo build --release --no-default-features --bin kujo-run --locked
runner="$PWD/target/release/kujo-run"
cd benchmarks/radix-cat
./compare.sh "$runner" "$(mktemp -d)/results"
```

The array run uses the original radix.kujo unchanged. The second run uses a generated copy with dense integer dictionaries for the records, scratch and both counters. Consecutive keys starting at zero select Kujo's existing packed representation. Scratch is populated before timing. The same histogram initialization, shifts via integer division, stable scatters, shuffled records, warm-up and assertions run in both variants. The raw logs and generated copy are retained in the output directory. The archived report combines the two Kujo series and their shared Rust control. Compare only sort times. The setup, shuffle and equality checks are still VM work outside the timer.
