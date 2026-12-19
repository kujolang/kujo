#!/usr/bin/env bash
# Bound linked test executables on a hosted Linux runner. Keep every failure.
set -euo pipefail
status=0
features=find-fd,search-rg,search-pcre2
suite() {
  cargo +1.96.0 test --locked --features "$features" --no-fail-fast "$@" || status=1
}
cargo +1.96.0 fmt --check || status=1
cargo +1.96.0 check --locked --features "$features" --bins
suite --lib --bins
# Integration tests can exceed the runner's free space if linked together.
mapfile -t names < <(cargo +1.96.0 metadata --locked --no-deps --format-version 1 |
  jq -r '.packages[] | select(.name == "kujolang") | .targets[] | select(.kind == ["test"]) | .name' | sort)
test "${#names[@]}" -gt 0
printf 'Integration test targets: %s\n' "${#names[@]}"
for ((offset=0; offset<${#names[@]}; offset+=12)); do
  batch=("${names[@]:offset:12}")
  flags=()
  for name in "${batch[@]}"; do flags+=(--test "$name"); done
  suite "${flags[@]}"
  for name in "${batch[@]}"; do
    find target/debug/deps -maxdepth 1 -type f -executable -name "$name-*" -delete
  done
done
suite --doc
for runtime in vm dual; do
  target/debug/kujo test --runtime "$runtime" || status=1
done
for crate in ignore-0.4.35 globset-0.4.22 walkdir-2.5.0; do
  cargo +1.96.0 test --manifest-path "vendor/$crate/Cargo.toml" --lib --no-fail-fast || status=1
done
exit "$status"
