#!/bin/bash
set -euo pipefail
node subtitles.cjs
bash mix.sh "$@"
ffmpeg -v error -y -i picture.mp4 -i mix.m4a -i Kujo-40.srt -map 0:v -map 1:a -map 2:s -c:v copy -c:a copy -c:s mov_text -metadata:s:s:0 language=eng -disposition:s:0 0 -movflags +faststart Kujo-40.mp4
