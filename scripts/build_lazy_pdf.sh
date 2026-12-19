#!/usr/bin/env bash
# Single-file experimental Linux release. No external plugin search path.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(rustc -vV | grep '^host:')" == 'host: x86_64-unknown-linux-gnu' ]]
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
# The CLI retains all default features. Only the renderer image excludes
# the JIT, whose exported symbols would keep a second VM linked into it.
cargo rustc --locked --release --lib --no-default-features --features runtime-pdf \
    --crate-type cdylib -- --cfg kujo_pdf_image
image="$(realpath "$CARGO_TARGET_DIR/release/libkujo.so")"
exports="$(nm -D --defined-only "$image" | awk '$2 == "T" {print $3}')"
[[ "$exports" == kujo_pdf_v1 ]] || { echo "Unexpected PDF image exports" >&2; exit 1; }
stat -c 'PDF image bytes %s' "$image"
KUJO_PDF_IMAGE="$image" cargo rustc --locked --release --bin kujo -- --cfg kujo_lazy_pdf
