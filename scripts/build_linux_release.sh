#!/usr/bin/env bash
# Build the single executable used by both the native and npm Linux x64 archives.
set -euo pipefail
rustc -vV | grep -Fx 'host: x86_64-unknown-linux-gnu'
KUJO_LINUX_PACKAGE=1 cargo rustc --release --locked --bin kujo -- -C target-feature=+crt-static
