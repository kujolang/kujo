#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
node assemble.mjs | ffmpeg -loglevel error -y -f image2pipe -framerate 24 -vcodec mjpeg -i - -i Mix.wav -map 0:v -map 1:a -vf 'scale=in_range=full:out_range=tv,format=yuv420p' -c:v libx264 -threads 5 -preset fast -crf 16 -maxrate 7300k -bufsize 11000k -g 48 -c:a aac -b:a 224k -movflags +faststart Kujo-1.12-Motion.mp4
ffmpeg -v error -y -ss 8.6 -i Kujo-1.12-Motion.mp4 -frames:v 1 Cover.png
