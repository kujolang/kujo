#!/usr/bin/env bash
# Complete a sweep before starting the next round. Rotate engine order.
set -euo pipefail
for round in 1 2 3; do
    FIRST_ROUND=$round ROUNDS=$round bash run.sh mapint heap quicksort_2m \
        sieve_50m sum_proved churn spectral_norm nbody crc32c | {
        if (( round > 1 )); then read -r header; fi
        cat
    }
done
