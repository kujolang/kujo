#!/usr/bin/env bash
# Run in benchmarks/radix-cat with a freshly built VM and a new output directory.
set -euo pipefail
runner=${1:?supply an absolute path to kujo-run}
out=${2:?supply a new directory for raw samples}
mkdir "$out"
"$runner" check.kujo
"$runner" packed.kujo
rustc -O radix.rs -o "$out/rust"
"$runner" radix.kujo > "$out/default.txt"
"$out/rust" > "$out/rust.txt"
RAYON_NUM_THREADS=1 "$runner" radix.kujo > "$out/serial.txt"
for mode in default serial; do
    node report.cjs "$out/$mode.txt" "$out/rust.txt" > "$out/$mode.json"
done
