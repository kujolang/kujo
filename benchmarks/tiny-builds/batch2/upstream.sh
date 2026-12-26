#!/bin/bash
# Run as a non-root user in a disposable Linux guest, from the directory of ELFs.
set -euo pipefail
export LC_ALL=C RUN_EXPENSIVE_TESTS=yes RUN_VERY_EXPENSIVE_TESTS=yes
valgrind --quiet --error-exitcode=3 /bin/true
test "$(LC_ALL=sv_SE locale thousands_sep)" = ' '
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
# Perl dispatch uses the absolute configured path, even in a copied tree.
configured=$(sed -n 's/^abs_top_builddir = //p' Makefile)
test "$configured" -ef . || { echo "Reconfigure in this directory before testing" >&2; exit 1; }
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
  run_case() {
    local limit=120 code=0 log="../$mode-$(basename "$testfile")"
    case "$testfile" in
      *compress-hang*) limit=1800 ;;
      *stale-thread-mem*) limit=1200 ;;
      *benchmark-random*) limit=600 ;;
    esac
    rm -f "${testfile%.*}.trs" "$testfile.trs"
    (ulimit -f 131072; timeout -k 2 "$limit" make check-TESTS TESTS="$testfile") >"$log.out" 2>&1 || code=$?
    result=ERROR
    if [[ $code = 124 || $code = 137 ]];then result=TIMEOUT
    elif [[ -f "${testfile%.*}.trs" ]];then
      result=$(awk '/^:global-test-result:/{print $2}' "${testfile%.*}.trs")
    elif [[ -f "$testfile.trs" ]];then
      result=$(awk '/^:global-test-result:/{print $2}' "$testfile.trs")
    fi
    if [[ $code != 0 && $result == PASS ]]; then result=ERROR; fi
  }
  for testfile in $cases;do
    run_case
    # Tiny static programs can run below the helper's 1000 KiB floor.
    # Preserve the stock result and only extend the probe for that skip.
    if [[ "$testfile" = tests/head/head-c.sh && $result = SKIP ]] &&
       grep -q 'shell lacks ulimit support' tests/head/head-c.log; then
      echo "PROBE $mode $testfile SKIP (stock), retry below 1000 KiB" >&2
      cp tests/head/head-c.log "../$mode-stock.log"
      cp init.cfg ../stock.cfg
      trap 'cp ../stock.cfg init.cfg' EXIT
      sed -i 's/-1000 1000 ); do/-1000 1000 ) 768 512 384 256 192 128 64 32 16 8 4; do/' init.cfg
      run_case
      cp ../stock.cfg init.cfg
      trap - EXIT
    fi
    if [[ "$testfile" = tests/head/head-elide-tail.pl && "$mode" = kujo ]]; then
      grep -q '^head (Kujo Tiny Builds)' tests/head/head-elide-tail.log || result=ERROR
    fi
    echo "$mode $testfile $result"
    if [[ "$result" != PASS ]]; then tail -20 "${testfile%.*}.log" >&2 || true; fi
  done | tee "../$mode.results"
  sha256sum -c "../$mode.sha"
done
for results in ../control.results ../kujo.results; do
  test "$(wc -l < "$results")" -eq 35
  test "$(grep -c ' PASS$' "$results")" -eq 35
done
