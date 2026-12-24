# One million pixels, two radix passes

[Golden retriever comparison](retriever/README.md) measures Kujo, Blood and Rust with one worker each on the same Intel Mac.

[Packed array measurements](PACKED.md) cover the original script on the newer VM, with parallel and single-worker results.

This reproduces the workload described in [@bebuu_ai's video](https://x.com/bebuu_ai/status/2136088251610108306) with an original Kujo cat. The post reports Rattle 9.87 ms, Blood 10.58 ms and Rust 10.67 ms. Its hardware, code, record layout, timing boundaries and summary statistic were unavailable. Use the local Rust row for a same-machine comparison.

[VM optimization follow-up](PROFILE.md) includes new 108-run measurements for this script and a packed storage variant. The original measurements below remain the source for the two films.

## Local results

| Implementation | Mean | Median | p95 | Min | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| Kujo VM | 2270.67 ms | 2366.00 ms | 2549.00 ms | 1836.00 ms | 2628.00 ms |
| Rust | 14.37 ms | 13.75 ms | 22.43 ms | 10.21 ms | 24.38 ms |

The Kujo VM took 158.0× as long as optimized Rust on average for this workload. All 216 measured restores and both warm-ups passed.

[All 108 observations per implementation and both warm-ups](results.json) are in milliseconds. The table uses the arithmetic mean, median and nearest-rank p95. Each run starts from the restored image and gets a fresh Fisher–Yates shuffle using the same Park–Miller sequence in both programs. All times cover a single sort. The runs were sequential, Kujo first, on a shared desktop without CPU isolation. Background load, power management and temperature can affect the measurements.

- Intel Core i7-9750H, macOS 26.6.2 x86_64, 2026-12-24.
- Installed Kujo 1.11.0 with explicit VM dispatch. Binary SHA-256 `c256eedb7ab6629590de998fa066145ec8ce1f9b758a5350cdea366fc26f3e1b`. The clock is `current_timestamp()` in whole milliseconds. Decimal places on the mean come from averaging.
- Rust 1.96.0, `rustc -O`, 64-bit native records and monotonic `Instant`. The algorithm matches but storage and execution differ from the VM's dynamic values.

## What is timed

Each record holds `gray * 1_000_000 + row * 1000 + column`. The least significant radix digit is the column. The next digit is the row. Both implementations initialize two 1,000-bin histograms, count both digits in one scan, compute exclusive offsets and stably scatter twice. The second pass restores row-major order. Scratch space for a million records is reused.

Loading, packing, shuffling, verification, output and startup are outside the timer. Both implementations check every packed record against the original after each sort, including the excluded warm-up. A mismatch aborts the run.

The built-in image generator used the Kujo dither hero contract with “front-facing tabby cat portrait with piercing eyes, pointed ears and long whiskers”. The finalized 1916 × 821 binary print is [cat.webp](cat.webp). The rightmost 821 × 821 square, resized with nearest-neighbor sampling to 1000 × 1000, supplies [cat.gray](cat.gray), one byte per pixel.

## Reproduce

Run from this directory with a 64-bit Rust compiler, Kujo 1.11.0 and Node 22 or newer. The VM run takes several minutes on the measured machine. Keep other workloads idle for comparisons.

```sh
set -e
work=$(mktemp -d)
kujo check radix.kujo
kujo run --vm --scheduler-no-timeout radix.kujo > "$work/kujo.txt"
rustc -O radix.rs -o "$work/rust"
"$work/rust" > "$work/rust.txt"
node report.cjs "$work/kujo.txt" "$work/rust.txt" > "$work/results.json"
cat "$work/results.json"
node report.cjs
```

With no arguments the reporter verifies the archived summary, sample counts and image digest. To render new measurements, use your verified report in place of results.json in a separate copy.

## Film

For the updated constant-speed cuts, see [the packed VM films](PACKED.md#films). The instructions below reproduce the earlier baseline.

The silent H.264 films use the complete Kujolang.ai SVG and Departure Mono Regular. The renderer checks font registration. It uses the first measured permutation for the scrambled state, samples enlarged pixels from the column pass and resolves the full portrait. Tile movement and the split between passes illustrate the sort. Only the endpoints represent benchmark measurements.

The original 34-second comparison shows three published figures alongside the local Kujo mean. The second cut uses only local means. Both start with a rotating tile shuffle. The timer then advances at 2,400× slow motion through the faster results and changes scale for the remaining Kujo time. The footer shows the active scale. No frames or audio from the reference are included.

```sh
cd film
npm ci
node film.cjs --preview
./render.sh
./render.sh --local
```

FFmpeg with libx264 is required. The renderer leaves existing MP4s untouched. Generated previews and exports stay local.
