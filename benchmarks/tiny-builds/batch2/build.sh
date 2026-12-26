#!/bin/sh
set -eu
cd "$(dirname "$0")/../../.."
out=target/batch2
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
for t in "$@";do
  write=""
  case "$t" in sort) write="--allow-fs-write --allow-process-exec";; uniq) write="--allow-fs-write";; esac
  source=benchmarks/tiny-builds/batch2/$t.kujo
  target/debug/kujo-tiny native $write --allow-fs-read "$source" -o "$tmp/$t"
  PATH=/nonexistent target/debug/kujo-tiny native $write --allow-fs-read "$source" -o "$tmp/check-$t"
  cmp "$tmp/$t" "$tmp/check-$t"
  mv "$tmp/$t" "$out/$t"
  wc -c "$out/$t"
done
