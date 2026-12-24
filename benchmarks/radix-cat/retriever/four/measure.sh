#!/usr/bin/env bash
# Arguments: absolute scratch directory, absolute kujo-run path.
set -euo pipefail
cmp ../dog.gray "$1/cat.gray"
# Guest wall time can step backwards. Keep the timed boundaries and use monotonic ms.
sed "s/current_timestamp()/performance_now()/g" ../../radix.kujo > "$1/radix.kujo"
test "$(grep -c "performance_now()" "$1/radix.kujo")" -eq 2
cd "$1"
export RAYON_NUM_THREADS=1
order=(kujo rust blood rattle)
for round in 0 1 2 3; do
  for offset in 0 1 2 3; do
    name=${order[$(((round + offset) % 4))]}
    echo "$round $name"
    file="$round-$name.txt"
    if [[ "$name" == kujo ]]; then
      taskset -c 0 "$2" radix.kujo > "$file"
    else
      taskset -c 0 "./timed-$name" > "$file"
    fi
    test "$(wc -l < "$file")" -eq 109
  done
done
