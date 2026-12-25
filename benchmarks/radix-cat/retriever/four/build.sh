#!/usr/bin/env bash
# Run in four/ on x86-64 Linux with Blood, Clang, rustc and rattle on PATH.
set -euo pipefail
lib=$1
out=$2
mkdir -p "$out/src"
cp ../{package,radix}.blood "$out/src/"
(cd "$out/src" && blood build retriever --release --opt 3 --emit staticlib -o ../libsort.a)
rattle bodies --crate-name radix --output "$out/radix.rtb" --library-crates core \
  --interface "$lib/core.rti" --codegen-interface "$lib/core.rtc" radix.rt
rattle object -O3 --whole-program --crate-name radix --output "$out/radix.rto" "$out/radix.rtb" "$lib/core.rtb"
rattle imports --crate-name radix --output "$out/imports.o" "$out/radix.rto"

cp ../dog.gray "$out/cat.gray"
sed "s/current_timestamp()/performance_now()/g" ../../radix.kujo > "$out/radix.kujo"
rust=(rustc -O -C target-cpu=x86-64-v3)
for mode in timed check; do
  cp ../../radix.rs "$out/rust.rs"
  native=(clang++ -std=c++17 -O3 -march=x86-64-v3 ../native.cpp)
  if [[ "$mode" == check ]]; then
    # Validate the intermediate stable scatter as well, outside measurement.
    sed -i -e 's/0\.\.=108/0..=0/' \
      -e '/let start = Instant::now();/i\        let mut expected = pixels.clone(); expected.sort_by_key(|v| v % 1000);' \
      -e '/assert_eq!(pixels, original);/a\        assert_eq!(scratch, expected);' "$out/rust.rs"
    native+=(-DVERIFY)
  fi
  "${rust[@]}" "$out/rust.rs" -o "$out/$mode-rust"
  "${native[@]}" "$out/libsort.a" -o "$out/$mode-blood"
  "${native[@]}" "$out/imports.o" -o "$out/image"
  rattle link --unproved --crate-name radix --output "$out/$mode-rattle" --image "$out/image" "$out/radix.rto"
done
(cd "$out" && ./check-blood && ./check-rattle && ./check-rust)
