#!/bin/bash
# Run from the compiler-profiles directory. Only discard our own target trees.
set -euo pipefail
cd "$(dirname "$0")"
py=${PYTHON:-python3}
for name in "$@"; do
    case "$name" in fat-1|thin-1|thin-8|thin-16) ;; *) exit 2;; esac
    dir="output/$name"
    test ! -e "$dir"
    df -h .
    if ! "$py" -B build.py "$name"; then
        # Preserve logs and any successful phase. Never score a partial profile.
        if [[ -d "$dir/target" && ! -L "$dir" && ! -L "$dir/target" ]]; then
            rm -rf -- "$dir/target"
        fi
        exit 1
    fi
    test ! -e "$dir/target"
    cmp "$dir/fresh" "$dir/rebuild" && echo "Identical outputs for $name" || echo "Hashes differ for $name"
    rm -- "$dir/fresh"
    df -h .
done
