#!/usr/bin/env bash
# Only use a trusted independent VM and a reviewed source tree. No executable
# from the measurement archive is run. Inputs are immutable.
set -euo pipefail
driver=${1:?explicit VM driver}
dir=${2:?host archive}
host=${3:?target}
revision=${4:?measured revision}
out=${5:?fresh destination}
case "$host" in
  linux-x86_64|linux-aarch64|macos-x86_64|macos-aarch64|windows-x86_64) ;;
  *) echo "unexpected target" >&2; exit 1;;
esac
[[ "$revision" =~ ^[0-9a-f]{40}$ ]]
mkdir "$out"
p=benchmarks/cross-language/native-runtime
run() { "$driver" run --vm --scheduler-no-timeout "$@"; }
equal_json() {
  jq -eS . "$1" >"$out/expected.tmp"
  jq -eS . "$2" >"$out/actual.tmp"
  cmp "$out/expected.tmp" "$out/actual.tmp"
  rm "$out/expected.tmp" "$out/actual.tmp"
}
run "$p/phase5/compare.kujo" "$dir/samples.json" "$out/results.json" >"$out/compare.txt"
equal_json "$dir/results.json" "$out/results.json"
run "$p/phase7/readiness.kujo" host "$dir" "$host" "$revision" "${6:-merged}" >"$out/primary.json"
run "$p/qualification/check.kujo" "$dir" "$revision" >"$out/summary.json"
equal_json "$dir/summary.json" "$out/summary.json"
jq -e '.schema==2' "$dir/observations.json" >/dev/null
hash() { jq -er '.metadata.sha256[$key] | select(test("^[a-f0-9]{64}$"))' --arg key "$1" "$dir/results.json"; }
base=$(hash base)
candidate=$(hash candidate)
timer=$(hash timer)
dynamic=$(hash dynamic)
previous=$(jq -er '.sha256[0]|select(test("^[a-f0-9]{64}$"))' "$dir/previous-launch.json")
[[ "$base" != "$previous" && "$candidate" != "$previous" && "$candidate" != "$base" ]]
run "$p/phase12/launch.kujo" "$dir/paired.json" "$base" "$candidate" "$host" >"$out/main.json"
run "$p/phase12/launch.kujo" "$dir/previous-launch.json" "$previous" "$candidate" "$host" >"$out/previous.json"
shapes=(tree dynamic compact wide sparse)
case "${6:-merged}" in
  multilevel) shapes+=(fixed8);;
  merged) ;;
  *) exit 2;;
esac
for shape in "${shapes[@]}"; do
  run "$p/phase12/compare.kujo" "$dir/recovery-$shape.json" "$shape" "$base" "$previous" "$candidate" "$timer" "$dynamic" "$host" >"$out/$shape.json"
done
jq -e --arg prev "$previous" --arg trial "$candidate" --slurpfile ref "$dir/recovery-compact.json" \
  '.hashes == [$prev,$trial,$ref[0].hashes[4]] and (.runs|length)==384' "$dir/app-peaks.json" >/dev/null
probe=$(jq -er '.hashes[4]' "$dir/recovery-compact.json")
run "$p/phase12/apps.kujo" "$dir/app-peaks.json" "$previous" "$candidate" "$probe" >"$out/apps.json"
run "$p/phase12/peaks.kujo" "$dir" "$dir/app-peaks.json" >"$out/peaks.json"
equal_json "$dir/peaks.json" "$out/peaks.json"
run "$p/phase12/lifecycle.kujo" "$dir/stages.json" "$dir/chain.json" >"$out/lifecycle.json"
equal_json "$dir/lifecycle.json" "$out/lifecycle.json"
if [[ ${7:-full} == qualification-only ]]; then
  [[ "$revision" == 96e5afd9f81b15fdc8e60f35195d4ece9a2b93de && ! -e "$dir/soak.json" && ! -e "$dir/identity.json" ]]
  run "$p/phase12/campaign.kujo" "$out" "$dir" "$host" "$revision" "$candidate" >"$out/campaign.json"
  exit 0
fi
jq -e --arg rev "$revision" --arg bin "$candidate" '.revision==$rev and .binary==$bin' "$dir/identity.json" >/dev/null
run "$p/phase12/source.kujo" "$dir/identity.json" "$host"
run "$p/phase12/stability.kujo" "$dir/soak.json" "$host" >"$out/stability.json"
run "$p/phase12/campaign.kujo" "$out" "$dir" "$host" "$revision" >"$out/campaign.json"
