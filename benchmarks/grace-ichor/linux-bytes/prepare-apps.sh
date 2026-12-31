#!/usr/bin/env bash
# Run from this directory with local copies of the two applications.
set -euo pipefail
out=${1:?scratch directory}
mkdir -p "$out"/{fence,readersignal,checksum}
git -C "${2:?Fence checkout}" archive 9fdf06dc92d067fb8a079136bda683566f6bc775 src/util.kujo | tar xf - -C "$out/fence"
git -C "${3:?ReaderSignal checkout}" archive 1d559dddc12cf4c577c3759700e12d463d9fae7d src/common.kujo | tar xf - -C "$out/readersignal"
for app in fence readersignal checksum; do
    git -C ../../.. show 91771d00f487620910511a5491322f33a7abf1d8:src/vm.rs >"$out/$app/source.txt"
    cp "$app.kujo" "$out/$app/driver.kujo"
done
cp ../linux-fills/apps.sh "$out/"
