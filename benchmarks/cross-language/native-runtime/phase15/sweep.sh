#!/usr/bin/env bash
# Run from the repository root. Arguments are release trial executables.
set -euo pipefail
old=${1:?Phase XII}
new=${2:?Phase XV}
p=benchmarks/cross-language/native-runtime
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
clang -O3 -DMULTILEVEL "$p/phase7/affine-control.c" -o "$tmp/control"
for n in 1 2 4 8 16 32 64 128 256 512 1024 2048 4096 8192 16384 32768 80000; do
  for ((r=0;r<12;r++)); do
    seed=$((197+r))
    for ((i=0;i<3;i++)); do
      case $(((r+i)%3)) in
        0) "$old" run --auto-jit "$p/phase5/probe.kujo" calls "$n" "$seed" 31 >"$tmp/before";;
        1) "$new" run --auto-jit "$p/phase5/probe.kujo" calls "$n" "$seed" 31 >"$tmp/after";;
        2) "$tmp/control" "$n" "$seed" 31 13 65521 >"$tmp/composed";;
      esac
    done
    awk -v n="$n" -v seed="$seed" '
      BEGIN { x=seed; for(i=0;i<n;i++) x=(x*13+i)%65521 }
      $1!=FNR-1 || $2!=x || $3<0 || (NF!=3 && NF!=4) { exit 1 }
      {parts=split(FILENAME,path,"/"); name=path[parts]
       batch=(name=="composed"?$4:1); if(batch<1 || FNR>31)exit 1
       print n,seed,name,$1,$2,$3,batch }
      END { if(NR!=93)exit 1 }' "$tmp/before" "$tmp/after" "$tmp/composed"
  done
done
