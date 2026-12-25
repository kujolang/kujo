#!/bin/sh
set -eu
cd "$(dirname "$0")"
out="${FILM:?Set FILM to the trailer workspace}/Undertow"
d="$out/assets"
mkdir -p "$d"
cp ../../../fonts/DepartureMono-Regular.woff2 "$d/mono.woff2"
for item in clean marks file pair paper; do cp "$FILM/assets/$item.jpg" "$d/"; done
cp "$FILM/assets/gsap.min.js" "$d/"
cp index.html motion.js "$out/"
test -s "$d/Bodoni.ttf" || curl -fsSL 'https://fonts.gstatic.com/s/librebodoni/v9/_Xm--H45qDWDYULr5OfyZudXzSBgY2oMBGte6FNYwWw.ttf' -o "$d/Bodoni.ttf"
curl -fsSL https://raw.githubusercontent.com/google/fonts/main/ofl/librebodoni/OFL.txt -o "$d/Bodoni-LICENSE.txt"
shot(){
 ffmpeg -v error -y -ss "$2" -i "$FILM/assets/picture.mp4" -t "$3" -vf 'crop=1920:900:0:90,scale=1440:-2' -q:v 3 -start_number 0 "$d/$1%d.jpg"
}
shot lab 0.75 1.8
shot board 8.42 1.5
shot scope 15.23 1.28
shot sim 20.87 5.8
shot day 39.69 2.5
