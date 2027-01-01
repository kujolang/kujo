#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p work/frames
if [[ ! -s work/frames/575.png || plates.mp4 -nt work/frames/575.png ]];then
 ffmpeg -y -v error -i plates.mp4 -vf 'crop=800:720:560:180,format=gray,lutyuv=y=if(gte(val\,250)\,255\,val)' -start_number 0 work/frames/%d.png
fi
node film.mjs --preview
node film.mjs | ffmpeg -y -v error -f rawvideo -pix_fmt rgba -s 1920x1080 -r 24 -i - -vf hue=s=0 -c:v libx264 -preset veryfast -crf 14 -threads 6 -pix_fmt yuv420p -movflags +faststart Kujo-1.12.0-silent.mp4
bash mux.sh
