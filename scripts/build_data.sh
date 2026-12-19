#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
KUJO_DATA_PROFILE=1 cargo build --release --locked --no-default-features --features data-runner --bin kujo-data
