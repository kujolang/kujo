#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
node motion-fx.mjs
ffmpeg -v error -y -i Drop.flac -f s16le -ar 48000 -ac 2 -i motion.pcm -filter_complex '[0:a]asplit=4[a][b][c][d];[a]atrim=0:22.4,asetpts=PTS-STARTPTS[x];[b]atrim=1.6:22.4,asetpts=PTS-STARTPTS[y];[d]atrim=0:19.2,asetpts=PTS-STARTPTS[z];[x][y][z][c]concat=n=4:v=0:a=1,volume=-9.8dB[m];[1:a]volume=-6dB[fx];[m][fx]amix=inputs=2:normalize=0' Motion-bed.flac
node motion-mix.mjs
