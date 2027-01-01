#!/bin/bash
set -eo pipefail
mkdir -p work
node verify.mjs
ffmpeg -nostats -hide_banner -i Kujo-1.12.0.mp4 -map 0:a:0 -af 'ebur128=peak=true' -f null - 2>&1 | tail -13 >loudness.txt
cat loudness.txt
