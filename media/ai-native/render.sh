#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
read -r fps seconds < <(node --input-type=module -e '
import {plan} from "./timeline.mjs";
import {readFileSync} from "node:fs";
const {fps,seconds}=plan(JSON.parse(readFileSync("story.json")));
console.log(fps,seconds)')
duration=$(ffprobe -v error -show_entries format=duration -of csv=p=0 feature.flac)
awk -v got="$duration" -v need="$seconds" 'BEGIN {exit !(got>=need-0.01 && got<=need+0.01)}'
node film.mjs | ffmpeg -v error -stats -n -f rawvideo -pix_fmt rgba -s 1920x1080 -r "$fps" -i - -i feature.flac -af "afade=t=out:st=$((seconds-5)):d=5" -vf 'format=yuv420p,lutyuv=u=128:v=128' -c:v libx264 -preset veryfast -crf 12 -pix_fmt yuv420p -c:a aac -b:a 256k -movflags +faststart film.mp4
