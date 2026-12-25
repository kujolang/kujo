# One golden retriever, one worker per sort

[Four-language Linux run](four/README.md) adds Rattle and reruns all four implementations in the same guest.

Kujo had the lowest mean in all three run orders. Each row contains 108 measured restores per language after one excluded warm-up per process.

| Order | Kujo VM | Rust | Blood |
| --- | ---: | ---: | ---: |
| Kujo → Rust → Blood | 13.97 ms | 18.66 ms | 19.47 ms |
| Rust → Blood → Kujo | 14.10 ms | 18.77 ms | 19.33 ms |
| Blood → Kujo → Rust | 13.18 ms | 16.37 ms | 19.84 ms |
| **Mean of 324** | **13.75 ms** | **17.93 ms** | **19.55 ms** |

An unrelated build started during the [first attempt](contended.json). It is excluded in full. The table uses a complete repeat after the build finished. This was a shared machine, with [macOS CPU speed limits](cpu-limits.txt) ranging from 48% to 55% during the repeat. Compare these particular implementations within this session. The timings are specific to this host, input, compiler configuration and record layout.

All three programs ran as native macOS processes on one Intel Core i7-9750H Mac. Kujo ran the original bytecode benchmark in the VM with `RAYON_NUM_THREADS=1`. Blood and Rust used sequential loops. The shuffles, image and checks were identical. Timing includes the two histograms, prefix sums and stable scatter passes, excluding the shuffle and final check. Every restore had to match all one million original records.

The [Kujo](../radix.kujo) and [Rust](../radix.rs) sources are unchanged. The script stages the dog as `cat.gray` in a scratch directory to keep the original file lookup. The binary dither print in dog.webp was generated for Kujo. Its 821 × 821 square at (1040, 0) was scaled to 1000 × 1000 with nearest-neighbor sampling and stored as one byte per pixel in dog.gray.

## Compiler and timing boundaries

[Blood 0.0.22](https://github.com/anomalyco/blood/releases/tag/v0.0.22) ships macOS binaries for Apple Silicon only. The Linux x86-64 release archive matched GitHub's SHA-256 `f2189452575967f00d754e8a9c67dc6a915f9d8e8110b65514dcf52547e20b7b`. The compiler reported 0.0.22 (#22a8a91f). Only compilation of [the Blood source](radix.blood) to LLVM IR used a Linux VM. It was shut down before measurements.

The native Blood result measures its emitted sort function compiled with Homebrew Clang 23.1.0 at -O3. This is a custom Intel macOS build. The Blood entry point makes the sort reachable for IR emission. The host calls the compiler's internal sort through a two-slice adapter. The build links diagnostic labels into the same object and supplies aborting trap handlers. It preserves the generated loop body and checks. The original Rust harness surrounds the Blood call, including the adapter and returned count assertion in the timing. Rust 1.96.0 used -O and the same x86-64-v3 target as Blood. Both use 64-bit records. Kujo transparently packs eligible arrays into 32-bit cells. Kujo reports whole milliseconds, so decimal places in its mean come from averaging.

## Reproduce

With the two .blood files together in an isolated directory under Linux x86-64, run the following with Blood 0.0.22 and copy the output directory to the Mac.

```sh
blood build retriever.main --emit ir -o ../ir
```

On Intel macOS use the [release VM build instructions](../PACKED.md#reproduction-and-limitations). From this directory run the following with LLVM 23 on PATH, replacing the IR directory with its location.

```sh
set -e
export PATH="/usr/local/opt/llvm/bin:$PATH"
out=$(mktemp -d)
runner="$(cd ../../.. && pwd)/target/release/kujo-run"
./build.sh /path/to/ir "$out"
./verify.sh "$out" "$runner"
./measure.sh "$out" "$runner"
node report.cjs "$out" > "$out/samples.json"
```

The untimed verifier compares the first intermediate buffer to an independent stable sort and checks the final records. The reporter keeps the first warm-up in each array and excludes it from the mean. Each round runs the executables one at a time and rotates the starting language. The film reads the archived [samples](samples.json). Run `npm ci` and `./render.sh --retriever` in [film](../film). Its 2,400× replay illustrates the means. The moving tiles and split between passes are illustrative.

### Reproducing the measurements

The recorded runs used the original Rust FFI harness at 3abd1362. New
Blood and Rattle runs use the standalone native.cpp control with the same
seed, permutations, two-slice ABI and stable scatter checks. The timer
ends on return before checking the returned count. Remeasure both controls
together when comparing new results. Neither control links into Kujo.
