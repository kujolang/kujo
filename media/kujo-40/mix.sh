#!/bin/bash
set -euo pipefail
score="${1:-$HOME/.codex/skills/kujo-grid-rush/assets/score.flac}"
# Edit the existing Grid Rush master to a 96 BPM pulse. Keep the closing decay.
ffmpeg -v error -y -i "$score" -i voice.wav -filter_complex '
[0:a]aresample=48000,atempo=1.5,apad=whole_dur=20,atrim=duration=20,asplit=5[a][b][c][d][e];
[a]atrim=start=5:end=17.5,asetpts=PTS-STARTPTS,afade=t=out:st=12.483:d=0.017,aloop=loop=1:size=600000[open];
[b]atrim=start=0:end=17.5,asetpts=PTS-STARTPTS,afade=t=out:st=17.48:d=0.02[break];
[c]atrim=start=5:end=17.5,asetpts=PTS-STARTPTS,afade=t=out:st=12.483:d=0.017,aloop=loop=1:size=600000[mid];
[d]atrim=start=0:end=17.5,asetpts=PTS-STARTPTS,afade=t=out:st=17.48:d=0.02[turn];
[e]atrim=start=5:end=20,asetpts=PTS-STARTPTS[tail];
[open]asplit=2[intro][repeat];
[repeat]atrim=end=20,afade=t=out:st=19.98:d=0.02[late];
[intro][break][mid][turn][late][tail]concat=n=6:v=0:a=1,highpass=f=32,equalizer=f=125:t=q:w=1:g=2.5,volume=-5.5dB[music];
[1:a]aresample=48000,pan=stereo|c0=c0|c1=c0,asplit=2[lead][side];
[music][side]sidechaincompress=threshold=0.06:ratio=2:attack=18:release=320:link=average[bed];
[lead][bed]amix=inputs=2:normalize=0:duration=first,loudnorm=I=-16:TP=-1.8:LRA=9' -ar 48000 -c:a aac -b:a 256k mix.m4a
