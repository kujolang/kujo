#!/bin/bash
set -euo pipefail
ffmpeg -y -loglevel error -i Kujo-1.12.0-silent.mp4 -i Master.wav -i captions.srt -i chapters.ffmeta -map 0:v -map 1:a -map 2:s -map_chapters 3 -c:v copy -c:a aac -b:a 256k -ar 48000 -c:s mov_text -metadata:s:s:0 language=eng -metadata:s:a:0 language=eng -metadata title="Kujo 1.12.0 | From five numbers to a tested release" -metadata artist="Kujo" -disposition:s:0 0 -movflags +faststart Kujo-1.12.0.mp4
