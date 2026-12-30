#!/usr/bin/env bash
set -euo pipefail
declare -A expected=(
    [base64]=33595392
    [sha256]=c46af5afefd58e2679edfeb6c3823706b8796e6494d8c9c76d3d8dfdde43fc11
    [vec_sum]=248998078500 [json]=100000 [sort]=529663518 [tail_lcg]=1042931114
    [collatz]=131434424 [mandelbrot]=329048732
)
out=$(mktemp)
trap 'rm -f "$out"' EXIT
printf 'case,engine,round,ms,rss_kib,checksum\n'
if (( $# == 0 )); then set -- base64 sha256 json sort tail_lcg collatz mandelbrot vec_sum; fi
for name in "$@"; do
    engines=(grace ichor auto-jit)
    case ${KUJO_CONTROLS:-0} in
        main) engines=(main auto-jit) ;;
        release) engines=(release) ;;
        tiering) engines=(release release-vm) ;;
        previous) engines=(prior release auto-jit) ;;
        0)
            if [[ $name == vec_sum ]]; then engines+=(hoisted); fi
            if [[ $name == tail_lcg ]]; then engines+=(scalar vm jump); fi
            ;;
        *) echo "Unknown KUJO_CONTROLS value" >&2; exit 2 ;;
    esac
    for ((r=1;r<=${ROUNDS:-3};r++)); do
        for index in "${!engines[@]}"; do
            engine=${engines[(index+r-1)%${#engines[@]}]}
            case $engine in
                main|prior|release) cmd=("./$engine" run --auto-jit "$name.kujo") ;;
                release-vm) cmd=(./release run --vm "$name.kujo") ;;
                auto-jit|vm) cmd=(./kujo run "--$engine" "$name.kujo") ;;
                hoisted|jump) cmd=(./kujo run --auto-jit "$engine.kujo") ;;
                *) cmd=("./$engine-$name") ;;
            esac
            result=$(./measure "$out" "${cmd[@]}")
            read -r ms rss rc <<< "$result"
            if [[ $rc != 0 || $(cat "$out") != "${expected[$name]}" ]]; then
                echo "$name $engine failed ($rc), got $(head -c 128 "$out")" >&2
                exit 1
            fi
            echo "$name,$engine,$r,$ms,$rss,${expected[$name]}"
        done
    done
done
