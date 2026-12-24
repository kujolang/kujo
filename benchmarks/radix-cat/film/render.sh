#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
name=kujo-radix
if [[ " $* " == *" --packed "* ]]; then
  name+=-packed
else
  (cd .. && node report.cjs)
fi
if [[ " $* " == *" --local "* ]]; then name+=-local; fi
node film.cjs "$@" | ffmpeg -hide_banner -loglevel error -n \
  -f rawvideo -pixel_format rgba -video_size 1800x1080 -framerate 60 -i - \
  -an -c:v libx264 -pix_fmt yuv420p -preset veryfast -crf 16 \
  -movflags +faststart "$name.mp4"
