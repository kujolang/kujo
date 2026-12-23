#!/bin/bash
set -eu -o pipefail
node sound.mjs
node film.mjs | ffmpeg -loglevel error -y -f rawvideo -pix_fmt rgba -s 1920x1080 -r 60 -i - -f f32le -ar 48000 -ac 2 -i master.f32 -c:v libx264 -preset veryfast -crf 16 -pix_fmt yuv420p -c:a aac -b:a 256k -movflags +faststart Kujo.mp4
