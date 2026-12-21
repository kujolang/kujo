#!/usr/bin/env bash
# Render only after offline reconstruction. Reuse the frozen XII presentation.
set -euo pipefail
r=docs/audits/native-runtime-13-17
data=$(mktemp)
trap 'rm -f "$data"' EXIT
for run in 50710768762 50710772695; do
  jq -c --arg run "$run" '{run:$run,host,primary,composed_ns,peak:.generated.stats,launch:.previous.startup}' "$r/production/$run"/*/campaign.json
done | jq -cse '
  if length==10 and all(.[]; (.primary|length)==10 and .peak.ratio<1.30 and .launch.n==100)
  then group_by(.run)|map({key:.[0].run,value:.})|from_entries
  else error("incomplete data or plot outside scale") end' >"$data"
passes=$(jq -er '[.platforms[][]|select(.status=="PASS")]|length' "$r/readiness.json")
sed -e "s/171 of 200/$passes of 200/" -e 's/XII/XVI/g;s/Phase XI</Phase XII</g;s/XI median/XII median/g' \
  -e 's/50663180523/50710772695/g;s/50661646857/50710768762/g;s/a7d2dcaa/274dfea6/g' \
  -e 's@5071208e73781626f45c5ec82f86780a327e7319/docs/audits/native-runtime-phase-12@codex/native-performance-13-17/docs/audits/native-runtime-13-17@g' \
  -e 's@<strong>1/5</strong>@<strong id="passed"></strong>@' \
  -e 's/All 50 primary comparisons passed, but many use precompiled workers. Only Windows passed the separate generated-code test./The generated-code test activates the compiler. Many primary workloads run precompiled workers./' \
  -e 's/Neither Mac qualified across both runs. //' \
  -e 's/Same-host comparison with the main branch used in the campaign./Same-host comparison with historical main at 1a454bd7./' \
  -e 's/Kujo main/Historical main/g' \
  -e 's/Compiler memory is still a blocker/Peak memory during compilation/' \
  -e '/^const run=/a\
document.getElementById("passed").textContent=hosts.filter(h=>h.peak.upper<1.15\&\&h.peak.ratio<1.15).length+"/5"
' docs/audits/native-runtime-phase-12/comparison.html |
  awk -v file="$data" '/^const data=$/{print;getline;getline row < file;print row;next} {print}' >"$r/comparison.html"
