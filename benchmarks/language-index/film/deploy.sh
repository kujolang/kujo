#!/bin/sh
set -eu
film=${1:?Pass the directory containing the master, poster and captions}
cd "$(dirname "$0")"
node verify.mjs
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/public"
cp worker.mjs "$stage/"
cp player.html "$stage/public/index.html"
cp ../site/public/k.svg ../site/public/DepartureMono* ../site/public/_headers "$stage/public/"
cp "$film/Kujo-Speed-Lab.mp4" "$stage/public/"
cp "$film/Kujo-Speed-Lab.png" "$stage/public/poster.png"
ffmpeg -v error -i "$film/captions.srt" "$stage/public/captions.vtt"
cat >"$stage/wrangler.jsonc" <<'CONFIG'
{
  "name": "kujo-speed-lab-film",
  "compatibility_date": "2026-06-01",
  "workers_dev": true,
  "preview_urls": false,
  "main": "worker.mjs",
  "assets": {"directory": "./public", "binding": "ASSETS", "run_worker_first": ["/Kujo-Speed-Lab.mp4"]}
}
CONFIG
node -e 'const fs=require("node:fs"),file=process.argv[1]+"/wrangler.jsonc",cfg=JSON.parse(fs.readFileSync(file)); cfg.vars={FILM_BYTES:fs.statSync(process.argv[1]+"/public/Kujo-Speed-Lab.mp4").size};fs.writeFileSync(file,JSON.stringify(cfg))' "$stage"
cd "$stage"
"${WRANGLER:-wrangler}" deploy
