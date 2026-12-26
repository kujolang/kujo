#!/usr/bin/env bash
set -euo pipefail
# Use the same locked Dither Kit components and tooling as Kujo Watchdog.
watchdog=${WATCHDOG_REPO:-$(cd ../../../.. && pwd)/watchdog}
rev=bbc822ab7f084bc8a9562089d348982d045d3cc4
mkdir -p .stage/charts
git -C "$watchdog" archive "$rev" LICENSE components/dither-kit package.json package-lock.json tailwind.config.js | tar -xf - -C .stage/charts
cp charts.jsx .stage/charts/
cd .stage/charts
if ! cmp -s package-lock.json .installed; then
  npm ci --no-audit --no-fund --prefer-offline
  cp package-lock.json .installed
fi
node_modules/.bin/esbuild charts.jsx --bundle --jsx=automatic --minify --metafile=chart-meta.json --outfile=../assets/charts.js
echo '@tailwind utilities;' > utilities.css
node_modules/.bin/tailwindcss -i utilities.css -o ../assets/charts.css --minify
node <<'JS'
const fs = require('node:fs')
const packages = new Set(Object.keys(require('./chart-meta.json').inputs)
  .map(path => path.match(/^node_modules\/(?:@[^/]+\/)?[^/]+/)?.[0]).filter(Boolean))
const notices = ['LICENSE']
for (const pkg of packages) {
  const file = fs.readdirSync(pkg).find(f=>/^licen[sc]e(\.md|\.txt)?$/i.test(f))
  if (file) notices.push(pkg+'/'+file)
}
fs.writeFileSync('../assets/chart-licenses.txt', notices.map(file=>file+'\n'+fs.readFileSync(file,'utf8')).join('\n\n'))
JS
