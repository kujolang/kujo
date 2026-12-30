#!/usr/bin/env bash
set -euo pipefail
declare -A expected=(
    [churn]=248999187750 [heap]=1701327552 [mapint]=1500006000000
    [crc32c]=2380675165 [sieve_50m]=72619546875435 [quicksort_2m]=529663518
    [spectral_norm]=1274224152 [sum_proved]=12750000000 [nbody]=-338158298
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
        four) engines=(grace ichor main auto-jit) ;;
        release) engines=(release) ;;
        tiering) engines=(release release-vm) ;;
        previous) engines=(prior release auto-jit) ;;
        0)
            if [[ $name == vec_sum ]]; then engines+=(hoisted); fi
            if [[ $name == tail_lcg ]]; then engines+=(scalar vm jump); fi
            ;;
        *) echo "Unknown KUJO_CONTROLS value" >&2; exit 2 ;;
    esac
    for ((r=${FIRST_ROUND:-1};r<=${ROUNDS:-3};r++)); do
        for index in "${!engines[@]}"; do
            engine=${engines[(index+r-1)%${#engines[@]}]}
            # Four-way balanced order. Each binary runs in every position
            # and directly precedes each other binary once per four rounds.
            if [[ ${KUJO_CONTROLS:-0} == four ]]; then
                offsets=(0 1 3 2)
                engine=${engines[(offsets[index]+r-1)%4]}
            fi
            case $engine in
                main|prior|release) cmd=("./$engine" run --auto-jit "$name.kujo") ;;
                release-vm) cmd=(./release run --vm "$name.kujo") ;;
                auto-jit|vm) cmd=(./kujo run "--$engine" "$name.kujo") ;;
                hoisted|jump) cmd=(./kujo run --auto-jit "$engine.kujo") ;;
                *) cmd=("./$engine-$name") ;;
            esac
            checksum=${expected[$name]}
            # Ichor truncates the two energies at 1e8, Grace and Kujo round at 1e9.
            if [[ $name == nbody && $engine == ichor ]]; then checksum=-33815829; fi
            result=$(./measure "$out" "${cmd[@]}")
            read -r ms rss rc <<< "$result"
            if [[ $rc != 0 || $(cat "$out") != "$checksum" ]]; then
                echo "$name $engine failed ($rc), got $(head -c 128 "$out")" >&2
                exit 1
            fi
            echo "$name,$engine,$r,$ms,$rss,$checksum"
        done
    done
done
