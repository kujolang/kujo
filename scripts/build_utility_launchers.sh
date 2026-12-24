#!/usr/bin/env bash
# Use the native-find packed dynamic layout. Keep the host glibc loader for
# the embedded VM and link the GCC unwind runtime from its archive.
set -euo pipefail
case "$(rustc -vV)" in
    *"host: x86_64-unknown-linux-gnu"*) ;;
    *) echo "These launchers require x86_64 Linux with glibc 2.36+" >&2; exit 2 ;;
esac
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32
link=$(mktemp -d)
trap 'rm -r -- "$link"' EXIT
bash benchmarks/native-find/linux_packed_linker.sh "$link"
for name in kujo du awk jq; do
    cargo rustc --locked --release -j 2 --no-default-features \
        --features runtime-network,utility-tools --bin "$name" -- \
        -C linker="$link/cc" -C linker-flavor=gcc -C link-arg=-Wl,-z,pack-relative-relocs
done
