#!/bin/sh
set -eu
cd "$FILM/Undertow/assets"
ffmpeg -v error -y -i score.wav -i ../../assets/foley.wav -filter_complex "
[0:a]asplit=7[a][b][c][d][e][f][g];
[a]atrim=0:4,volume=6dB[plink];
[b]atrim=9.97:17,asetpts=PTS-STARTPTS,afade=t=out:st=5.7:d=1.3,volume=-2dB[hit];
[c]atrim=16.92:29.94,asetpts=PTS-STARTPTS,afade=t=in:d=0.02,afade=t=out:st=12.85:d=0.17,adelay=5920:all=1,volume=5dB[groove];
[d]atrim=21.92:32.95,asetpts=PTS-STARTPTS,afade=t=in:d=0.02,adelay=18920:all=1,volume=5dB[cue];
[e]atrim=11.94:16.92,asetpts=PTS-STARTPTS,afade=t=out:st=3:d=1.98,adelay=30940:all=1,volume=-2dB[end];
[f]atrim=29.95:33,asetpts=PTS-STARTPTS,adelay=11950:all=1,volume=1dB[stabs];
[g]atrim=8:11.88,asetpts=PTS-STARTPTS,adelay=27100:all=1,volume=4dB[build];
[1:a]asplit=4[h][i][j][k];
[h]atrim=1.52:2.3,asetpts=PTS-STARTPTS,adelay=11950:all=1[click];
[i]atrim=4.4:6.8,asetpts=PTS-STARTPTS,adelay=29450:all=1[swish];
[j]atrim=4.4:6.8,asetpts=PTS-STARTPTS,adelay=7930:all=1,volume=-5dB[pan];
[k]atrim=3.02:3.68,asetpts=PTS-STARTPTS,adelay=340:all=1[drop];
[plink][hit][groove][cue][end][stabs][build][click][swish][pan][drop]amix=inputs=11:normalize=0,volume=3dB,alimiter=limit=0.84:level=false:latency=true,atrim=0:35.4,afade=t=out:st=34.3:d=1.1" -ar 48000 -c:a pcm_s24le mix.wav
