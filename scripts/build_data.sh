#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# Optimize across the VM, parser, and runner without changing the full CLI profile.
CARGO_PROFILE_RELEASE_LTO=fat KUJO_DATA_PROFILE=1 cargo build --release --locked --no-default-features --features data-runner --bin kujo-data
