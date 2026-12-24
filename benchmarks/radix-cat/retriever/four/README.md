# One million pixels with Kujo, Rattle, Blood and Rust

Each implementation restores the same [golden retriever](../dog.webp) from the same sequence of shuffled records. All ran in one Ubuntu 26.04 x86-64 Lima guest on an Intel Core i7-9750H Mac. This is a new comparison. The earlier [three-language results](../README.md) were on macOS and used a different Blood build.

| Milliseconds per restore | Kujo | Rattle | Rust | Blood |
| --- | ---: | ---: | ---: | ---: |
| Kujo → Rust → Blood → Rattle | 10.29 | 15.98 | 16.25 | 16.98 |
| Rust → Blood → Rattle → Kujo | 10.25 | 16.10 | 15.54 | 17.00 |
| Blood → Rattle → Kujo → Rust | 10.60 | 15.43 | 16.31 | 17.01 |
| Rattle → Kujo → Rust → Blood | 10.42 | 15.94 | 21.46 | 22.89 |
| **Mean** | **10.39** | **15.86** | **17.39** | **18.47** |
| Median | 9.74 | 15.27 | 16.09 | 16.74 |

Kujo had the lowest mean in all four orders. Rattle had the second-lowest overall mean, with Rust ahead of it in the second round. Host [CPU speed limits](cpu-limits.txt) fell late in the last round, when Rust and Blood were slower. All measured samples are included. The size of those gaps is sensitive to the shared host.

## Method

Each process ran alone among the four, pinned to guest CPU 0 with `taskset`. The host scheduler can still move that virtual CPU. The guest had two virtual CPUs and 4 GiB of memory. We set `RAYON_NUM_THREADS=1` to disable parallel distribution in Kujo. The other sorts use sequential loops. Four rounds rotate who starts so each implementation occupies each position once. Each process resets the seed to 42, performs one excluded warm-up and measures 108 restores. The [samples](samples.json) keep the warm-up as the first entry in each array. The film shows the arithmetic means of all 432 measured restores per language.

The guest wall clock stepped backward in a preliminary run (−108 ms). We rejected the entire preliminary set. The staged copy changes only the two current_timestamp() calls to performance_now(). All four timers are monotonic in the published run.

The [original Kujo script](../../radix.kujo) and [Rust reference](../../radix.rs) still read the filename cat.gray, staged here with the bytes of dog.gray. Each timed operation builds two histograms, computes prefix sums and performs two stable scatters. Each record carries its grayscale value and original pixel index. The shuffle and full output check are outside the timer. An untimed check also compares the intermediate buffer with a separate stable sort for the first permutation.

[Rattle](radix.rt) and [Blood](../radix.blood) use the same Rust driver and clock as Rust, replacing only the timed sort with an exported function. Their timing includes the foreign call and returned count check. Kujo runs through kujo-run, uses monotonic performance_now() in milliseconds and transparently packs eligible arrays into 32-bit cells. The three native sorts use 64-bit records. This compares these implementations with their own compiler and storage choices. Differences in clocks, system load and memory traffic affect small gaps.

## Toolchains

- Kujo from 539ef371 built with Rust 1.96.0 in release mode without default features. The Linux build used system OpenSSL 3.5 development libraries, LTO off and 16 codegen units.
- Rust 1.96.0 with `-O -C target-cpu=x86-64-v3`.
- [Blood 0.0.22](https://github.com/anomalyco/blood/releases/tag/v0.0.22), Linux x86-64, release static library with optimization level 3 and Clang 21.1.8.
- [Rattle at 3237c1496](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle) with whole-program O3 and an unproved link. No formal verification is claimed. We used the [oh-meh build](https://github.com/oh-meh/rattle-unofficial-build/releases/tag/3237c14-1) and core library. The compiler binary matched the [BackendCat build](https://github.com/BackendCat/rattle-prebuilt/releases/tag/rattle-3237c1496) with SHA-256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`. Both are unofficial.

## Reproduction

Use a disposable x86-64 Linux environment with AVX2, Bash, GNU sed, taskset, Node, the above tools on PATH and CPU 0 available. From this directory with Rattle's library directory in RATTLE_LIB and the absolute path of kujo-run in KUJO_RUN, run

```sh
set -e
out=$(mktemp -d)
./build.sh "$RATTLE_LIB" "$out"
check="$(cd ../.. && pwd)/verify-packed.cjs"
(cd "$out" && RAYON_NUM_THREADS=1 node "$check" "$KUJO_RUN")
./measure.sh "$out" "$KUJO_RUN"
node ../report.cjs "$out" --four > "$out/samples.json"
```

To render the archived results, run `npm ci` and `./render.sh --four` in [film](../../film). The timer replays the measured means at 2,400× slow motion. The enlarged tiles and relative duration of each pass are illustrative.
