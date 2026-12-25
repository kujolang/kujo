#!/bin/sh
set -eu
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp seed.kujo catalog.kujo "$work"
(
  cd "$work"
  mkdir pages
  kujo run --untrusted --allow-fs-write seed.kujo
  build() {
    kujo run --untrusted --allow-fs-read --allow-fs-write catalog.kujo
    test "$(find pages -name '*.html' | wc -l)" -eq "$1"
  }
  touch stop-after-8000
  build 8000
  rm stop-after-8000
  build 10000
  build 10000
  echo edited >pages/1.html
  status=0
  kujo run --untrusted --allow-fs-read --allow-fs-write catalog.kujo >failure 2>&1 || status=$?
  test "$status" -eq 4
  grep -Fq 'Unexpected content at pages/1.html' failure
  test "$(cat pages/1.html)" = edited
) >"$work/result"
cat "$work/result"
diff -u results.jsonl "$work/result"
