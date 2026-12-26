#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
repos=$(cd ../../../.. && pwd)
ssg=${SSG_REPO:-$repos/ssg}
kit=${SITEKIT_REPO:-$repos/site-kit}
mkdir -p .stage/{content/pages,content/posts,templates,assets}
cp ../site/public/k.svg .stage/assets/
cp style.css ui.js hero.webp .stage/assets/
bash charts.sh
node ../site/prepare.mjs
node reports.mjs
node generate.mjs
kujo run "$ssg/build.kujo" -- --site-title 'Kujo Tiny Builds' --site-tagline 'Explore 17 native Linux tools written in Kujo, with examples, source and measured performance.' --site-url https://tiny.kujolang.ai --content .stage/content --templates .stage/templates --assets .stage/assets --output output --no-aliases
mkdir -p output/assets/sitekit
cp -R "$kit/dist/." output/assets/sitekit/
cp _headers output/
cp -R ../site/public/share output/
cp -R ../site/public/verification output/batch-1/
cp ../site/public/{sample.jsonl,sp.jsonl,strict.jsonl,references.json} output/batch-1/
cp ../site/public/phase5*.tsv output/phase-5/
printf '/showcase/ /dashboard/ 301\n' > output/_redirects
node validate.mjs
