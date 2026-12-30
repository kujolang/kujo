#!/usr/bin/env bash
# Run after bootstrapping the two pinned compilers in REPRODUCE.md.
set -euo pipefail
cc -O2 gracesrc/bench/measure.c -o measure
for name in churn heap mapint crc32c sieve_50m quicksort_2m nbody spectral_norm sum_proved; do
    g=bench/grace/$name.grace
    i=bench/codegen/${name/quicksort_2m/quicksort}.ichor
    case $name in
        churn|heap|mapint|crc32c)
            g=bench/std_grace/$name.grace
            i=bench/std_ichor/$name.ichor ;;
        spectral_norm|sum_proved)
            g=bench/grace/$name.parity.grace
            sed -n "/^    \"$name\": \"\"\"/,/^\"\"\",/p" gracesrc/bench/vs_ichor.py |
                sed '1s/.*"""//;$d' > "gracesrc/$g"
            grep -q 'pub fn main' "gracesrc/$g" ;;
    esac
    (cd gracesrc && build/grace build "$g" --release -o "../grace-$name")
    (cd ichorsrc && build/ichor build --release "$i" -o "../ichor-$name")
done
