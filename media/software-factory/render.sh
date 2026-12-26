#!/bin/bash
set -eu -o pipefail
node film.mjs | ffmpeg -loglevel error -n -f rawvideo -pix_fmt rgba -s 1920x1080 -r 60 -i - -i action.flac -af 'volume=-1dB,afade=t=out:st=24.6:d=0.9' -vf format=yuv420p,hue=s=0 -c:v libx264 -preset veryfast -crf 14 -pix_fmt yuv420p -c:a aac -b:a 256k -movflags +faststart Software-Factory.mp4
