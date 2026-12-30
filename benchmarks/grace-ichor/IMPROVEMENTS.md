# Kujo runtime changes on the Grace and Ichor workloads

[Raw measurements](compared.csv) · [Runner](compare.kujo) · [Original Linux comparison](README.md)

This comparison isolates the changes from `078b839c` to `6639896f` on the same Intel i7-9750H Mac running macOS 26.6.2. Both builds used the same Rust 1.96.0 compiler and options. All eight workload files are unchanged. Each row shows the median of three complete processes per build. Peak memory is the median of those processes' maximum resident set sizes.

| Workload | Before ms | After ms | Before / after | Before MiB | After MiB |
|---|---:|---:|---:|---:|---:|
| json | 776.61 | 80.69 | 9.62× | 241.80 | 10.86 |
| tail_lcg | 6340.45 | 37.20 | 170.45× | 3.61 | 3.54 |
| sort | 4201.67 | 3041.57 | 1.38× | 537.82 | 18.93 |
| vec_sum | 7792.01 | 245.55 | 31.73× | 133.50 | 7.43 |
| collatz | 36201.47 | 14160.16 | 2.56× | 3.79 | 3.75 |
| mandelbrot | 201098.69 | 46735.71 | 4.30× | 3.64 | 3.60 |
| sha256 | 755.79 | 780.71 | 0.97× | 131.75 | 131.70 |
| base64 | 320.45 | 345.76 | 0.93× | 142.47 | 142.47 |

The biggest memory saving was sorting, down **96.5%**. The largest absolute time saving was Mandelbrot, down **154 seconds**. A separate check increased vector passes from 500 to 500,000 and returned the expected 248998078500000 within a five-second timeout.

## What changed

- **Numeric loops** (`c6ede3ab`). The VM decodes short floating-point arithmetic sequences, stores and exit tests into operations that use local slots directly. Integer loops can branch on arithmetic with literal operands and update a local with checked division or multiplication followed by addition. A type change or failed guard resumes ordinary dispatch. Float operations retain their original order.
- **Packed arrays** (`5ba5775a`). Eligible local ranges, concatenated ranges and sorted copies use contiguous unsigned 32-bit cells. Sorting still preserves the input. Unsupported reads, incompatible writes and shadowed builtins fall back to ordinary values.
- **JSON** (`13c90c54`). An immediate `len(parse_json(text))` can validate and count a top-level array without building its elements. Unsupported inputs and parse errors return to the normal parser. This result applies to counting array elements. Reading the fields still requires a full parse.
- **Loop optimization** (`6639896f`). The VM can skip repeated affine updates when all intermediate integer operations are safe and only the final state is observable. It can also reuse a packed sum when the array is invariant and the builtin cannot change. Both optimizations preserve the final counter. The benchmarks execute their original loops, without substituting the hand-optimized scripts.

SHA-256 and Base64 are controls. Neither codec changed. Both had slightly slower medians in the three-round run. A separate [12-round control run](controls.csv) found nearly identical medians for SHA-256 (729.29 vs 724.49 ms) and Base64 (310.81 vs 310.56 ms). In particular, the optimized LCG time largely measures process and harness overhead.

## Reproduce

Build each revision in a clean checkout, copying the executable outside the target directory before switching revisions.

```bash
export OPENSSL_NO_VENDOR=1 OPENSSL_DIR=/usr/local/opt/openssl@3
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build --locked --release --no-default-features --features runtime-network --bin kujo -j 5
```

From the benchmark directory, copy the scripts into a scratch directory and generate the identical 7,827,791-byte payload using the fixture section of `prepare.sh`. Use a fixed Kujo 1.11.0 installation to drive the two executables.

```bash
scratch=$(mktemp -d)
cp *.kujo "$scratch/"
sed -n '/^awk /,/^test .*payload/p' prepare.sh > "$scratch/payload.sh"
cd "$scratch"
bash payload.sh
kujo run compare.kujo /absolute/path/before /absolute/path/after > compared.csv
sed 's/^for name in .*/for name in ["sha256", "base64"] {/;s/for r in \[1,2,3\]/for r in range(1,13)/' compare.kujo > controls.kujo
kujo run controls.kujo /absolute/path/before /absolute/path/after > controls.csv
```

The runner alternates before/after, after/before, before/after. It checks the exit status and expected checksum for every child. Wall time includes spawning macOS `/usr/bin/time -l`, CLI startup, source compilation, execution, output capture and exit. No warm-up is excluded. Both revisions accept `--auto-jit` as a compatibility flag for the checked VM. Neither emits native machine code. The earlier Linux tests used the published release and a different timer. Grace and Ichor were not remeasured in this experiment.
