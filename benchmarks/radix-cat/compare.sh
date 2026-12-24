#!/usr/bin/env bash
# Usage: ./compare.sh /absolute/path/to/kujo-run NEW_OUTPUT_DIRECTORY
set -euo pipefail
runner=${1:?supply an absolute path to kujo-run}
out=${2:?supply a new directory for raw samples}
mkdir "$out"
"$runner" check.kujo

# Dense integer dictionaries grow in order. Pre-fill scratch so the random
# writes in both timed implementations target already allocated cells.
sed -e 's/:= range(0, n)/:= {}/' -e 's/:= range(0, 1000)/:= {}/' \
    -e '/pixels\[i\] = record/a\
        scratch[i] = i
' radix.kujo > "$out/dense.kujo"
rustc -O radix.rs -o "$out/rust"
"$runner" radix.kujo > "$out/array.txt"
"$runner" "$out/dense.kujo" > "$out/dense.txt"
"$out/rust" > "$out/rust.txt"
for layout in array dense; do
    node report.cjs "$out/$layout.txt" "$out/rust.txt" > "$out/$layout.json"
done
