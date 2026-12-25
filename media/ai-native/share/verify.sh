#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
base=https://kujo-ai-native-film-5bd74a.devio-digital.workers.dev
file=Kujo-AI-Native.mp4
url="$base/$file"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "$base/" | grep -q '<video controls'
for asset in poster.png captions.vtt transcript.txt K.svg DepartureMono-Regular.woff2; do
  curl -fsSL "$base/$asset" | cmp - "public/$asset"
done
test "$(curl -fsS -r 4194288-4194351 -o "$tmp/seek" -w '%{http_code}' "$url")" = 206
dd if="../$file" bs=16 skip=262143 count=4 2>/dev/null | cmp - "$tmp/seek"
curl -fsS -r -128 "$url" | cmp - <(tail -c 128 "../$file")
test "$(curl -sS -r 99999999- -o /dev/null -w '%{http_code}' "$url")" = 416
curl -fsS "$url" | cmp - "../$file"
echo "Verified player assets, byte ranges, invalid range and exact MP4"
