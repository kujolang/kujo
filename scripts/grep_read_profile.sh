#!/usr/bin/env bash
# Linux companion to grep_head_to_head.rs. Use the same static drivers/net
# fixture. strace perturbs scheduling, so never time this command.
set -euo pipefail
if [[ $# != 2 ]]; then
    echo "usage: $0 KUJO PATH_TO_DRIVERS_NET" >&2
    exit 2
fi
tree=$(realpath -- "$2")
# strace escapes non-ASCII and control bytes. Require a plain fixture path
# so the descriptor annotation below can be compared literally.
[[ -d $tree && $tree =~ ^/[a-zA-Z0-9_./-]+$ ]] || exit 2
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
unset KUJO_GREP_CACHE KUJO_GREP_WATCH RIPGREP_CONFIG_PATH RIPGREP_THREADS
printf 'pattern,rank,files,reads,eof,bytes,overlap,reads_256k,reads_64k\n'
for pattern in TODO '[A-Z]+_SUSPEND'; do
    dir=$(mktemp -d "$tmp/run.XXXXXXXX")
    strace -ff -qq -s 0 -yy -e trace=pread64 -o "$dir/thread" -- \
        "$1" grep -n "$pattern" "$tree" >/dev/null
    # Each worker scans one file at a time. Offset zero begins a file.
    # Count successful returned bytes, not requested lengths or wall time.
    awk -v root="<$tree/" '
        /^pread64\(/ && index($0, root) && $NF ~ /^[0-9]+$/ {
            worker = FILENAME
            offset = $(NF-2) + 0
            capacity = $(NF-3) + 0
            bytes = $NF + 0
            if (!offset) {
                files[worker]++
                last[worker] = 0
            }
            if (!bytes) eof[worker]++
            if (last[worker] > offset) overlap[worker] += last[worker] - offset
            last[worker] = offset + bytes
            total[worker] += bytes
            calls[worker]++
            if (capacity >= 262144) bulk[worker]++
            else if (capacity >= 65536) small[worker]++
            seen++
        }
        END {
            if (!seen) {
                print "No fixture pread64 calls found" > "/dev/stderr"
                exit 1
            }
            for (k in calls) print files[k]+0, calls[k], eof[k]+0, total[k],
                overlap[k]+0, bulk[k]+0, small[k]+0
        }
    ' "$dir"/thread.* | LC_ALL=C sort -k4,4nr |
        awk -v p="$pattern" -v OFS=, '{print p,NR,$1,$2,$3,$4,$5,$6,$7}'
done
