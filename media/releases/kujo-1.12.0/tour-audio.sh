#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
ffmpeg -v error -y -i Drop.flac -filter_complex '[0:a]asplit=4[a][b][c][d];[a]atrim=0:16,asetpts=PTS-STARTPTS[x];[b]atrim=3.2:22.4,asetpts=PTS-STARTPTS[y];[c]atrim=0:19.2,asetpts=PTS-STARTPTS[z];[x][y][z][d]concat=n=4:v=0:a=1' Tour-bed.flac
node tour-mix.mjs
