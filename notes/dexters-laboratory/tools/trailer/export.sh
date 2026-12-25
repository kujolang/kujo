#!/bin/sh
set -eu
out=${FILM:?Set FILM to the local trailer workspace}
cp tools/trailer/Night-Shift.srt "$out/"
ffmpeg -v error -y -i "$out/assets/picture.mp4" -i "$out/assets/mix.wav" -i "$out/Night-Shift.srt" \
    -map 0:v:0 -map 1:a:0 -map 2:s:0 -c:v copy -c:a aac -b:a 224k -ar 48000 \
    -c:s mov_text -metadata:s:s:0 language=eng -disposition:s:0 0 \
    -metadata title="Night Shift — Dexter’s Laboratory" \
    -metadata comment="A fictional forensic training lab built in Blood." \
    -movflags +faststart "$out/Night-Shift.mp4"
ffmpeg -v error -y -ss 44.7 -i "$out/Night-Shift.mp4" -frames:v 1 -q:v 2 "$out/Night-Shift.jpg"
ffmpeg -v error -y -i "$out/Night-Shift.mp4" -map 0 -vf scale=1280:720:flags=lanczos \
    -c:v libx264 -threads 4 -preset veryfast -crf 21 -c:a copy -c:s copy \
    -movflags +faststart "$out/Night-Shift-mobile.mp4"
