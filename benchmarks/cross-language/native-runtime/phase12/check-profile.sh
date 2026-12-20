#!/usr/bin/env bash
# Engineering-only comparison after checking the downloaded archive digest.
set -euo pipefail
driver=${1:?trusted VM}
d=${2:?profile directory}
rev=${3:?expected revision}
host=${4:?expected os-arch}
s=benchmarks/cross-language/native-runtime
p=$s/phase12
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
tr -d '\r' <"$d/identity.txt" | sed 's/ [*]/  /' >"$tmp/id"
test "$(head -1 "$tmp/id")" = "$rev"
digest() { shasum -a256 | cut -d' ' -f1; }
check() {
  [[ "$2" == "$(digest <"$1")" ]] && return
  [[ "$host" == windows-x86_64 && "$2" == "$(awk '{printf "%s\r\n",$0}' "$1"|digest)" ]]
}
for file in Cargo.lock "$p/training.kujo" "$s/qualification/weighted.kujo" "$s/qualification/generated.kujo"; do
  check "$file" "$(awk -v f="$file" '$2==f {print $1}' "$tmp/id")"
done
if grep -q "phase14/training.kujo" "$tmp/id"; then
  check "$s/phase14/training.kujo" "$(awk -v f="$s/phase14/training.kujo" '$2==f {print $1}' "$tmp/id")"
fi
probe=$(jq -er '.hashes[2]' "$d/apps.json")
check "$s/held-out/probe.kujo" "$probe"
a=$(awk '$2~/^target\/plain(\.exe)?$/ && length($1)==64{print $1}' "$tmp/id")
b=$(awk '$2~/^target\/optimized(\.exe)?$/ && length($1)==64{print $1}' "$tmp/id")
[[ $a =~ ^[0-9a-f]{64}$ && $b =~ ^[0-9a-f]{64}$ && $a != "$b" ]]
run() { "$driver" run --vm --scheduler-no-timeout "$p/$1.kujo" "${@:2}"; }
run layout "$d" >"$tmp/layout"
run launch "$d/paired.json" "$a" "$b" "$host" >"$tmp/launch"
for v in plain optimized; do
  run lifecycle "$d/stages-$v.json" "$d/chain-$v.json" >"$tmp/$v"
done
run apps "$d/apps.json" "$a" "$b" "$probe" >"$tmp/apps"
jq -cs '{layout:.[0],launch:.[1],plain:.[2],optimized:.[3],apps:.[4]}' "$tmp/layout" "$tmp/launch" "$tmp/plain" "$tmp/optimized" "$tmp/apps"
