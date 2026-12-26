#!/bin/bash
# Additional coverage when tests/head/head-c.sh skips its ulimit probe.
# This independent check never changes the upstream outcome.
set -eu
export LC_ALL=C
candidate=$PWD/head
control=${GNU_BIN:-/usr/bin}/head
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
cd "$work"
for tool in "$control" "$candidate"; do
  printf 'abc\n' > in
  test "$({ "$tool" -c1; "$tool" -c1; } <in)" = ab
  printf 'abc\ndef\n' >in
  test "$({ dd bs=1 count=1 status=none >/dev/null; "$tool" -c-4; } <in)" = bc
  (ulimit -v 16384 && "$tool" --bytes=-9223372036854775807 </dev/null)
  for file in /proc/version /sys/kernel/profiling;do
    if test -r "$file";then
      cat "$file" >copy
      "$control" -c -1 copy >expected
      "$tool" -c -1 "$file" >actual
      cmp actual expected
    fi
  done
  echo "$tool offset, 16 MiB virtual limit and readable kernel files passed"
done
