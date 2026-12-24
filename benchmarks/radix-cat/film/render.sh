#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
name=kujo-radix
crf=16
if [[ " $* " == *" --four "* ]]; then
  name+=-four
  crf=20
elif [[ " $* " == *" --retriever "* ]]; then
  name+=-retriever
  crf=20
elif [[ " $* " == *" --packed "* ]]; then
  name+=-packed
else
  (cd .. && node report.cjs)
fi
if [[ " $* " == *" --local "* ]]; then name+=-local; fi
node film.cjs "$@" | ffmpeg -hide_banner -loglevel error -n \
  -f rawvideo -pixel_format rgba -video_size 1800x1080 -framerate 60 -i - \
  -an -c:v libx264 -pix_fmt yuv420p -preset veryfast -crf "$crf" \
  -movflags +faststart "$name.mp4"
