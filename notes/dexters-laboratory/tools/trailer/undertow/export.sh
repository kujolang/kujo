#!/bin/sh
set -eu
cd "${FILM:?Set FILM to the trailer workspace}/Undertow"
test "$(ffprobe -v error -select_streams v:0 -show_entries stream=nb_frames -of default=nw=1:nk=1 picture.mp4)" = 1062
ffmpeg -v error -y -i picture.mp4 -i assets/mix.wav -map 0:v -map 1:a -c:v copy \
    -af volume=-1.4dB -c:a aac -b:a 224k -movflags +faststart \
    -metadata title="Dexter’s Laboratory — Undertow" Undertow.mp4
ffmpeg -v error -y -ss 33.6 -i Undertow.mp4 -frames:v 1 -q:v 2 poster.jpg
ffmpeg -v error -y -i Undertow.mp4 -vf scale=1280:720:flags=lanczos -c:v libx264 \
    -threads 4 -preset veryfast -crf 18 -maxrate 4800k -bufsize 6500k -c:a copy \
    -movflags +faststart Undertow-mobile.mp4
