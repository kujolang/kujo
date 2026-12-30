#!/usr/bin/env bash
# Diagnostic only. Use run.sh mapint for the cross-language comparison.
set -euo pipefail
echo 'engine,round,insert_us,lookup_us,remove_us,checksum'
for r in 1 2 3 4; do
    engines=(main kujo)
    if (( r % 2 == 0 )); then engines=(kujo main); fi
    for engine in "${engines[@]}"; do
        result=$(./"$engine" run --auto-jit phases.kujo)
        mapfile -t values <<< "$result"
        [[ ${#values[@]} == 4 && ${values[3]} == 1500006000000 ]]
        (IFS=,; echo "$engine,$r,${values[*]}")
    done
done
