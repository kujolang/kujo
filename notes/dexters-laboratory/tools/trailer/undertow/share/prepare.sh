#!/bin/sh
set -eu
cd "$(dirname "$0")"
out="${FILM:?Set FILM to the trailer workspace}/Undertow"
mkdir -p public
cp "$out/Undertow-mobile.mp4" public/undertow.mp4
cp "$out/poster.jpg" index.html public/
cp ../../../../fonts/DepartureMono-Regular.woff2 ../../../../fonts/LICENSE public/
