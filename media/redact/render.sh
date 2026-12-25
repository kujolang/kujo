#!/bin/bash
set -eu -o pipefail
read -r fps seconds track < <(node --input-type=module -e '
import {plan} from "./timeline.mjs";
import {readFileSync} from "node:fs";
const {fps,seconds,track}=plan(JSON.parse(readFileSync("story.json")));
console.log(fps,seconds,track)')
[[ -s "$track" ]] || { echo "Provide $track for $seconds seconds" >&2; exit 1; }
duration=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$track")
awk -v got="$duration" -v need="$seconds" 'BEGIN {exit !(got>=need-0.01 && got<=need+0.01)}' || { echo "Expected $seconds seconds of music" >&2; exit 1; }
case "$track" in
  score.flac) mix="asetrate=38400,aresample=48000,volume=3dB,atrim=end_sample=1224000,afade=t=out:st=24:d=1.5";;
  launch.flac) mix="volume=1.8dB,afade=t=out:st=25:d=0.5";;
  action.flac) mix="volume=-1dB,afade=t=out:st=25:d=0.5";;
  *) mix="aresample=48000,afade=t=out:st=$((seconds-1)):d=1";;
esac
if [[ -f voice.json ]]; then
  ffmpeg -loglevel error -y -i "$track" -af "$mix" -ar 48000 -c:a pcm_s24le bed.wav
  node narrate.mjs --mix
  track=mix.wav
  mix=anull
fi
node film.mjs | ffmpeg -loglevel error -n -f rawvideo -pix_fmt rgba -s 1920x1080 -r "$fps" -i - -i "$track" -af "$mix" -vf format=yuv420p,hue=s=0 -c:v libx264 -preset veryfast -crf 13 -pix_fmt yuv420p -c:a aac -b:a 256k -movflags +faststart film.mp4
