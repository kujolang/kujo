#!/usr/bin/env bash
# Reduced diagnostic inputs only. Do not mix these timings into the scorecard.
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
sed 's/r < 500/r < 5/' churn.kujo >"$tmp/churn.kujo"
# Same stream as (i*17+r)%997. The VM recognizes modular multiply-add stores.
sed -e '/mut i := 0/i\        mut x := (r + 980) % 997' \
    -e 's/v\[i\] = (i \* 17 + r) % 997/x = (x * 1 + 17) % 997\n            v[i] = x/' \
    "$tmp/churn.kujo" >"$tmp/churn-alt.kujo"
sed 's/2000/200/g' spectral_norm.kujo >"$tmp/spectral_norm.kujo"
# Consecutive triangular numbers differ by i+j+1. A transposed row
# also increases its extra j term by one at each column.
sed -e '/if transpose {/a\            mut d := i * (i + 1) / 2 + 1' \
    -e '/} else {/a\            mut d := i * (i + 1) / 2 + i + 1' \
    -e '/let ij :=/d' -e '/let d :=/d' \
    -e '/if transpose {/,/} else {/s/j += 1/d += i + j + 2\n                j += 1/' \
    -e '/} else {/,/^        }$/s/j += 1/d += i + j + 1\n                j += 1/' \
    "$tmp/spectral_norm.kujo" >"$tmp/spectral_norm-alt.kujo"
echo 'case,variant,round,ms,rss_kib,checksum'
for name in churn spectral_norm; do
    expected=''
    for r in 1 2 3; do
        variants=(original alternate)
        if (( r == 2 )); then variants=(alternate original); fi
        for variant in "${variants[@]}"; do
            src=$name
            if [[ $variant == alternate ]]; then src=$name-alt; fi
            stats=$(./measure "$tmp/out" ./kujo run --auto-jit "$tmp/$src.kujo")
            read -r ms rss rc <<<"$stats"
            value=$(cat "$tmp/out")
            [[ $rc == 0 && $value =~ ^[0-9]+$ ]]
            if [[ -z $expected ]]; then expected=$value; fi
            [[ $value == "$expected" ]]
            echo "$name,$variant,$r,$ms,$rss,$value"
        done
    done
done
# Confirm the rolling stream at the original size against the upstream result.
sed 's/r < 5 {/r < 500 {/' "$tmp/churn-alt.kujo" >"$tmp/full.kujo"
for r in 1 2 3; do
    stats=$(./measure "$tmp/out" ./kujo run --auto-jit "$tmp/full.kujo")
    read -r ms rss rc <<<"$stats"
    [[ $rc == 0 && $(cat "$tmp/out") == 248999187750 ]]
    echo "churn,alternate-full,$r,$ms,$rss,248999187750"
done
