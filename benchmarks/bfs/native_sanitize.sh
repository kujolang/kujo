#!/bin/sh
# Run after the differential checks. No instrumented process enters the race.
set -eu
root=$(CDPATH='' cd "$(dirname "$0")/../.." && pwd)
validation=${1:?supply a completed validation directory}
out=$(mktemp -d "$validation/sanitized.XXXXXX")
echo "$out"
for name in aliases fixed0 dynamic0; do
  # LLVM's address sanitizer only instruments functions carrying this attribute.
  sed '/^define /s/ {$/ sanitize_address {/' "$validation/l8-$name/target.ll" > "$out/$name.ll"
  "$LLVM_BIN/clang" -O1 -g -DLEVEL=8 -fsanitize=address,undefined \
    -fno-sanitize-recover=all -fno-omit-frame-pointer \
    "$root/src/bin/kujo-llvm/runtime.c" "$out/$name.ll" -o "$out/$name"
  "$out/$name" > "$out/$name.out"
  cmp "$validation/$name.out" "$out/$name.out"
done
