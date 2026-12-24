#!/bin/sh
# Link just the opt-in Linux batch frontend as a static PIE. Build the shared
# library normally so compiler and runner continue to agree on the artifact ABI.
set -eu
cargo rustc --locked --release --no-default-features --features runtime-network \
    --bin kujo-light -- -C target-feature=+crt-static -C relocation-model=pic
file=target/release/kujo-light
LC_ALL=C readelf -h "$file" | grep -E 'Type: +DYN'
if LC_ALL=C readelf -l "$file" | grep INTERP; then
    echo "Expected a static PIE" >&2
    exit 1
fi
