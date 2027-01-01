#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p frames
ffmpeg -y -v error -i plates.mp4 -vf 'crop=800:720:560:180,format=gray' -start_number 0 frames/%d.png
node wide.mjs --preview
node wide.mjs | ffmpeg -y -v error -f rawvideo -pix_fmt rgba -s 1920x1080 -r 30 -i - -vf hue=s=0 -c:v libx264 -preset veryfast -crf 17 -threads 6 -pix_fmt yuv420p -movflags +faststart Wide-silent.mp4
node mix-wide.mjs
ffmpeg -v error -y -i Wide-silent.mp4 -i Mix.wav -map 0:v -map 1:a -c:v copy -c:a aac -b:a 256k -movflags +faststart Kujo-1.12-Wide.mp4
ffmpeg -v error -y -ss 2 -i Kujo-1.12-Wide.mp4 -frames:v 1 Cover.png
