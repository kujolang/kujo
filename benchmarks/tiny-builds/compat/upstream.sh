#!/bin/bash
# Run as an ordinary user in a disposable Linux container, never on a live system.
set -eu
test "$(id -u)" -ne 0
audit=${AUDIT_DIR:-/audit}
cd "${BUILD_DIR:-/build}"
export LC_ALL=C
package=$1
case "$package" in
  coreutils-9.4) tools=(cat wc); sha=ea613a4cf44612326e917201bbbcdfbd301de21ffc3b59b6e5c07e040b275e52;;
  grep-3.11) tools=(grep); sha=1db2aedde89d0dea42b16d9528f894c8d15dae4e190b59aecc78f5a951276eab;;
  *) exit 2;;
esac
echo "$sha  $audit/$package.tar.xz" | sha256sum -c -
if test "$2" = build; then
  tar -xf "$audit/$package".tar.xz
  cd "$package"
  CFLAGS='-O1 -g0' ./configure --disable-nls >../"$package".configure 2>&1
  make -j2 >../"$package".make 2>&1
  exit
fi
cd "$package"
for name in "${tools[@]}"; do
  if ! test -f "../gnu-$name"; then cp "src/$name" "../gnu-$name"; fi
  case "$2" in
    control) ref="../gnu-$name";;
    kujo) ref="$audit/runner/$name";;
    *) exit 2;;
  esac
  cp "$ref" "src/$name"
  cmp "$ref" "src/$name"
done
# Force complete runs, retaining separate status ledgers. No TESTS overrides.
find . -name '*.trs' -delete
prefix="../$package.$2"
# Bound runaway test data if the candidate rejects very large pattern sets.
if test "$package" = grep-3.11; then ulimit -f 262144; fi
sha256sum "${tools[@]/#/src/}" >"$prefix.hash"
status=0
timeout -k 30 1500 make -j2 -k check >"$prefix.log" 2>&1 || status=$?
sha256sum -c "$prefix.hash"
case "$status" in 0|2) ;; *) exit "$status";; esac
find . -name '*.trs' -exec awk '/^:global-test-result:/{print FILENAME, $2}' {} + | sort >"$prefix.results"
test -s "$prefix.results"
grep -E '^# (TOTAL|PASS|FAIL|SKIP|ERROR|XFAIL|XPASS):' "$prefix.log"
