#!/usr/bin/env bash
# Run against existing binaries. No installation, network access or host tuning.
set -euo pipefail
export LC_ALL=C
if [[ $# != 4 && $# != 5 ]]; then
    echo 'Usage: compare-linux.sh OLD_KUJO_RUN NEW_KUJO_RUN RUST_BASELINE NEW_RESULTS_DIR [RUST_UNSYNC]' >&2
    exit 2
fi
old=$(realpath "$1")
new=$(realpath "$2")
rust=$(realpath "$3")
results=$(realpath -m "$4")
unsync=
if [[ $# == 5 ]]; then unsync=$(realpath "$5"); fi
cpu=${CPU:-1}
[[ $cpu =~ ^[0-9]+$ ]]
mkdir "$results"
cd "$(dirname "$0")"
cp bbtree.kujo check.kujo "$results/"
for n in 16384 1000000; do
    # kujo-run accepts only a file. Bind the argument before any timing starts.
    sed "s/to_int(args()\[0\])/$n/" bench.kujo >"$results/$n.kujo"
    grep -Fxq "let n := $n" "$results/$n.kujo"
done
cd "$results"
{
    date -u
    uname -smr
    grep -m1 'model name' /proc/cpuinfo
    taskset -c "$cpu" grep Cpus_allowed_list /proc/self/status
    cat /proc/loadavg
    sha256sum "$old" "$new" "$rust" ./*.kujo
    if [[ -n $unsync ]]; then sha256sum "$unsync"; fi
} >host.txt
! cmp -s "$old" "$new" || { echo 'Identical runtime binaries' >&2; exit 1; }
for bin in "$old" "$new"; do
    taskset -c "$cpu" "$bin" check.kujo | grep -Fx 'BBTree checks passed'
    taskset -c "$cpu" "$bin" 16384.kujo >/dev/null
done
taskset -c "$cpu" "$rust" 16384 >/dev/null
if [[ -n $unsync ]]; then taskset -c "$cpu" "$unsync" 16384 >/dev/null; fi

snapshot() {
    # Linux fields through steal, excluding guest ticks already in user/nice.
    awk -v core="cpu$cpu" '$1==core {for(i=2;i<=9;i++) total+=$i; print total,$9; found=1} END{exit !found}' /proc/stat
}
echo 'round,build,key,insert,hit,miss,batch,scan64,delete' >timings.csv
echo 'round,build,real_s,user_s,sys_s,steal_pct' >noise.csv
TIMEFORMAT='%R %U %S'
measure() {
    local round=$1 build=$2 stem=$1-$2
    local total0 steal0 total1 steal1
    local -a command
    case "$build" in
        old) command=("$old" 1000000.kujo) ;;
        new) command=("$new" 1000000.kujo) ;;
        rust) command=("$rust" 1000000) ;;
        unsync) command=("$unsync" 1000000) ;;
    esac
    echo "$stem $(date -u +%FT%TZ)"
    snapshot >"$stem.before"
    { time taskset -c "$cpu" "${command[@]}" >"$stem.log" 2>"$stem.err"; } 2>"$stem.time"
    snapshot >"$stem.after"
    read -r total0 steal0 <"$stem.before"
    read -r total1 steal1 <"$stem.after"
    awk -v r="$round" -v b="$build" -v t="$((total1-total0))" -v s="$((steal1-steal0))" '
        NF!=3 || t<=0 || s<0 {exit 1}
        {printf "%s,%s,%s,%s,%s,%.3f\n",r,b,$1,$2,$3,100*s/t}
        END{if(NR!=1)exit 1}' "$stem.time" >>noise.csv
    awk -v r="$round" -v b="$build" '
        BEGIN {split("insert hit miss batch scan64 delete",ops)}
        {i=(NR-1)%7}
        i==0 {
            if ($0!="strings " (NR==1?"false":"true") " size 1000000") exit 1
            row=r "," b "," (NR==1?"integer":"string")
            next
        }
        NF!=4 || $1!=ops[i] || $3!="ns/op" || $4!=(i==5?15625:1000000) || $2+0<=0 {exit 1}
        {row=row sprintf(",%.2f",$2); if(i==6) print row}
        END{if(NR!=14)exit 1}' "$stem.log" >>timings.csv
}
# Rotate every build through first, middle and last position.
for round in 1 2 3; do
    case $round in
        1) order='new rust old' ;;
        2) order='old new rust' ;;
        3) order='rust old new' ;;
    esac
    # Keep the three original slots, pairing both Rust implementations.
    for build in $order; do
        if [[ $build == rust && -n $unsync && $round == 2 ]]; then measure "$round" unsync; fi
        measure "$round" "$build"
        if [[ $build == rust && -n $unsync && $round != 2 ]]; then measure "$round" unsync; fi
    done
done
echo complete
