#!/bin/bash
set -euo pipefail
node subtitles.cjs
ffmpeg -v error -y -i voice.wav -af 'loudnorm=I=-16:TP=-2:LRA=9' -ar 48000 -ac 1 -c:a aac -b:a 160k narration.m4a
ffmpeg -v error -y -i picture.mp4 -i narration.m4a -i Kujo-40.srt -map 0:v -map 1:a -map 2:s -c:v copy -c:a copy -c:s mov_text -metadata:s:s:0 language=eng -disposition:s:0 0 -movflags +faststart Kujo-40.mp4
