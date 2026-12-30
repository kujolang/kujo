#!/usr/bin/env bash
# Run in a fresh Linux scratch directory alongside gracesrc and ichorsrc.
set -euo pipefail
cc -O2 gracesrc/bench/measure.c -o measure
awk 'BEGIN {
    printf "["
    for (i=0;i<100000;i++)
        printf "%s{\"id\":%d,\"name\":\"user_%06d\",\"score\":%d,\"active\":%s,\"tags\":[\"a\",\"b\"]}", i?",":"", i, i, i*37%10000, i%2?"false":"true"
    printf "]"
}' >payload.json
test "$(wc -c <payload.json)" = 7827791
for name in base64 sha256 json sort tail_lcg collatz mandelbrot; do
    g=bench/std_grace/$name.grace
    i=bench/std_ichor/$name.ichor
    case "$name" in
        json)
            for f in gracesrc/$g ichorsrc/$i; do
                sed 's|/tmp/grace_std_bench/payload.json|payload.json|' "$f" > "$f.local.${f##*.}"
            done
            g=$g.local.grace
            i=$i.local.ichor ;;
        collatz|tail_lcg|mandelbrot)
            g=bench/grace/$name.grace
            i=bench/codegen/${name/tail_lcg/tailcall}.ichor
            if [[ $name == mandelbrot ]]; then
                sed -n '/^    "mandelbrot": """/,/^""",/p' gracesrc/bench/vs_ichor.py |
                    sed '1s/.*"""//;$d' >gracesrc/$g
                grep -q 'max_iter' gracesrc/$g
            fi ;;
    esac
    (cd gracesrc && build/grace build "$g" --release -o "../grace-$name")
    (cd ichorsrc && build/ichor build --release "$i" -o "../ichor-$name")
done
(cd ichorsrc && build/ichor build --release --no-alg-opt bench/codegen/tailcall.ichor -o ../scalar-tail_lcg)
(cd gracesrc && build/grace build bench/grace/vec_sum.grace --release -o ../grace-vec_sum)
(cd ichorsrc && build/ichor build --release bench/codegen/vec_sum.ichor -o ../ichor-vec_sum)
