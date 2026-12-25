#!/bin/sh
# The clean recipient gets two releases, no project or package manager.
set -eu
! command -v kujo || exit 1
! command -v kennel || exit 1
cd /tmp
cp -R /incoming/first previous
cp -R /incoming/second 'moved report'
app='/tmp/moved report/orders-report'
"$app" --sample --json >result 2>errors
test ! -s errors
test "$(cat result)" = '{"EUR":200,"USD":500}'
rm 'moved report/orders.csv'
status=0
"$app" --sample --json >result 2>errors || status=$?
test "$status" = 5
test ! -s result
grep -q 'missing or linked file: orders.csv' errors
mv previous restored
restored/orders-report --sample --json >result 2>errors
test ! -s errors
test "$(cat result)" = '{"EUR":200,"USD":500}'
echo 'Clean offline recipient and rollback passed'
