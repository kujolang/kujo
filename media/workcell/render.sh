#!/bin/bash
set -euo pipefail
track=score.flac
if [[ -f voice.json ]]; then
  [[ -f narrate.mjs ]] || { echo "Copy the narration helper per SKILL.md" >&2; exit 1; }
  ffmpeg -loglevel error -y -i "$track" -ar 48000 -c:a pcm_s24le bed.wav
  node narrate.mjs --mix
  track=mix.wav
fi
duration=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$track")
awk -v duration="$duration" 'BEGIN {exit !(duration>=29.99 && duration<=30.01)}' || { echo "Supply a 30-second track" >&2; exit 1; }
node film.mjs | ffmpeg -loglevel error -n -f rawvideo -pix_fmt rgba -s 1920x1080 -r 30 -i - -i "$track" -c:v libx264 -preset veryfast -crf 14 -pix_fmt yuv420p -c:a aac -b:a 256k -movflags +faststart Grid-Rush.mp4
