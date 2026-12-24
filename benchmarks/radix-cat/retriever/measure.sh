#!/usr/bin/env bash
# Use the scratch directory from build.sh and an absolute path to kujo-run.
set -euo pipefail
script="$(cd .. && pwd)/radix.kujo"
cmp dog.gray "$1/cat.gray"
cd "$1"
export RAYON_NUM_THREADS=1
order=(kujo rust blood)
for round in 0 1 2; do
  for offset in 0 1 2; do
    name=${order[$(((round + offset) % 3))]}
    echo "$round $name"
    if [[ "$name" == kujo ]]; then
      "$2" "$script" > "$round-$name.txt"
    else
      "./$name" > "$round-$name.txt"
    fi
    test "$(wc -l < "$round-$name.txt")" -eq 109
  done
done
