#!/usr/bin/env bash
# Single-file experimental Linux release. No external plugin search path.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(rustc -vV | grep '^host:')" == 'host: x86_64-unknown-linux-gnu' ]]
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo rustc --locked --release --lib --crate-type cdylib -- --cfg kujo_pdf_image
image="$(realpath "$CARGO_TARGET_DIR/release/libkujo.so")"
nm -D --defined-only "$image" | grep ' T kujo_pdf_v1$'
KUJO_PDF_IMAGE="$image" cargo rustc --locked --release --bin kujo -- --cfg kujo_lazy_pdf
