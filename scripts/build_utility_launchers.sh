#!/usr/bin/env bash
# Build a relocatable prefix. No installation or changes to the user's PATH.
set -euo pipefail
case "$(rustc -vV)" in
    *"host: x86_64-unknown-linux-gnu"*) ;;
    *) echo "These launchers require x86_64 Linux with glibc" >&2; exit 2 ;;
esac
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32
target=${CARGO_TARGET_DIR:-target}
dest=$target/utility-tools
if [[ -e "$dest" ]]; then
    echo "$dest already exists. Choose a fresh CARGO_TARGET_DIR or move the old prefix." >&2
    exit 1
fi
common=(--locked --release -j 2 --no-default-features --features runtime-network,utility-tools)
cargo test "${common[@]}" --test utility_cli
cargo build "${common[@]}" --bin kujo --bin du --bin awk --bin jq
mkdir -p "$target"
stage=$(mktemp -d "$target/utility-tools.XXXXXXXX")
trap 'if [[ -d "$stage" ]]; then rm -r -- "$stage"; fi' EXIT
mkdir -p "$stage/bin"
for name in kujo du awk jq; do
    install -m 755 "$target/release/$name" "$stage/bin/$name"
    "$stage/bin/$name" --help >/dev/null
done
mv -T "$stage" "$dest"
