#!/bin/sh
set -eu
cd "${FILM:?Set FILM to the local trailer workspace}/assets"
ffmpeg -v error -y -i narration.wav -i score.wav -i foley.wav -filter_complex "
[0:a]highpass=f=68,volume=17dB,acompressor=threshold=0.21:ratio=3.4:attack=3:release=150:makeup=1.5,asplit=2[voice][key];
[1:a]volume=-5dB,afade=t=out:st=43:d=4.6[bed];
[bed][key]sidechaincompress=threshold=0.052:ratio=3:attack=55:release=510:mix=0.65[music];
[2:a]asplit=6[f1][f2][f3][f4][f5][f6];
[f1]atrim=3.02:3.68,asetpts=PTS-STARTPTS,adelay=2530:all=1,volume=-6dB[drop];
[f2]atrim=1.52:2.32,asetpts=PTS-STARTPTS,adelay=5435:all=1,volume=-3dB[camera];
[f3]atrim=1.52:2.32,asetpts=PTS-STARTPTS,adelay=10235:all=1,volume=-5dB[file];
[f4]atrim=4.4:6.8,asetpts=PTS-STARTPTS,adelay=20690:all=1,volume=-2dB[rewind];
[f5]atrim=4.4:6.8,asetpts=PTS-STARTPTS,adelay=34840:all=1,volume=1dB[hit];
[f6]atrim=4.4:6.8,asetpts=PTS-STARTPTS,adelay=42300:all=1,volume=0dB[title];
[voice][music][drop][camera][file][rewind][hit][title]amix=inputs=8:duration=first:normalize=0,alimiter=limit=0.87:level=false:latency=true,afade=t=out:st=47.35:d=0.65[mix]" -map '[mix]' -ar 48000 -c:a pcm_s24le mix.wav
