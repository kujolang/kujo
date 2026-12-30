#!/usr/bin/env bash
# Compare the implementation steps in one session with unchanged mapint input.
set -euo pipefail
out=$(mktemp)
trap 'rm -f "$out"' EXIT
echo 'engine,round,ms,rss_kib,checksum'
engines=(main first spans kujo)
for r in 1 2 3 4; do
    for offset in 0 1 3 2; do
        engine=${engines[(r-1+offset)%4]}
        stats=$(./measure "$out" "./$engine" run --auto-jit mapint.kujo)
        read -r ms rss rc <<< "$stats"
        [[ $rc == 0 && $(cat "$out") == 1500006000000 ]]
        echo "$engine,$r,$ms,$rss,$(cat "$out")"
    done
done
