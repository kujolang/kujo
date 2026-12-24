#!/usr/bin/env bash
# Match the Linux native-find link experiment. Only the final launchers use
# static PIE. Keep the loadable Kujo runtime and build dependencies dynamic.
set -eu
case "$(rustc -vV)" in
    *"host: x86_64-unknown-linux-gnu"*) ;;
    *) echo "These launchers require x86_64 Linux with glibc" >&2; exit 2 ;;
esac
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32
for name in kujo du awk jq; do
    cargo rustc --locked --release -j 2 --no-default-features \
        --features runtime-network,utility-tools --bin "$name" -- \
        -C target-feature=+crt-static -C link-arg=-Wl,-z,pack-relative-relocs
done
