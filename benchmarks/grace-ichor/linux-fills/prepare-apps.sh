#!/usr/bin/env bash
# Run from this directory. Use an empty scratch directory and local checkouts.
set -euo pipefail
out=${1:?scratch directory}
fence=${2:?Fence checkout}
ledger=${3:?RunLedger checkout}
mkdir -p "$out"/{fence,runledger}
git -C "$fence" archive 9fdf06dc92d067fb8a079136bda683566f6bc775 src | tar xf - -C "$out/fence"
git -C "$ledger" archive ab0ec5d2edb7ffd913f48d092aa6fc17cab58d13 src | tar xf - -C "$out/runledger"
cp fence.kujo "$out/fence/driver.kujo"
cp runledger.kujo "$out/runledger/driver.kujo"
cp source-index.kujo shift-coverage.kujo shifts.json "$out/"
# A fixed, LF-delimited corpus of actual Kujo source at the baseline.
git -C ../../.. ls-tree -r --name-only bdb7b1bd src |
    grep '\.rs$' | while IFS= read -r file; do
        git -C ../../.. show "bdb7b1bd:$file"
    done >"$out/source.txt"
LC_ALL=C awk 'NR % 2000 == 1 {print offset+0} {offset+=length($0)+1}' "$out/source.txt" >"$out/offsets"
