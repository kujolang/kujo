#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p public
cp "${FILM:?Set FILM to the local trailer workspace}/Night-Shift-mobile.mp4" public/night-shift.mp4
cp "$FILM/Night-Shift.jpg" public/poster.jpg
cp ../../../fonts/DepartureMono-Regular.woff2 ../../../fonts/LICENSE public/
cp index.html public/
ffmpeg -v error -y -i ../Night-Shift.srt public/night-shift.vtt
