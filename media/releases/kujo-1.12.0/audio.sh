#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
node prepare.mjs
python3 score.py
ffmpeg -v error -y -i work/mix.wav -af 'loudnorm=I=-16:TP=-2.0:LRA=8,aresample=48000' -c:a pcm_s24le Master.wav
