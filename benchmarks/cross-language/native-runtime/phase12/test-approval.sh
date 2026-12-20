#!/usr/bin/env bash
set -euo pipefail
driver=${1:?independent driver}
p=benchmarks/cross-language/native-runtime/phase12
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
host=linux-x86_64
mkdir "$temp/$host"
rev=787211ca8ad0e79dfeb7ca82b74bb77a57538ad0
old=docs/audits/native-runtime-phase-8-11/rollout.json
jq --arg rev "$rev" '{revision:$rev,platforms:(.platforms|map_values([]))}' "$old" >"$temp/receipts.json"
check() {
  local code=0
  "$driver" run --vm "$p/approval.kujo" "$temp" "$rev" >"$temp/out" 2>"$temp/err" || code=$?
  test "$code" = "$1" || { cat "$temp/err"; exit 1; }
  if [[ $code == 1 ]]; then jq -e --argjson n "$2" '.holds==$n and .approved==false' "$temp/out" >/dev/null; fi
}
check 1 196
jq --arg rev "$rev" '.platforms["linux-x86_64"][0]+{revision:$rev,source:"synthetic"}' "$old" >"$temp/$host/1.json"
hash=$(shasum -a 256 "$temp/$host/1.json" | cut -d' ' -f1)
jq --arg hash "$hash" '.platforms["linux-x86_64"]=[{revision:.revision,platform:"linux-x86_64",id:1,status:"PASS",sha256:$hash}]' "$temp/receipts.json" >"$temp/one"
cp "$temp/one" "$temp/receipts.json"
check 1 195
for mutation in '.platforms["linux-x86_64"] |= . + .' '.revision="stale"' 'del(.platforms["macos-aarch64"])' '.platforms["linux-x86_64"][0].status="FAIL"'; do
  jq "$mutation" "$temp/one" >"$temp/receipts.json"
  check 4
done
cp "$temp/one" "$temp/receipts.json"
echo ' ' >>"$temp/$host/1.json"
check 4
