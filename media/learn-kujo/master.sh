#!/bin/bash
set -euo pipefail
node sound.mjs
ffmpeg -loglevel error -y -i score.flac -i launch.flac -f f32le -ar 48000 -ac 1 -i effects.f32 -filter_complex '[0:a]aresample=48000[a];[1:a]aresample=48000,volume=1.8dB[b];[a][b]acrossfade=d=3:c1=tri:c2=tri,afade=t=out:st=47:d=1[m];[m][2:a]amix=inputs=2:normalize=0,loudnorm=I=-16:TP=-1.6:LRA=10' -ar 48000 -c:a pcm_s24le bed.wav
if [[ ! -s picture.mp4 ]]; then
  node film.mjs | ffmpeg -v error -n -f rawvideo -pix_fmt rgba -s 1920x1080 -r 30 -i - -c:v libx264 -preset veryfast -crf 15 -pix_fmt yuv420p -vf hue=s=0 picture.mp4
fi
track=bed.wav
if [[ "${1:-}" == narrated ]]; then
 node narrate.mjs --mix
 track=mix.wav
fi
output=Learn-Kujo.mp4
if [[ "$track" == mix.wav ]]; then output=Learn-Kujo-Narrated.mp4; fi
ffmpeg -loglevel error -y -i picture.mp4 -i "$track" -c:v copy -c:a aac -b:a 256k -movflags +faststart "$output"
