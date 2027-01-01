#!/bin/sh
set -eu
film=${1:?Pass the directory containing the master, poster and captions}
film=$(cd "$film" && pwd -P)
(cd "$film" && echo "6c93d7262f8de30735abe837eed223276eb5207f89ce1d7cfaec05d678795836  Kujo-1.12.0.mp4" | shasum -a 256 -c -)
cd "$(dirname "$0")"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/public"
cp worker.mjs "$stage/"
cp _headers "$film/DepartureMono-Regular.woff2" "$film/DepartureMono-LICENSE.txt" "$film/transcript.txt" "$stage/public/"
cp "$film/K.svg" "$stage/public/k.svg"
cp player.html "$stage/public/index.html"
cp "$film/Kujo-1.12.0.mp4" "$stage/public/"
cp "$film/Poster.png" "$stage/public/poster.png"
ffmpeg -v error -i "$film/captions.srt" "$stage/public/captions.vtt"
cat >"$stage/wrangler.jsonc" <<'CONFIG'
{
  "name": "kujo-1-12-release",
  "compatibility_date": "2026-06-01",
  "workers_dev": true,
  "preview_urls": false,
  "main": "worker.mjs",
  "assets": {"directory": "./public", "binding": "ASSETS", "run_worker_first": ["/Kujo-1.12.0.mp4"]}
}
CONFIG
node -e 'const fs=require("node:fs"),file=process.argv[1]+"/wrangler.jsonc",cfg=JSON.parse(fs.readFileSync(file)); cfg.vars={FILM_BYTES:fs.statSync(process.argv[1]+"/public/Kujo-1.12.0.mp4").size};fs.writeFileSync(file,JSON.stringify(cfg))' "$stage"
cd "$stage"
"${WRANGLER:-wrangler}" deploy
