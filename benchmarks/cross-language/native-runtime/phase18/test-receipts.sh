#!/usr/bin/env bash
# Use a reviewed host archive or a local diagnostic directory.
set -euo pipefail
driver=${1:?trusted VM}
dir=${2:?archive}
host=${3:?host}
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
hash=$(jq -er .binary "$dir/distribution.json")
cp "$dir"/{retention,distribution,compile-pairs}.json "$temp/"
check() {
  "$driver" run --vm --scheduler-no-timeout benchmarks/cross-language/native-runtime/phase12/check-trial.kujo "$temp" "$host" "$hash"
}
check | jq -e '.timing.n==100' >/dev/null
reject() {
  jq -c "$2" "$dir/$1.json" >"$temp/$1.json"
  if check >/dev/null 2>&1; then echo "Accepted $2" >&2; exit 1; fi
  cp "$dir/$1.json" "$temp/"
}
reject distribution '.binary="wrong"'
reject distribution '.target="wrong"'
reject distribution '.results[0].phases=[]'
reject distribution '.results[5].checksum=0'
reject distribution '.results[6].phases=.results[5].phases'
reject compile-pairs '.[1][0]=0'
reject compile-pairs '.[0][2][4].ns=-1'
reject compile-pairs '.[0][2][9].phase="other"'
reject compile-pairs '.[1:]'
reject retention '.[1:]'
jq '.[11][3]+=1' "$dir/retention.json" >"$temp/retention.json"
check | jq -e '.bounded==false' >/dev/null
jq '.[9][2]+=1' "$dir/retention.json" >"$temp/retention.json"
check | jq -e '.bounded==false' >/dev/null
