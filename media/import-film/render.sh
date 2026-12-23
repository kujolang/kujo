#!/bin/bash
set -eu -o pipefail
node film.mjs | ffmpeg -loglevel error -y -f rawvideo -pix_fmt rgba -s 1920x1080 -r 60 -i - -i score.flac -af "asetrate=38400,aresample=48000,volume=3dB,atrim=end_sample=1224000,afade=t=out:st=24:d=1.5" -c:v libx264 -preset veryfast -crf 13 -pix_fmt yuv420p -c:a aac -b:a 256k -movflags +faststart Kujo.mp4
