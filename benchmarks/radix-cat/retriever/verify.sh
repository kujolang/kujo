#!/usr/bin/env bash
# Untimed validation on the first permutation. Both passes must be stable.
set -euo pipefail
out=$1
cmp dog.gray "$out/cat.gray"
cp ../radix.kujo "$out/"
clang++ -std=c++17 -O3 -DBLOOD_IR -DVERIFY native.cpp "$out/dog.o" -o "$out/verify_blood"
sed -e 's/0\.\.=108/0..=0/' \
      -e '/let start = Instant::now();/i\
        let mut expected = pixels.clone();\
        expected.sort_by_key(|v| v % 1000);
' -e '/assert_eq!(pixels, original);/a\
        assert_eq!(scratch, expected);
' ../radix.rs > "$out/verify_rust.rs"
rustc -O -C target-cpu=x86-64-v3 "$out/verify_rust.rs" -o "$out/verify_rust"
(cd "$out" && ./verify_blood && ./verify_rust)
verifier="$(cd .. && pwd)/verify-packed.cjs"
(cd "$out" && RAYON_NUM_THREADS=1 node "$verifier" "$2")
