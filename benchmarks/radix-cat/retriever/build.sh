#!/usr/bin/env bash
# Native Intel macOS. Pass the Blood --emit ir directory and a scratch directory.
set -euo pipefail
ir=$1
out=$2
mkdir -p "$out"
shard=$(grep -l '^define internal fastcc .*retriever.restore_pixels' "$ir"/*-shard_*.ll)
func=$(awk '/^define internal fastcc .*retriever.restore_pixels/ {sub(/\(.*/,"",$6);print $6}' "$shard")
[[ "$func" == '@blood$retriever_retriever.restore_pixels$'* ]]
# Link the diagnostic strings into the same Mach-O object as their relative
# references. Only the ELF section name is platform specific.
sed '/^@\.fn_.* = external hidden constant i8/d' "$shard" > "$out/host.ll"
grep -h '^@\.fn_.* = hidden unnamed_addr constant' "$ir"/*-entry.ll |
    sed 's/section ".blood_blame"/section "__TEXT,__const"/' >> "$out/host.ll"
# Adapt the slice-pointer calling convention without changing the sort body.
cat >> "$out/host.ll" <<IR
define i64 @dog_sort(ptr %pixels, ptr %scratch) {
    %n = call fastcc i64 $func(ptr %pixels, ptr %scratch)
    ret i64 %n
}
IR
opt -passes=internalize,globaldce -internalize-public-api-list=dog_sort "$out/host.ll" -o "$out/dog.bc"
clang -O3 -c "$out/dog.bc" -o "$out/dog.o"
# Keep the original Rust harness. Substitute just the timed sort for Blood.
sed '/let mut cols =/,/let elapsed = start.elapsed()/c\
        restore(\&mut pixels, \&mut scratch);\
        let elapsed = start.elapsed();
' ../radix.rs > "$out/blood.rs"
cat bridge.rs >> "$out/blood.rs"
rustc -O -C target-cpu=x86-64-v3 -C link-arg="$out/dog.o" "$out/blood.rs" -o "$out/blood"
rustc -O -C target-cpu=x86-64-v3 ../radix.rs -o "$out/rust"
cp dog.gray "$out/cat.gray"
