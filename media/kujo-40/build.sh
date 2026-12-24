#!/bin/bash
set -euo pipefail
node film.mjs | ffmpeg -v error -y -f rawvideo -pix_fmt rgba -s 1920x1080 -r 24 -i - -vf hue=s=0 -c:v libx264 -preset veryfast -crf 18 -pix_fmt yuv420p picture.mp4
