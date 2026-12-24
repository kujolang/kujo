#!/usr/bin/env bash
# Untimed validation on the first permutation. Both passes must be stable.
set -euo pipefail
out=$1
cmp dog.gray "$out/cat.gray"
cp ../radix.kujo "$out/"
for name in blood rust; do
  source=$out/blood.rs
  if [[ $name == rust ]]; then source=../radix.rs; fi
  sed -e 's/0\.\.=108/0..=0/' \
      -e '/let start = Instant::now();/i\
        let mut expected = pixels.clone();\
        expected.sort_by_key(|v| v % 1000);
' -e '/assert_eq!(pixels, original);/a\
        assert_eq!(scratch, expected);
' "$source" > "$out/verify_$name.rs"
  flags=()
  if [[ $name == blood ]]; then flags=(-C link-arg="$out/dog.o"); fi
  rustc -O -C target-cpu=x86-64-v3 ${flags[@]+"${flags[@]}"} "$out/verify_$name.rs" -o "$out/verify_$name"
  (cd "$out" && "./verify_$name")
done
verifier="$(cd .. && pwd)/verify-packed.cjs"
(cd "$out" && RAYON_NUM_THREADS=1 node "$verifier" "$2")
