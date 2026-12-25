#!/bin/bash
# Run as a non-root user in a disposable Linux guest, from the directory of ELFs.
set -euo pipefail
export LC_ALL=C
test "$(id -u)" != 0
root=$PWD
mkdir -p upstream
cd upstream
if ! test -f source.tar.xz; then
  curl --retry 2 -fsSL https://mirrors.kernel.org/gnu/coreutils/coreutils-9.4.tar.xz -o source.tar.xz
fi
echo 'ea613a4cf44612326e917201bbbcdfbd301de21ffc3b59b6e5c07e040b275e52  source.tar.xz'|sha256sum -c -
if ! test -f coreutils-9.4/src/sort; then
  tar -xf source.tar.xz
  (cd coreutils-9.4 && CFLAGS='-O1 -g0' ./configure --disable-nls >../config.out 2>&1 && make -j2 >../make.out 2>&1)
fi
cd coreutils-9.4
tools=(echo yes head sort uniq base64)
for t in "${tools[@]}"; do
  if ! test -f "../gnu-$t"; then cp "src/$t" "../gnu-$t"; fi
done
# Restrict the suite to the six relevant families. hexdump is util-linux.
cases=$(find tests/head tests/sort tests/uniq -type f \( -name '*.sh' -o -name '*.pl' \) | sort)
cases="$cases tests/misc/yes.sh tests/misc/echo.sh tests/misc/base64.pl"
for mode in control kujo; do
  for t in "${tools[@]}"; do
    bin="../gnu-$t"
    if test "$mode" = kujo; then bin="$root/$t"; fi
    cp "$bin" "src/$t"
    cmp "$bin" "src/$t"
  done
  sha256sum "${tools[@]/#/src/}" >"../$mode.sha"
  find tests -name '*.trs' -delete
  # Keep each script bounded, record failures, skips and timeouts distinctly.
  for testfile in $cases;do
    code=0
    (ulimit -f 65536; timeout -k 2 45 make check-TESTS TESTS="$testfile") >"../$mode-$(basename "$testfile").out" 2>&1 || code=$?
    result=ERROR
    if [[ $code = 124 || $code = 137 ]];then result=TIMEOUT
    elif [[ -f "${testfile%.*}.trs" ]];then
      result=$(awk '/^:global-test-result:/{print $2}' "${testfile%.*}.trs")
    elif [[ -f "$testfile.trs" ]];then
      result=$(awk '/^:global-test-result:/{print $2}' "$testfile.trs")
    fi
    echo "$mode $testfile $result"
  done | tee "../$mode.results"
  sha256sum -c "../$mode.sha"
done
# A pass cannot be inferred from an incomplete, skipped or failing run.
for results in ../control.results ../kujo.results; do
  test "$(wc -l < "$results")" -eq 35
  test "$(grep -c ' PASS$' "$results")" -ge 27
  if grep -Ev ' (PASS|SKIP)$' "$results"; then
    echo "::error::Upstream regression in $results"
    exit 1
  fi
done
