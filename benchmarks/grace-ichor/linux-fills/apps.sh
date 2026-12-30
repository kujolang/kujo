#!/usr/bin/env bash
# Run in scratch with both binaries and Grace's timer.
set -euo pipefail
root=$PWD
tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
mapfile -t offsets <offsets
echo 'app,engine,round,ms,rss_kib,output_sha256'
for app in fence runledger source-index shift-coverage; do
    dir=$root
    case $app in
        fence|runledger) dir=$root/$app; argv=(driver.kujo) ;;
        source-index) argv=(source-index.kujo -- source.txt "${offsets[@]}") ;;
        shift-coverage) argv=(shift-coverage.kujo -- shifts.json) ;;
    esac
    for ((r=1; r<=${APP_ROUNDS:-3}; r++)); do
        engines=(main kujo)
        if (( r % 2 == 0 )); then engines=(kujo main); fi
        for engine in "${engines[@]}"; do
            stats=$(cd "$dir" && "$root/measure" "$tmp/out" "$root/$engine" run --auto-jit "${argv[@]}")
            read -r ms rss rc <<< "$stats"
            [[ $rc == 0 && -s "$tmp/out" ]]
            if [[ ! -f "$tmp/$app" ]]; then cp "$tmp/out" "$tmp/$app"; fi
            cmp "$tmp/$app" "$tmp/out"
            echo "$app,$engine,$r,$ms,$rss,$(sha256sum "$tmp/out" | cut -d' ' -f1)"
        done
    done
done
