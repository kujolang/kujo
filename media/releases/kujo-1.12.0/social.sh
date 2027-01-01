#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p frames
ffmpeg -y -v error -i plates.mp4 -vf 'crop=800:720:560:180,format=gray' -start_number 0 frames/%d.png
node reel.mjs --preview
node reel.mjs | ffmpeg -y -v error -f rawvideo -pix_fmt rgba -s 1080x1920 -r 30 -i - -vf hue=s=0 -c:v libx264 -preset veryfast -crf 15 -threads 6 -pix_fmt yuv420p -movflags +faststart Social-silent.mp4
ffmpeg -y -v error -i Social-silent.mp4 -i Drop.flac -map 0:v -map 1:a -c:v copy -af alimiter=limit=0.68:level=false:latency=true -c:a aac -b:a 256k -movflags +faststart Kujo-1.12-Social.mp4
ffmpeg -y -v error -ss 1.7 -i Kujo-1.12-Social.mp4 -frames:v 1 Cover.png
