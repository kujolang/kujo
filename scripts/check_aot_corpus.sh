#!/usr/bin/env bash
# Linux x86-64. External tools check the result only after the compiler exits.
set -euo pipefail
root=$PWD
compiler="$root/target/debug/kujo"
fixtures="$root/tests/fixtures/native"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp"/{a,b,empty} "$root/target/aot-corpus"
build() {
    local dir=$1 locale=$2 zone=$3
    shift 3
    (
        cd "$tmp/$dir"
        for name; do cp "$fixtures/$name.kujo" .; done
        for name; do
            env -i PATH="$tmp/empty" LC_ALL="$locale" TZ="$zone" HOME="$PWD" \
                KUJO_TEST_VARIANT="$dir" "$compiler" native "$name.kujo" -o "$name"
        done
        sha256sum -c "$fixtures/SHA256SUMS"
    )
}
build a C UTC input pressure limits
sleep 1
build b C.UTF-8 Pacific/Honolulu limits pressure input
for name in input limits pressure; do
    exe="$tmp/a/$name"
    cmp "$exe" "$tmp/b/$name"
    LC_ALL=C readelf -hlWd "$exe" | tee "$tmp/report"
    grep -Eq 'Machine:.*X86-64' "$tmp/report"
    grep -Eq 'Entry point address: *0x4000b0' "$tmp/report"
    grep -Eq 'LOAD.* R E +0x1000' "$tmp/report"
    grep -Eq 'GNU_STACK.* RW +0x10' "$tmp/report"
    if grep -Eq 'INTERP|DYNAMIC|NEEDED|RWE' "$tmp/report"; then exit 1; fi
    cp "$exe" "$root/target/aot-corpus/"
done
