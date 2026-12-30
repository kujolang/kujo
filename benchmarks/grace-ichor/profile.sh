#!/usr/bin/env bash
# Run in the same scratch directory as run.sh. Only instrument copies.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
sed -e '/mut data :=/i\    let t0 := time_ns()
/mut state :=/i\    let t1 := time_ns()
/let ordered :=/i\    let t2 := time_ns()
/mut checksum :=/i\    let t3 := time_ns()
/return checksum/i\    let t4 := time_ns()\n    print(t1-t0)\n    print(t2-t1)\n    print(t3-t2)\n    print(t4-t3)' sort.kujo > "$tmp/sort.kujo"
# Keep the call, frame setup, counter and outer loop. No inner iterations.
sed 's/mut n := start/mut n := 1/' collatz.kujo > "$tmp/empty.kujo"
echo 'engine,round,range_ns,fill_ns,sort_ns,verify_ns,empty_calls_ms'
for r in 1 2 3; do
    for engine in "$@"; do
        values=$("./$engine" run --auto-jit "$tmp/sort.kujo")
        readarray -t timings <<< "$values"
        [[ ${#timings[@]} == 5 && ${timings[4]} == 529663518 ]]
        stats=$(./measure "$tmp/result" "./$engine" run --auto-jit "$tmp/empty.kujo")
        read -r ms rss rc <<< "$stats"
        [[ $rc == 0 && $(cat "$tmp/result") == 0 ]]
        echo "$engine,$r,${timings[0]},${timings[1]},${timings[2]},${timings[3]},$ms"
    done
done
