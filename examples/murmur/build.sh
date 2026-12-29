#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
kujo run "${SSG_REPO:-../../../ssg}/build.kujo" -- --no-aliases
kujo run publish.kujo
