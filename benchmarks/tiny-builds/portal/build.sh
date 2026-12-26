#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
repos=$(cd ../../../.. && pwd)
ssg=${SSG_REPO:-$repos/ssg}
kit=${SITEKIT_REPO:-$repos/site-kit}
mkdir -p .stage/{content/pages,content/posts,templates,assets}
cp ../site/public/k.svg .stage/assets/
cp style.css ui.js hero.webp .stage/assets/
node generate.mjs
kujo run "$ssg/build.kujo" -- --site-title 'Kujo Tiny Builds' --site-tagline 'Explore 17 native Linux tools written in Kujo, with examples, source and measured performance.' --site-url https://tiny.kujolang.ai --content .stage/content --templates .stage/templates --assets .stage/assets --output output --no-aliases
mkdir -p output/assets/sitekit
cp -R "$kit/dist/." output/assets/sitekit/
cp _headers output/
