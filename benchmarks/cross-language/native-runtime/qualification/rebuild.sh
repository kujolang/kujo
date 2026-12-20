#!/usr/bin/env bash
# Run from repository root on a reviewed checkout with a trusted VM driver.
set -euo pipefail
driver=${1:?path to Kujo with explicit VM support}
audit=${2:-docs/audits/native-runtime-phase-8-11}
s=benchmarks/cross-language/native-runtime
q=$s/qualification
rev=$(jq -er .revision "$audit/validation.json")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
run_vm() { "$driver" run --vm --scheduler-no-timeout "$@"; }
cp -R "$audit/production" "$tmp/raw"
root=$tmp/raw
run_vm "$s/phase7/check-files.kujo" "$root"
for host in linux-x86_64 linux-aarch64 macos-x86_64 macos-aarch64 windows-x86_64; do
  run_vm "$q/check.kujo" "$root/$host" "$rev" >"$tmp/check.json"
  diff -u <(jq -S . "$root/$host/summary.json") <(jq -S . "$tmp/check.json")
done
run_vm "$s/phase7/verify.kujo" "$driver" "$root" "$rev" merged >"$tmp/readiness.json"
run_vm "$s/phase7/report.kujo" "$root" "$tmp/readiness.json" |
  sed 's/VII/Trial/g;s/VI/Main/g;s/819901b1/1a454bd7/g;s/64 pure/256 pure/g;s|phase7/README|qualification/README|g;s/Phase Trial/Final trial/g' >"$tmp/platforms.md"
run_vm "$q/report.kujo" "$root" >"$tmp/controls.md"
run_vm "$s/phase7/application-report.kujo" "$root" merged | sed '$ { /^$/d; }' >"$tmp/applications.md"
ln -s raw "$tmp/production"
cp "$audit/validation.json" "$tmp/"
run_vm "$q/rollout.kujo" "$tmp" >"$tmp/rollout.json"
run_vm "$q/rollout.kujo" "$tmp" md >"$tmp/rollout.md"
for file in readiness.json platforms.md applications.md controls.md rollout.json rollout.md; do
  cp "$tmp/$file" "$audit/$file"
done
