set -eu
r=docs/audits/native-runtime-13-17
cat <<'MD'
# Production qualification

Both campaigns used stock release settings with the native-default feature.
The [first](50710768762.md) and [repeat](50710772695.md) workload tables
include the ten primary workloads, sequential Clang and comparable composed
C controls where available. The following tables use the corresponding
raw [host records](production/). Ratios divide trial elapsed time by control.
Previous refers to Phase XII. Main refers to 1a454bd7. Intervals are paired bounds from the committed verifier.

MD
for id in 50710768762 50710772695; do
d=$r/production/$id
echo "## [Run $id](https://github.com/kujolang/kujo/actions/runs/$id)"
echo
echo '### Warm recovery in microseconds'
echo
echo '| Host | Work | Historical main | XII | Trial | Trial / main interval | Trial / XII interval | First / main |'
echo '|---|---|---:|---:|---:|---|---|---:|'
jq -r 'def f: .*1000|round/1000;def us: ./1000|f;def ci: "\(.lower|f)–\(.upper|f)";.host as $h|.recovery|to_entries[]|select(.key=="fixed8" or ($h=="linux-x86_64" and (.key=="compact" or .key=="wide" or .key=="sparse")) or ($h=="windows-x86_64" and .key=="tree") or ($h=="macos-x86_64" and .key=="dynamic"))|.key as $key|.value|[$h,$key,(.warm.original.control.median|us),(.warm.previous.control.median|us),(.warm.original.trial.median|us),(.warm.original|ci),(.warm.previous|ci),(.first.ratio|f)]|"| "+join(" | ")+" |"' "$d"/*/campaign.json
echo
echo '### Peak memory and stability'
echo
echo '| Host | Primary | Apps | Generated VM bytes | Generated auto bytes | Excess | Upper | Mixed soak iterations | RSS growth bytes |'
echo '|---|---:|---:|---:|---:|---:|---:|---:|---:|'
jq -r 'def pct: (((.-1)*10000|round)/100|tostring)+"%";[.host,.primary_passes,.application_passes,.generated.stats.control.median,.generated.stats.trial.median,(.generated.stats.ratio|pct),(.generated.stats.upper|pct),.iterations,.stability.growth_bytes]|"| "+join(" | ")+" |"' "$d"/*/campaign.json
echo
echo '### Startup against Phase XII and cost breakdown'
echo
echo '| Host | XII ms | Trial ms | Paired interval | p95 ratio | Frontend ratio | First output ratio | Instrumented compiler µs | Native call µs |'
echo '|---|---:|---:|---|---:|---:|---:|---:|---:|'
jq -r 'def f: .*1000|round/1000;.previous.startup as $x|[.host,($x.control.median/1e6|f),($x.trial.median/1e6|f),"\($x.lower|f)–\($x.upper|f)",($x.p95_ratio|f),(.compile.median_ratio|f),(.first_output.median_ratio|f),(.lifecycle.instrumented_compile_ns/1000|f),(.lifecycle.instrumented_call_ns/1000|f)]|"| "+join(" | ")+" |"' "$d"/*/campaign.json
if [ "$id" != 50710772695 ]; then echo; fi
done
