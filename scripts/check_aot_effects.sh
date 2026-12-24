#!/usr/bin/env bash
# Linux x86-64 test oracle. Observe the emitted ELF only, never the build.
set -euo pipefail
export LC_ALL=C
compiler=$PWD/target/debug/kujo
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"

build() {
    local name=$1 source=$2
    shift 2
    printf '%s\n' "$source" > "$name.kujo"
    "$compiler" native "$name.kujo" --untrusted "$@" -o "$name"
    test "$(stat -c %a "$name")" = 700
}
build pure 'let n := len("hello")'
build reader 'let s := read_stdin(8)' --allow-stdin
build writer 'print(42)' --allow-stdout
build filter 'print(read_stdin(8))' --allow-stdin --allow-stdout
build shadow 'func syscall(n) { return n } func write_all(x) { return syscall(x) } print(write_all(42))' --allow-stdout

# Assert every observed call, including argument descriptors. The process
# must never open, duplicate or retain any additional descriptors.
trace() {
    local name=$1 expected=$2
    printf abc | timeout 10 strace -qq -o trace "./$name" >actual
    awk -v profile="$name" '
        NR == 1 && /^execve\(/ { next }
        /^read\(0, / && (profile=="reader" || profile=="filter") { reads++; next }
        /^write\(1, / && (profile=="writer" || profile=="filter" || profile=="shadow") { writes++; next }
        /^exit\(0\)/ { exited++; next }
        { print "Unexpected syscall", $0; bad=1 }
        END {
            if (bad || exited != 1) exit 1
            if ((reads>0) != (profile=="reader" || profile=="filter")) exit 1
            if ((writes>0) != (profile=="writer" || profile=="filter" || profile=="shadow")) exit 1
        }
    ' trace
    printf '%b' "$expected" | cmp - actual
}
trace pure ''
trace reader ''
trace writer '42\n'
trace shadow '42\n'
trace filter 'abc\n'

# Read must make progress on a fragment before the next one is supplied.
# Split a UTF-8 scalar across the two reads.
mkfifo fragments
timeout 15 strace -qq -o reads -e trace=read ./filter < fragments >actual &
pid=$!
exec 3>fragments
printf 'a\303' >&3
for ((i=0; i<100; i++)); do
    if grep -q '= 2$' reads 2>/dev/null; then break; fi
    sleep 0.05
done
grep -q '= 2$' reads
printf '\251b' >&3
exec 3>&-
wait "$pid"
printf 'a\303\251b\n' | cmp - actual

# Interrupted calls must retry the same transfer. Eight interruptions
# are recoverable per helper, the ninth must fail without spinning.
printf abc >input
timeout 10 strace -qq -o interruptions -e inject=read:error=EINTR:when=1 \
    -e inject=write:error=EINTR:when=1 ./filter <input >actual
test "$(grep -c 'EINTR' interruptions)" = 2
printf 'abc\n' | cmp - actual
for call in read write; do
    rc=0
    timeout 10 strace -qq -o repeated -e "inject=$call:error=EINTR" ./filter <input >actual || rc=$?
    test "$rc" = 4
    test "$(grep -c 'EINTR' repeated)" = 9
    test ! -s actual
done
rc=0
./filter <&- >actual || rc=$?
test "$rc" = 4
test ! -s actual
rc=0
./writer >/dev/full || rc=$?
test "$rc" = 4
