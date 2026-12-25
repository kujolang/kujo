#!/bin/sh
# Exercise preflight in a disposable input tree with the pinned Linux x64 runner.
set -eu
runner=$1
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/scripts" "$stage/modules" "$stage/examples" "$stage/release"
cp -R scripts/orders-bundle "$stage/scripts/"
cp modules/cli.kujo "$stage/modules/"
cp -R examples/orders-report "$stage/examples/"
cp release/kujo-1.11.0-publication.json "$stage/release/"
cp LICENSE THIRD_PARTY_NOTICES.md "$stage/"
cd "$stage"
reject() {
    status=0
    "$runner" run scripts/orders-bundle/build.kujo -- "$1" "$runner" output >out 2>err || status=$?
    test "$status" = 2
    test ! -s out
    grep -Fq "$2" err
    test ! -e output/manifest.json
}
reject linux-arm64 'runner checksum or target mismatch'
mkdir output
reject linux-x64 'destination exists'
rmdir output
mv examples/orders-report/orders.csv sample
reject linux-x64 'missing or linked input'
mv sample examples/orders-report/orders.csv
echo 'from unreviewed import other' >> examples/orders-report/report.kujo
reject linux-x64 'unreviewed source, imports or asset'
test ! -e output
