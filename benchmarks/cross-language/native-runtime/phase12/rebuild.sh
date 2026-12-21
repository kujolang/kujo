#!/usr/bin/env bash
# Offline verification. Use an independent driver from outside the archive.
set -euo pipefail
driver=${1:?absolute trusted VM path}
dest=${2:?fresh output directory}
mkdir "$dest"
p=benchmarks/cross-language/native-runtime/phase12
root=docs/audits/native-runtime-phase-12/production
mode=merged
runs=(50661646857 50663180523)
case "${3:-phase12}" in
  phase12) ;;
  phase18)
    root=docs/audits/native-runtime-phase-18/production
    mode=multilevel
    runs=(50859850115 50859856671);;
  phase16)
    root=docs/audits/native-runtime-13-17/production
    mode=multilevel
    runs=(50710768762 50710772695);;
  *) exit 2;;
esac
for run in "${runs[@]}"; do
  case "$run" in
    50859850115|50859856671) rev=96e5afd9f81b15fdc8e60f35195d4ece9a2b93de;;
    50710768762|50710772695) rev=274dfea631937a316de27a9f10a7959b78a70c39;;
    50661646857) rev=7ac03ff57784d0293897469f78dcceda9fa032c4;;
    50663180523) rev=b8113eb926f54ac1aaf3d605f1a6d4f6783eaeeb;;
  esac
  expected=10
  if [[ ${3:-phase12} == phase18 ]]; then
    expected=$((5+$(find "$root/$run" -name soak.json | wc -l)))
  fi
  jq -e --argjson expected "$expected" --arg rev "$rev" 'length==$expected and (map(.name)|unique|length)==$expected and (map(.id)|unique|length)==$expected and all(.[];.revision==$rev and (.digest|test("^sha256:[a-f0-9]{64}$")))' "$root/$run/archives.json" >/dev/null
  for pair in linux-x86_64:ubuntu-latest linux-aarch64:ubuntu-24.04-arm macos-x86_64:macos-15-intel macos-aarch64:macos-15 windows-x86_64:windows-latest; do
    host=${pair%:*}
    runner=${pair#*:}
    dir="$root/$run/$host"
    stage=full
    if [[ ${3:-phase12} == phase18 && ! -e "$dir/soak.json" ]]; then stage=qualification-only; fi
    jq -e --arg os "$runner" --arg stage "$stage" '
      ([.[]|select(.name=="qualification-"+$os)]|length)==1 and
      ([.[]|select(.name=="stability-"+$os)]|length)==(if $stage=="full" then 1 else 0 end)' "$root/$run/archives.json" >/dev/null
    (cd "$dir"; shasum -a 256 -c SHA256SUMS >/dev/null)
    bash "$p/rebuild-host.sh" "$driver" "$dir" "$host" "$rev" "$dest/$run-$host" "$mode" "$stage"
    cmp "$dir/campaign.json" "$dest/$run-$host/campaign.json"
    echo "$host $run reconstructed" >&2
  done
done
