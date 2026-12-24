#!/usr/bin/env bash
# Run only in a fresh extraction of the preview kit.
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"
mkdir programs
test "$(uname -sm)" = "Linux x86_64"
echo '0d69dc1693ef04755c9bf4a1cb3c005e30824798434bf4ee850da39326129ce8  pong.kujo' | sha256sum -c -
for name in filter spills quote; do
    ./kujo native "$name.kujo" --stats --allow-stdin --allow-stdout -o "$name" >"$name.stats"
    cat "$name.stats"
    ./kujo native "$name.kujo" --allow-stdin --allow-stdout -o "programs/$name"
    cmp "$name" "programs/$name"
    readelf -hlWd "$name" >"$name.elf"
    grep -Eq 'Machine:.*X86-64' "$name.elf"
    grep -Eq 'LOAD.* R E +0x1000' "$name.elf"
    grep -Eq 'GNU_STACK.* RW +0x10' "$name.elf"
    if grep -Eq 'DYNAMIC|INTERP|NEEDED|RWE' "$name.elf"; then exit 1; fi
    ./kujo run --vm "$name.kujo" <"$name.in" >"$name.vm"
    "./$name" <"$name.in" >"$name.out"
    cmp "$name.expected" "$name.vm"
    cmp "$name.vm" "$name.out"
    cp "$name.in" "$name.expected" programs/
done
grep -Eq 'spill_bytes=[1-9][0-9]*$' spills.stats
for name in denied pong; do
    rc=0
    ./kujo native "$name.kujo" --allow-stdin --stats -o "$name" >"$name.out" 2>"$name.err" || rc=$?
    test "$rc" = 4
    test ! -s "$name.out"
    test ! -e "$name"
done
grep -F 'capability denied: stdout' denied.err
grep -F 'unsupported native' pong.err
(cd programs && sha256sum filter spills quote) >executables.sha256
if test -f reference.sha256; then cmp reference.sha256 executables.sha256; fi
