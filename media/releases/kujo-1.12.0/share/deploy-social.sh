#!/bin/sh
set -eu
film=${1:?Pass the directory containing the social master and cover}
film=$(cd "$film" && pwd -P)
(cd "$film" && echo "5ecffefb476ba757f0cbd52391f10b56a09b0f6da2004a19930e4e28cf2ed8cc  Kujo-1.12-Social.mp4" | shasum -a 256 -c -)
cd "$(dirname "$0")"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/public"
cp worker.mjs "$stage/"
cp _headers "$film/DepartureMono-Regular.woff2" "$film/DepartureMono-LICENSE.txt" "$stage/public/"
cp "$film/K.svg" "$stage/public/k.svg"
cp social.html "$stage/public/index.html"
cp "$film/Kujo-1.12-Social.mp4" "$stage/public/"
cp "$film/Cover.png" "$stage/public/poster.png"
cat >"$stage/wrangler.jsonc" <<'CONFIG'
{
  "name": "kujo-1-12-social",
  "compatibility_date": "2026-06-01",
  "workers_dev": true,
  "preview_urls": false,
  "main": "worker.mjs",
  "assets": {"directory": "./public", "binding": "ASSETS", "run_worker_first": ["/Kujo-1.12-Social.mp4"]}
}
CONFIG
node -e 'const fs=require("node:fs"),file=process.argv[1]+"/wrangler.jsonc",cfg=JSON.parse(fs.readFileSync(file)); cfg.vars={FILM_BYTES:fs.statSync(process.argv[1]+"/public/Kujo-1.12-Social.mp4").size};fs.writeFileSync(file,JSON.stringify(cfg))' "$stage"
cd "$stage"
"${WRANGLER:-wrangler}" deploy
