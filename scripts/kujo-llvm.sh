#!/bin/sh
# Compile trusted source to LLVM bitcode. No ambient effect grants.
set -eu
if [ "$#" -ne 4 ] || [ "$1" != --allow-clock ]; then
  echo "usage: $0 --allow-clock LEVEL INPUT.kujo NEW_DIRECTORY" >&2
  exit 2
fi
case "$2" in
  [0-7]) lowering=$2 ;;
  8|9|10) lowering=8 ;;
  *) exit 2 ;;
esac
root=$(CDPATH='' cd "$(dirname "$0")/.." && pwd)
L=${LLVM_BIN:-$(dirname "$(command -v llvm-link)")}
issuer=${KUJO_LLVM:-"$root/target/release/kujo-llvm"}
mkdir "$4"
"$issuer" --allow-clock "$lowering" "$3" > "$4/source.ll"
"$L/clang" -std=c11 -Wall -Werror -O2 -DLEVEL="$2" -emit-llvm -c "$root/src/bin/kujo-llvm/runtime.c" -o "$4/runtime.bc"
"$L/llvm-dis" "$4/runtime.bc" -o "$4/runtime.ll"
# Use the runtime's target layout for all pointer-sized LLVM operands.
sed -n '/^target /p' "$4/runtime.ll" > "$4/target.ll"
cat "$4/source.ll" >> "$4/target.ll"
"$L/llvm-link" "$4/runtime.bc" "$4/target.ll" -o "$4/module.bc"
"$L/opt" -passes='default<O2>,verify' "$4/module.bc" -o "$4/program.bc"
if [ "$2" -ge 8 ]; then
  "$L/clang" -O2 "$4/program.bc" -o "$4/program"
fi
