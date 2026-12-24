#!/bin/sh
# Run only against explicit absolute paths, outside any user project.
set -eu
export LC_ALL=C
bin=$(cd "${1:?provide the directory containing all four executables}" && pwd)
du_ref=${2:?absolute path to GNU du}
awk_ref=${3:?absolute path to awk}
jq_ref=${4:?absolute path to jq}
for ref in "$du_ref" "$awk_ref" "$jq_ref"; do
    case "$ref" in /*) test -x "$ref";; *) exit 2;; esac
done
root=$(mktemp -d "${TMPDIR:-/tmp}/kujo utility parity.XXXXXX")
trap 'rm -r "$root"' EXIT
cd "$root"
mkdir -p 'tree/space dir'
printf 'abc' >tree/.hidden
printf 'x' >'tree/space dir/leaf'
ln tree/.hidden link
ln -s tree/.hidden sym
printf 'x 1\ny 2\nz 3' >records
printf 'a,2\nb,5\na,3\n' >csv
printf '%s\n' '{"a":1}' '{"a":2}' >rows
printf '%s\n' '[{"v":2},{"v":1}]' >array
printf '%s\n' '{print NR, $NF}' >program
printf '%s\n' '.a' >filter
mkdir -p siblings/a siblings/b siblings/c siblings/d siblings/e
printf 'abc' >siblings/d/one
ln siblings/d/one siblings/b/two
ln -s ../b/two siblings/a/symlink
printf '5:9\n-3:7\n2:5\n0:9' >'field data'
printf '%s\n' '{"x":{"val":3},"k":"one"}' '{"k":false}' '{}' >'projection data'
total=0
failed=0
compare() {
    tool=$1
    shift
    case "$tool" in du) ref=$du_ref;; awk) ref=$awk_ref;; jq) ref=$jq_ref;; esac
    a=0
    "$ref" "$@" </dev/null >expected 2>referr || a=$?
    for entry in kujo standalone; do
        b=0
        if test "$entry" = kujo; then
            "$bin/kujo" "$tool" "$@" </dev/null >actual 2>err || b=$?
        else
            "$bin/$tool" "$@" </dev/null >actual 2>err || b=$?
        fi
        total=$((total+1))
        if ! cmp -s expected actual || test "$a" != "$b" ||
            { test -s referr && ! test -s err; } || { ! test -s referr && test -s err; }; then
            printf 'FAIL %s %s %s (status %s vs %s)\n' "$entry" "$tool" "$*" "$a" "$b"
            diff -u expected actual || :
            cat err
            failed=$((failed+1))
        fi
    done
}
compare du -sh tree
compare du -sk tree
compare du -bm tree
compare du -bc tree/.hidden link
compare du -blc tree/.hidden link
compare du -b0 'tree/space dir/leaf'
compare du -B 512 tree
compare du -d 0 tree
compare du -bH sym
compare du --exclude=.hidden -sb tree
compare du -sk missing tree
compare du -sk siblings
compare du -sb0 siblings
compare du -slb siblings
compare du -ak 'tree/space dir'
compare awk -F, '{sum[$1]+=$2} END {print sum["a"]}' csv
compare awk -v n=2 '$2>=n {print $1}' records
compare awk -f program records csv
compare awk 'BEGIN {OFS=":"} {print FILENAME,FNR,NR,NF}' records csv
compare awk '/y/,/z/' records
compare awk '{printf "%s %02d\n",$1,$2}' records
compare awk 'function sq(n){return n*n} {print sq($2)}' records
compare awk 'BEGIN {for(i=0;i<4;i++) print i; exit 7} END {print "done"}'
compare awk '{n=split($0,a," "); print a[n]}' records
compare awk '$1 ~ /[xy]/ {next} {print toupper($1)}' records
compare awk '{ $1 = $1 $2; print $0 }' records
compare awk 'BEGIN {print 4/2}'
compare awk -F: '$2 % 3 != 1 { print $1 }' 'field data'
compare awk -F: '$1 >= 0 {print $0}' 'field data'
compare awk -F: '{amount[$2]+=$1} END {print amount["9"]}' 'field data'
compare awk -F: '{hist[$1]+=$2} END {print hist[NR-2]}' 'field data'
compare jq -c . rows
compare jq -r -f filter rows
compare jq -sc 'map(.a)|add' rows
compare jq -c 'sort_by(.v)' array
compare jq -c 'group_by(.v)' array
compare jq -c 'map(.v += 3)' array
compare jq -c '.[-1].v' array
compare jq -c '.[0:1]' array
compare jq -c 'reduce .[] as $x (0; .+$x.v)' array
compare jq -c '.[]|select(.v==2)|.v' array
compare jq -c '.[]|"number=\(.v)"' array
compare jq -n --arg v text '$v'
compare jq -n --argjson v false '$v // 42'
compare jq -ne empty
compare jq -ne false
compare jq -ne null
compare jq -ne 0
compare jq -c 'if .a>1 then .a else 0 end' rows
compare jq -c '.a as $x | $x*2' rows
compare jq -c '.a | type' rows
compare jq -R . records
compare jq -Rs . csv
compare jq -c '.' records
compare jq -n 'if'
compare jq -c '.x.val' 'projection data'
compare jq -c '{k,v:.x.val}' 'projection data'
compare jq -c '{first:.k,last:.k}' 'projection data'
compare jq -c '.k' 'projection data'
printf '%s comparisons, %s mismatches\n' "$total" "$failed"
test "$failed" = 0
