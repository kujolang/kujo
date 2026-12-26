#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
out=target/batch3
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
for t in cut tr tail diff find du xargs; do
  flags=()
  case $t in tr) flags+=(--allow-fs-read);; find|xargs) flags+=(--allow-process-exec --allow-fs-read);; *) flags+=(--allow-fs-read);; esac
  src=benchmarks/tiny-builds/batch3/$t.kujo
  target/debug/kujo-tiny native "${flags[@]}" "$src" -o "$tmp/$t"
  PATH=/nonexistent target/debug/kujo-tiny native "${flags[@]}" "$src" -o "$tmp/$t.check"
  cmp "$tmp/$t" "$tmp/$t.check"
  mv "$tmp/$t" "$out/$t"
  wc -c "$out/$t"
done
