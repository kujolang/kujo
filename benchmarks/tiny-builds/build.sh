#!/bin/sh
# Rebuild with no external tools available during ELF emission.
set -eu
cd "$(dirname "$0")/../.."
out=${1:-target/tiny}
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/empty"
for tool in wc cat grep wc-l; do
    source_file="benchmarks/tiny-builds/$tool.kujo"
    target/debug/kujo-tiny native --allow-fs-read "$source_file" -o "$out/$tool"
    PATH="$tmp/empty" target/debug/kujo-tiny native --allow-fs-read "$source_file" -o "$tmp/$tool"
    cmp "$tmp/$tool" "$out/$tool"
done
