#!/bin/sh
set -eu
film=${1:?Pass the directory containing the wide master and cover}
film=$(cd "$film" && pwd -P)
(cd "$film" && echo "a94abaa5e0ff4d22563a031142a62fadc558a68476ff06d83f2ceec482007a44  Kujo-1.12-Wide.mp4" | shasum -a 256 -c -)
cd "$(dirname "$0")"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/public"
cp worker.mjs "$stage/"
cp "$film/wide.vtt" "$stage/public/"
cp _headers "$film/DepartureMono-Regular.woff2" "$film/DepartureMono-LICENSE.txt" "$stage/public/"
cp "$film/K.svg" "$stage/public/k.svg"
cp wide.html "$stage/public/index.html"
cp "$film/Kujo-1.12-Wide.mp4" "$stage/public/"
cp "$film/Cover.png" "$stage/public/poster.png"
cat >"$stage/wrangler.jsonc" <<'CONFIG'
{
  "name": "kujo-1-12-wide",
  "compatibility_date": "2026-06-01",
  "workers_dev": true,
  "preview_urls": false,
  "main": "worker.mjs",
  "assets": {"directory": "./public", "binding": "ASSETS", "run_worker_first": ["/Kujo-1.12-Wide.mp4"]}
}
CONFIG
node -e 'const fs=require("node:fs"),file=process.argv[1]+"/wrangler.jsonc",cfg=JSON.parse(fs.readFileSync(file)); cfg.vars={FILM_BYTES:fs.statSync(process.argv[1]+"/public/Kujo-1.12-Wide.mp4").size};fs.writeFileSync(file,JSON.stringify(cfg))' "$stage"
cd "$stage"
"${WRANGLER:-wrangler}" deploy
