#!/usr/bin/env bash
set -euo pipefail
# One isolated round for a host that throttles during sustained runs.
# Run the Rust --floor comparison first to verify parity and warm up.
[[ $# == 2 && $1 =~ ^[1-9][0-9]?$ && $2 =~ ^[1-9][0-9]{0,5}$ ]] || {
  echo "usage: bash grep_floor_round.sh JOBS ROUND" >&2
  exit 2
}
unset KUJO_GREP_CACHE KUJO_GREP_WATCH RIPGREP_CONFIG_PATH RIPGREP_THREADS PACK_AUDIT
root=/mnt/bench/drivers/net
jobs=$1
round=$2
modes=(base raw off open read)
patterns=(TODO '[A-Z]+_SUSPEND')
for k in {0..4}; do
 mode=${modes[$(((k+round-1)%5))]}
 for i in 0 1;do
  q=$(((round+i)%2))
  pattern=${patterns[$q]}
  case "$mode" in
   base) cmd=(./base grep -j "$jobs" -n "$pattern");;
   raw) cmd=(./rawgrep -t "$jobs" -n "$pattern");;
   off) cmd=(./rawgrep -t "$jobs" --no-cache -n "$pattern");;
   open|read) cmd=(./pack "--$mode" -j "$jobs");;
  esac
  start=${EPOCHREALTIME/./}
  "${cmd[@]}" "$root" >/dev/null
  us[$q]=$((${EPOCHREALTIME/./}-start))
  ((us[q]>0))
 done
 printf '%s,%s,%s,%d.%03d,%d.%03d,%d.%03d\n' "$jobs" "$round" "$mode" "$((us[0]/1000))" "$((us[0]%1000))" "$((us[1]/1000))" "$((us[1]%1000))" "$(((us[0]+us[1])/1000))" "$(((us[0]+us[1])%1000))"
done
