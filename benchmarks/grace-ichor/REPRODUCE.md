# Reproduce the comparison

Use an empty Linux x86-64 scratch directory. Copy these Kujo files and shell scripts there. Install Bash 4+, awk, sed, gzip, git, curl, coreutils and a C compiler for Grace's process timer. Review the upstream bootstrap binaries before execution.

```bash
set -euo pipefail
git clone -q --depth 1 --branch v0.3.6 https://github.com/egoist/grace gracesrc
git clone -q --depth 1 --branch v0.4.1 https://github.com/yetone/ichor ichorsrc
test "$(git -C gracesrc rev-parse HEAD)" = f70bf317bf4245f1bfd6d8107bd5efdad660384f
test "$(git -C ichorsrc rev-parse HEAD)" = dd901a1809332f64df8f48bc96625f3eb9e211ab
(cd gracesrc && sh bootstrap/build.sh)
(
    cd ichorsrc
    mkdir -p build
    gzip -dc bootstrap/ichor_stage0.linux-x64.gz >build/seed
    chmod +x build/seed
    ./build/seed build compiler/ichorc.ichor -o build/ichor
    ./build/ichor --version
)
archive=kujo-v1.11.0-linux-x64.tar.gz
curl -fLO "https://github.com/kujolang/kujo/releases/download/v1.11.0/$archive"
echo "f9d517b45cfcfb97248002f9564f69300898079f5d79149c9dd31d06827dd3d4  $archive" | sha256sum -c -
tar xzf "$archive"
./kujo --version
bash prepare.sh
bash run.sh >samples.csv
```

For a quick check use `ROUNDS=1 bash run.sh json sha256`. A failed child or checksum mismatch stops the run. Inspect exit status before using a partial CSV.

The shell builds the upstream programs and calls the same Linux process timer as Grace. All Kujo workloads run from source. The two JSON programs have only their input path changed. Grace's Mandelbrot source comes from the parity case embedded in its driver. All expected outputs come from that driver.

The primary Kujo column uses experimental `--auto-jit` throughout, including any VM fallback. The `vm` control forces bytecode. The `scalar` control uses Ichor with algorithm optimization disabled. The `jump` and `hoisted` rows are separate Kujo algorithm experiments. Never substitute their times for the primary scripts.

## Workload differences

- SHA-256 and Base64 use the same bytes. Every offset touched upstream is divisible by 4096, so the leading byte of each page is always 17 or 5. Kujo repeats a page then concatenates 8 MiB blocks. All construction and checksum work is timed.
- JSON reads the same 7,827,791-byte file and checks the top-level count. Kujo materializes runtime values. The native entries use compact document representations.
- Sort uses two ranges to initialize storage, fills the same 2M-element sequence and checks ascending order and the rolling checksum. Kujo returns a sorted array. Both native entries sort in place.
- Kujo replaces tail calls with a loop and uses positive integer remainder for the 31-bit mask. No product overflows signed i64. The jump variant composes the affine transformation by repeated squaring because only the final state is observable.
- Vector sum uses Kujo's built-in sum on each pass. All inputs and partial sums fit exactly in binary64. The hoisted variant computes one reduction and multiplies by 500 because the array is unchanged.
- Collatz and Mandelbrot follow the scalar loops, including both escape checks and the double-precision operation order of Grace's Mandelbrot source.

Run `./kujo run summary.kujo` in the scratch directory to summarize a complete three-round samples.csv.
