#!/usr/bin/env bash
# Compare the same source and numeric arguments, including signed remainder.
set -euo pipefail
compiler=${1:?path to checked_aot}
driver=${2:?path to kujo}
src=$(dirname "$0")/reduce.kujo
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"$compiler" "$src" "$work/app"
for n in 0 1 16 255 256 257 16384 80000; do
  for seed in 0 197 -41; do
    "$driver" run --vm "$src" "$n" "$seed" >"$work/expected"
    "$work/app" "$n" "$seed" >"$work/actual"
    cmp "$work/expected" "$work/actual"
  done
done
printf 'print(read_file("missing"))\n' >"$work/reject.kujo"
if "$compiler" "$work/reject.kujo" "$work/rejected"; then exit 1; fi
test ! -e "$work/rejected"
