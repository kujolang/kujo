#!/usr/bin/env bash
# Run rebuild.sh first. Exit 1 is a completed negative decision, 2 a broken input.
set -eu
driver=${1:?trusted driver}
rebuilt=${2:?offline reconstruction directory}
p=benchmarks/cross-language/native-runtime/phase12
root=docs/audits/native-runtime-phase-12
trial=a7d2dcaaa803bbf1cb369cd164e44759eb677873
one=50661646857
two=50663180523
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
jq -ce '.[]' "$root/reviewed.json" >"$tmp/all" || exit 2
for host in linux-x86_64 linux-aarch64 macos-x86_64 macos-aarch64 windows-x86_64; do
  mkdir "$tmp/$host"
  for id in "$one" "$two"; do
    cmp "$root/production/$id/$host/campaign.json" "$rebuilt/$id-$host/campaign.json" || exit 2
  done
  "$driver" run --vm --scheduler-no-timeout "$p/measurements.kujo" "$trial" "$host" \
    "$rebuilt/$one-$host/campaign.json" 7ac03ff57784d0293897469f78dcceda9fa032c4 "$one" \
    "$rebuilt/$two-$host/campaign.json" b8113eb926f54ac1aaf3d605f1a6d4f6783eaeeb "$two" shared >>"$tmp/all" || exit 2
done
jq -se 'if length==196 then . else error("missing evidence") end' "$tmp/all" >"$tmp/input" || exit 2
"$driver" run --vm --scheduler-no-timeout "$p/index-receipts.kujo" "$tmp" "$trial" "$tmp/input" || exit 2
rc=0
"$driver" run --vm --scheduler-no-timeout "$p/approval.kujo" "$tmp" "$trial" >"$tmp/result" || rc=$?
jq -e --argjson code "$rc" '(.approved and .holds==0 and $code==0) or (.approved==false and .holds>0 and $code==1)' "$tmp/result" >/dev/null || exit 2
jq -S . "$tmp/result"
exit "$rc"
