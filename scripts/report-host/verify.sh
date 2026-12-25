#!/usr/bin/env bash
set -euo pipefail
runner=$(command -v "${1:-kujo}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"$runner" run --allow-fs-read --allow-fs-write --allow-fs-delete --allow-process-exec --allow-clock \
  scripts/report-host/check.kujo -- "$runner" "$(command -v php)" "$(command -v node)" "$(command -v python3)" "$work/stop"
