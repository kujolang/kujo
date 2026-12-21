#!/usr/bin/env bash
# Consume only independently rebuilt and checked campaign files.
set -euo pipefail
r=docs/audits/native-runtime-13-17
for run in 50710768762 50710772695;do
  (
    echo "# Production campaign [$run](https://github.com/kujolang/kujo/actions/runs/$run)"
    echo
    echo 'Warm elapsed nanoseconds. Reference is historical main 1a454bd7. The trial is 274dfea6. Both ran on the same host. Smaller time ratios favor Kujo. Sequential Clang executes every step. Composed Clang uses the same block algorithm, with a batched clock that amortizes call costs. Peak columns are bytes. The primary peaks exclude explicit compiler stress, which is reported separately.'
    for host in linux-x86_64 linux-aarch64 macos-x86_64 macos-aarch64 windows-x86_64;do
      echo
      echo "## $host"
      echo
      echo '| Work | Reference | Trial | Sequential C | Trial / C | Composed C | Trial / composed | VM peak | Auto peak |'
      echo '|---|---:|---:|---:|---:|---:|---:|---:|---:|'
      jq -r 'def f: .*100000|round/100000; .composed_ns as $c | .primary|to_entries[]|.key as $k|.value|
        [$k,.base_ns,.candidate_ns,.clang_ns,(.candidate_ns/.clang_ns|f),
         (if $c[$k] then ($c[$k]|f) else "—" end),
         (if $c[$k] then (.candidate_ns/$c[$k]|f) else "—" end),.vm_bytes,.auto_bytes]|
         "| "+join(" | ")+" |"' "$r/production/$run/$host/campaign.json"
    done
  ) >"$r/$run.md"
done
