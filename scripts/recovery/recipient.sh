#!/usr/bin/env bash
set -euo pipefail
runner=$1
cd "$2"
shasum -a 256 -c SHA256SUMS
for mode in --vm --interpreter; do
  run=("$runner" run "$mode" --untrusted --allow-fs-read replay.kujo -- orders.json us)
  test "$("${run[@]}" 0)" = '{"USD":125}'
  status=0
  failure=$("${run[@]}" 1 2>&1) || status=$?
  test "$status" = 4
  grep -F 'recorded HTTP 503' <<<"$failure"
done
