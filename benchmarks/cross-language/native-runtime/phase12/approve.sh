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
first_rev=7ac03ff57784d0293897469f78dcceda9fa032c4
second_rev=b8113eb926f54ac1aaf3d605f1a6d4f6783eaeeb
case "${3:-phase12}" in
  phase12) ;;
  phase18)
    root=docs/audits/native-runtime-phase-18
    trial=96e5afd9f81b15fdc8e60f35195d4ece9a2b93de
    first_rev=$trial
    second_rev=$trial
    one=50859850115
    two=50859856671;;
  phase16)
    root=docs/audits/native-runtime-13-17
    trial=274dfea631937a316de27a9f10a7959b78a70c39
    first_rev=274dfea631937a316de27a9f10a7959b78a70c39
    second_rev=$first_rev
    one=50710768762
    two=50710772695;;
  *) exit 2;;
esac
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
jq -ce '.[]' "$root/reviewed.json" >"$tmp/all" || exit 2
for host in linux-x86_64 linux-aarch64 macos-x86_64 macos-aarch64 windows-x86_64; do
  mkdir "$tmp/$host"
  for id in "$one" "$two"; do
    cmp "$root/production/$id/$host/campaign.json" "$rebuilt/$id-$host/campaign.json" || exit 2
  done
  "$driver" run --vm --scheduler-no-timeout "$p/measurements.kujo" "$trial" "$host" \
    "$rebuilt/$one-$host/campaign.json" "$first_rev" "$one" \
    "$rebuilt/$two-$host/campaign.json" "$second_rev" "$two" shared >>"$tmp/all" || exit 2
done
jq -se 'if length==196 then . else error("missing evidence") end' "$tmp/all" >"$tmp/input" || exit 2
"$driver" run --vm --scheduler-no-timeout "$p/index-receipts.kujo" "$tmp" "$trial" "$tmp/input" || exit 2
rc=0
"$driver" run --vm --scheduler-no-timeout "$p/approval.kujo" "$tmp" "$trial" >"$tmp/result" || rc=$?
jq -e --argjson code "$rc" '(.approved and .holds==0 and $code==0) or (.approved==false and .holds>0 and $code==1)' "$tmp/result" >/dev/null || exit 2
jq -S . "$tmp/result"
exit "$rc"
