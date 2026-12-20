#!/bin/sh
# Run after the differential checks. No instrumented process enters the race.
set -eu
root=$(CDPATH='' cd "$(dirname "$0")/../.." && pwd)
validation=${1:?supply a completed validation directory}
level=${2:-8}
case "$level" in 8|9|10) ;; *) exit 2;; esac
out=$(mktemp -d "$validation/sanitized.XXXXXX")
echo "$out"
for name in aliases fixed0 dynamic0; do
  # LLVM's address sanitizer only instruments functions carrying this attribute.
  sed '/^define /s/ {$/ sanitize_address {/' "$validation/l$level-$name/target.ll" > "$out/$name.ll"
  "$LLVM_BIN/clang" -O1 -g -DLEVEL="$level" -fsanitize=address,undefined \
    -fno-sanitize-recover=all -fno-omit-frame-pointer \
    "$root/src/bin/kujo-llvm/runtime.c" "$out/$name.ll" -o "$out/$name"
  "$out/$name" > "$out/$name.out"
  cmp "$validation/$name.out" "$out/$name.out"
done
