#!/bin/sh
set -eu
film=$(cd "${1:?Provide motion production directory}" && pwd -P)
cd "$(dirname "$0")"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/public"
cp motion-worker.mjs "$stage/"
cp _headers motion-index.js "$film/motion.vtt" "$film/DepartureMono-Regular.woff2" "$film/DepartureMono-LICENSE.txt" "$stage/public/"
cp "$film/K.svg" "$stage/public/k.svg"
cp motion-player.html "$stage/public/index.html"
cp "$film/Cover.png" "$stage/public/poster.png"
cd "$stage"
node - "$film/Kujo-1.12-Motion.mp4" <<'NODE'
const fs=require('fs'),bytes=fs.readFileSync(process.argv[2]),part=12582912
const hash=require('crypto').createHash('sha256').update(bytes).digest('hex')
for(let j=0;j*part<bytes.length;j++)fs.writeFileSync('public/reel-'+j+'.bin',bytes.subarray(j*part,(j+1)*part))
fs.writeFileSync('wrangler.jsonc',JSON.stringify({
 name:'kujo-1-12-motion',main:'motion-worker.mjs',compatibility_date:'2026-06-01',
 workers_dev:true,preview_urls:false,
 assets:{directory:'./public',binding:'ASSETS',run_worker_first:['/Kujo-1.12-Motion.mp4']},
 vars:{FILM_SHA:hash,FILM_BYTES:bytes.length,PART_BYTES:part}
}))
NODE
"${WRANGLER:-wrangler}" deploy
