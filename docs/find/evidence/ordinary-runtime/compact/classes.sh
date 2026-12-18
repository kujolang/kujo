#!/usr/bin/env bash
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
probe=docs/find/evidence/ordinary-runtime/compact/classes.rs
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export CARGO_TARGET_DIR="$tmp/target"
for rev in a1e4f317 e52786eb; do
  mkdir "$tmp/$rev"
  git archive "$rev" vendor/globset-0.4.22 | tar xf - -C "$tmp/$rev"
  crate="$tmp/$rev/vendor/globset-0.4.22"
  cp "$probe" "$crate/classes.rs"
  printf '\n[[bin]]\nname = "classes"\npath = "classes.rs"\n' >> "$crate/Cargo.toml"
  if [[ -e "$tmp/Cargo.lock" ]]; then cp "$tmp/Cargo.lock" "$crate/"; fi
  (cd "$crate" && cargo build --release --offline --bin classes)
  cp "$crate/Cargo.lock" "$tmp/"
  cp "$tmp/target/release/classes" "$tmp/$rev/probe"
  # Force recompilation of just this crate, which has the same version in both arms.
  (cd "$crate" && cargo clean --release -p globset)
done
echo 'revision build_ns_per_set ns_per_path matches'
for _ in {1..5}; do
  for rev in a1e4f317 e52786eb e52786eb a1e4f317; do
    printf '%s ' "$rev"
    "$tmp/$rev/probe"
  done
done
