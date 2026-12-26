#!/usr/bin/env bash
# From a clean checkout, rebuild the benchmark programs and verify the ledgers.
set -euo pipefail
cd "$(dirname "$0")/../.."
suite=benchmarks/tiny-builds
manifest=$suite/compiler/Cargo.toml
cargo fmt --manifest-path "$manifest" --check
cargo build --locked --target-dir target --manifest-path "$manifest"
cargo test --locked --target-dir target --manifest-path "$manifest"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
"$suite/build.sh" "$out/early"
"$suite/compat/build.sh" "$out/compat"
"$suite/batch2/build.sh" echo yes head uniq base64 hexdump sort
"$suite/batch3/build.sh"
PATH=/nonexistent target/debug/kujo-tiny native benchmarks/http-pong/pong.kujo -o "$out/pong"
node - "$out" <<'JS'
const fs = require('node:fs')
const crypto = require('node:crypto')
const assert = require('node:assert/strict')
const out = process.argv[2]
const base = './benchmarks/tiny-builds/'
function check(file, digest) {
  const contents = fs.readFileSync(file)
  const actual = crypto.createHash('sha256').update(contents).digest('hex')
  console.log(file, contents.length, actual)
  assert.equal(actual, digest, file)
}
check(out+'/pong','6580c2877db01005444987bd50d659ba9e7a4cd4895dcf6ce7565f2800ccdc48')
const rows = fs.readFileSync(base+'compat/verification/slim/parity.jsonl','utf8').trim().split('\n').map(JSON.parse)
const first = new Map(rows.map(row=>[row.tool,row.sha256]))
assert.equal(first.size,3)
for(const [tool,digest] of first) check(out+'/compat/'+tool,digest)
for(const batch of ['batch2','batch3']) {
  const report = require(base+batch+'/results/'+(batch==='batch3'?'hardening/':'')+'hosted.json')
  assert.equal(Object.keys(report.tools).length,7)
  for(const [tool,t] of Object.entries(report.tools)) check('target/'+batch+'/'+tool,t.sha256[0])
}
JS
if [[ $(uname -sm) == "Linux x86_64" ]]; then
  bash benchmarks/http-pong/verify-native.sh "$out/pong"
  python3 "$suite/compat/parity.py" "$out/compat"
  (cd target/batch3 && python3 "../../$suite/batch3/tests/stress.py")
fi
