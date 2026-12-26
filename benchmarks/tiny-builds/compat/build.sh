#!/bin/sh
set -eu
cd "$(dirname "$0")/../../.."
out=${1:-target/compat}
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/empty"
for tool in cat wc grep; do
    file="benchmarks/tiny-builds/compat/$tool.kujo"
    target/debug/kujo-tiny native --batch1-layout --allow-fs-read "$file" -o "$out/$tool"
    PATH="$tmp/empty" target/debug/kujo-tiny native --batch1-layout --allow-fs-read "$file" -o "$tmp/$tool"
    cmp "$tmp/$tool" "$out/$tool"
done
