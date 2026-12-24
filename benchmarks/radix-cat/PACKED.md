# Packed integer arrays on the original pixel sort

Kujo averaged **6.85 ms** across two sets of 108 measured restores. The single-worker Kujo control averaged **12.41 ms** and the original single-threaded Rust program averaged **16.64 ms**. Each set used a fresh process and one excluded warm-up per implementation. All 648 measured restores and six warm-ups passed. The [raw observations](packed-results.json) include the warm-ups separately.

| Run order | Kujo default | Kujo serial | Rust |
| --- | ---: | ---: | ---: |
| Default → Rust → serial | 6.90 ms | 14.27 ms | 18.39 ms |
| Serial → Rust → default | 6.80 ms | 10.55 ms | 14.90 ms |

The default VM used up to **six Rayon workers** on this host. Rust and the Kujo serial control used one thread for the sort. The comparison measures the local implementations as run. It does not establish performance against parallel Rust. The [reference post](https://x.com/bebuu_ai/status/2136088251610108306) reports 10.58 ms for Blood and 10.67 ms for Rust. Kujo's default mean fell below those figures in both sets. Blood was not run locally. The reference machine, code, timing boundaries and statistic are unknown.

## What changed

- The VM can store private local integer arrays as contiguous 4-byte cells. The previous dynamic representation used 136 bytes per cell on this machine. No change to Kujo syntax or the array API is needed.
- The optimization applies to arrays of at least 256 integers in the unsigned 32-bit range, with restricted uses proven from the enclosing function. Slots that could escape through captures, aliasing or unsupported operations retain ordinary storage. Writes of signed negatives, larger integers or mixed values materialize ordinary arrays. Negative indices and immutable binding checks still apply.
- Local bytecode operations now handle packed reads, copies, writes and checked arithmetic. This also speeds up the shuffle outside the timed interval.
- Counting and stable distribution operate directly on packed slices. For eligible runs of 131,072 through 4,194,304 elements and at most 4,096 bins, the VM can use a shared pool capped at six workers. Workers count their own input partitions. Each scatter worker receives disjoint output slices in input order, preserving stability. Overlapping or invalid offsets fall back to ordered execution. The serial path shares one quotient between adjacent digits.
- The existing JIT, tracing and cancellable paths stay outside this optimization. The runtime does not recognize the image, script name, dimensions, seed or expected answer.

The [previous profile](PROFILE.md) identified VM dispatch and large array elements as the main costs. In an untimed diagnostic copy after this change, six runs measured 1–2 ms for initialization and counting, 3 ms for prefix sums plus the first scatter, and 2–5 ms for the final scatter. These probes did not supply the table above.

## Reproduction and limitations

The Kujo source, Rust source and input match commit 2fdebd35 byte for byte. Both still use the same seeded shuffles, two stable base-1000 passes, full record checks and original timing boundaries. See the [original method](README.md). The machine was an Intel Core i7-9750H Mac on macOS 26.6.2, with Rust 1.96.0 and the development VM via kujo-run. The host was shared. macOS reported changing CPU speed limits, so both run orders and all samples are retained. Kujo's clock resolves whole milliseconds. The decimals are averages.

From the checkout root, with Bash, Node 22+ and Rust installed, run

```sh
set -e
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
export CARGO_PROFILE_RELEASE_STRIP=none CARGO_INCREMENTAL=0
cargo build --release --no-default-features --bin kujo-run --locked
runner="$PWD/target/release/kujo-run"
cd benchmarks/radix-cat
work=$(mktemp -d)
unset RAYON_NUM_THREADS
./packed.sh "$runner" "$work/first"
RAYON_NUM_THREADS=1 "$runner" radix.kujo > "$work/serial.txt"
"$work/first/rust" > "$work/rust.txt"
"$runner" radix.kujo > "$work/default.txt"
node report.cjs "$work/default.txt" "$work/rust.txt"
node report.cjs "$work/serial.txt" "$work/rust.txt"
node verify-packed.cjs "$runner"
RAYON_NUM_THREADS=1 node verify-packed.cjs "$runner"
```

The last two commands run an independent untimed check. A temporary copy returns the intermediate array and checks every final record against the original image and position. Node compares all one million intermediate records with a stable sort of the first permutation. This also exercises returning a packed local to ordinary Kujo code.

## Films

The local cut compares the three configurations on one Mac. The shorter cut places the published figures beside the local VM result. Those figures come from a different setup. Both use the [same artwork and illustrative tile animation](README.md#film) at a constant 2,400× slowdown. Each local finish time comes from all 216 measured samples, excluding warm-ups. The display rounds to hundredths of a millisecond.

From this directory with Node 22+, FFmpeg and libx264 installed, run

```sh
cd film
npm ci
./render.sh --packed --local
./render.sh --packed
```

The silent 1800 × 1080, 60 fps outputs are `kujo-radix-packed-local.mp4` (45.95 seconds) and `kujo-radix-packed.mp4` (34 seconds). The encoder refuses to overwrite an existing film.
