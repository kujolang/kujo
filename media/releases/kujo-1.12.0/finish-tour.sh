#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
ffmpeg -v error -y -i Tour-silent.mp4 -i Mix.wav -map 0:v -map 1:a -c:v copy -c:a aac -b:a 224k -movflags +faststart Kujo-1.12-Tour.mp4
ffmpeg -v error -y -ss 1.6 -i Kujo-1.12-Tour.mp4 -frames:v 1 Cover.png
