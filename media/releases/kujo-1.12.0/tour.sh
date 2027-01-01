#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
node tour.mjs --preview
node tour.mjs | ffmpeg -y -v error -f rawvideo -pix_fmt rgba -s 1920x1080 -r 30 -i - -vf hue=s=0 -c:v libx264 -preset veryfast -crf 17 -maxrate 2080k -bufsize 3000k -threads 6 -pix_fmt yuv420p Tour-silent.mp4
