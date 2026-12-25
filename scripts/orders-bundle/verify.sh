#!/bin/sh
# Run from any directory, with two independently built bundles.
set -eu
first=$1
second=$2
diff -r "$first" "$second"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -R "$first" "$work/previous"
cp -R "$second" "$work/moved application"
cd "$work"
root="$work/moved application"
tool="$root/orders-report"
printf '{"EUR":200,"USD":500}\n' > expected
check() {
    status=$1
    shift
    actual=0
    "$@" >out 2>err || actual=$?
    if [ "$actual" != "$status" ]; then cat err >&2; exit 1; fi
    if [ "$status" = 0 ]; then
        test ! -s err
        cmp out expected
    else
        test ! -s out && test -s err || exit 1
    fi
}
# Poison ambient search paths and the working directory.
echo 'exit(99)' > cli.kujo
export KUJO_MODULE_PATH="$work" KUJO_BYTECODE_CACHE="$work/cache"
check 0 "$tool" --sample --json
test ! -e cache
cp "$root/orders.csv" "input Δ.csv"
check 0 "$tool" "input Δ.csv" --json
check 2 "$tool" --sample --bad-option
check 4 env -i "$root/kujo" run --vm --isolated-imports --untrusted "$root/report.kujo" -- "$root/orders.csv"
grep -q 'Capability denied' err
rm "$root/orders.csv"
check 5 "$tool" --sample
grep -q 'missing or linked file: orders.csv' err
cp "input Δ.csv" "$root/orders.csv"
echo 'EUR,2,true' >> "$root/orders.csv"
check 5 "$tool" --sample
cp "input Δ.csv" "$root/orders.csv"
echo '# modified' >> "$root/cli.kujo"
check 5 "$tool" --sample
mv previous restored
check 0 "$work/restored/orders-report" --sample --json
echo 'Relocation, permissions, diagnostics, integrity and rollback passed'
