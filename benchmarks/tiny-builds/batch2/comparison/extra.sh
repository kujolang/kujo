#!/bin/bash
# Optional, local extension after upstream.sh. Isolate logs from the default run.
set -euo pipefail
export LC_ALL=C
test "$(id -u)" != 0
root=$PWD
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
cp -a upstream/coreutils-9.4 "$work/suite"
cd "$work/suite"
failed=0
for mode in control kujo;do
  for t in echo yes head uniq sort base64;do
    binary=$root/$t
    if test "$mode" = control;then binary=$root/upstream/gnu-$t;fi
    cp "$binary" "src/$t"
    cmp "$binary" "src/$t"
  done
  for script in sort-benchmark-random sort-spinlock-abuse;do
    f=tests/sort/$script
    rm -f "$f.trs" "$f.log"
    status=0
    timeout -k 3 180 make check-TESTS RUN_EXPENSIVE_TESTS=yes RUN_VERY_EXPENSIVE_TESTS=yes \
      TESTS="$f.sh" >"$root/$mode-$script.log" 2>&1 || status=$?
    result=ERROR
    if test -f "$f.trs";then result=$(awk '/^:global-test-result:/{print $2}' "$f.trs"); fi
    if test -f "$f.log";then cp "$f.log" "$root/$mode-$script.test.log";fi
    echo "$mode $f.sh $result $status"
    if [[ $status != 0 || $result != PASS ]]; then failed=1; fi
  done
done
exit "$failed"
