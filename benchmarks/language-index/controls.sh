#!/bin/sh
# Frozen correctness controls for source CLI runs. Pass an absolute binary path.
set -eu
program=$1
lab=$(mktemp -d)
trap 'rm -rf "$lab"' EXIT
cd "$lab"
mkdir -m 700 cache
: >empty.kujo
: >empty.expected
printf 'print("hello")\n' >hello.kujo
printf 'hello\n' >hello.expected
cat >json.kujo <<'EOF'
print(parse_json("{\"x\":42}")["x"])
EOF
printf '42\n' >json.expected
printf 'print(read_file("absent.txt"))\n' >deny.kujo
cat >deny.expected <<'EOF'
[KUJOVM001] [vm] Runtime Error: Capability denied: filesystem-read required for read_file; rerun with --allow-fs-read
  --> 0:0
   = help: Rerun with the required --allow-* flag, or remove the host-effect operation.

EOF
for n in $(seq 1 24); do
    printf 'export func f%s() { return %s }\n' "$n" "$n" >"m$n.kujo"
    printf 'from m%s import f%s\nprint(f%s())\n' "$n" "$n" "$n" >>imports.kujo
    printf '%s\n' "$n" >>imports.expected
done
for mode in disabled fill warm; do
    if test "$mode" = disabled; then unset KUJO_BYTECODE_CACHE; else export KUJO_BYTECODE_CACHE=$PWD/cache; fi
    for name in empty hello json imports; do
        "$program" run "$name.kujo" >actual 2>diagnostics
        cmp "$name.expected" actual
        test ! -s diagnostics
    done
    status=0
    "$program" run --untrusted deny.kujo >actual 2>diagnostics || status=$?
    test "$status" = 4
    test ! -s actual
    cmp deny.expected diagnostics
    echo "$mode controls passed"
done
if test -n "${2:-}"; then
    unset KUJO_BYTECODE_CACHE
    for name in empty hello json imports deny; do
        "$program" build-bytecode "$name.kujo" -o "$name.kujobc"
    done
    mkdir deploy
    mv ./*.kujobc deploy/
    for name in empty hello json imports; do
        "$2" "deploy/$name.kujobc" >actual 2>diagnostics
        cmp "$name.expected" actual
        test ! -s diagnostics
    done
    status=0
    "$2" --untrusted deploy/deny.kujobc >actual 2>diagnostics || status=$?
    test "$status" = 4
    test ! -s actual
    cmp deny.expected diagnostics
    echo "artifact controls passed"
fi
