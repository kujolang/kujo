#!/bin/bash
# Run from the ELF directory as an ordinary user in a disposable Linux VM.
set -euo pipefail
export LC_ALL=C
test "$(id -u)" != 0
root=$PWD
for spec in coreutils-9.4 diffutils-3.10 findutils-4.9.0;do
  archive=$spec.tar.xz
  test -f "$archive" || curl -fsSL --retry 3 "https://mirrors.kernel.org/gnu/${spec%-*}/$archive" -o "$archive"
done
sha256sum -c <<'SUM'
ea613a4cf44612326e917201bbbcdfbd301de21ffc3b59b6e5c07e040b275e52  coreutils-9.4.tar.xz
90e5e93cc724e4ebe12ede80df1634063c7a855692685919bfe60b556c9bd09e  diffutils-3.10.tar.xz
a2bfb8c09d436770edc59f50fa483e785b161a3b7b9d547573cb08065fd462fe  findutils-4.9.0.tar.xz
SUM
tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
for f in coreutils-9.4 diffutils-3.10 findutils-4.9.0;do tar -C "$tmp" -xf "$f.tar.xz";done
core=$tmp/coreutils-9.4
if test -x "$root/coreutils-9.4/src/getlimits"; then
  cp "$root/coreutils-9.4/src/getlimits" "$core/src/"
else
  (cd "$core"; ./configure --disable-nls >"$root/config.out" 2>&1; make -j2 >"$root/build.out" 2>&1)
fi
export built_programs="cut tr tail du find xargs diff" VERBOSE=yes AWK=awk SHELL=/bin/bash
failed=0
for mode in control kujo;do
  for item in cut/cut-huge-range.sh tr/tr-case-class.sh tail/tail-c.sh tail/start-middle.sh du/apparent.sh du/max-depth.sh du/two-args.sh diff/binary diff/brief-vs-stat-zero-kernel-lies find/name-lbracket-literal.sh xargs/verbose-quote.sh;do
    t=${item%/*}
    case "$t" in
      diff) dir=$tmp/diffutils-3.10/tests; dest=../src; script=${item#*/};;
      find|xargs) dir=$tmp/findutils-4.9.0;dest=$t;script=tests/$item;;
      *) dir=$core;dest=src;script=tests/$item;;
    esac
    bin="$root/$t"
    if test "$mode" = control;then bin="${GNU_BIN:-/usr/bin}/$t";fi
    cp "$bin" "$dir/$dest/$t"
    cmp "$bin" "$dir/$dest/$t"
    log="$root/$mode-${item#*/}.log"
    run_case() {
      (cd "$dir";export srcdir=$PWD;export PATH="$dir/$dest:$PATH";test "$(command -v "$t")" = "$dir/$dest/$t" || exit 99
       timeout 90 bash -x "$script") >"$log" 2>&1
    }
    rc=0
    run_case || rc=$?
    if [[ $rc = 77 && $t = cut ]] && grep -q 'shell lacks ulimit support' "$log";then
      echo "PROBE $mode $item stock SKIP"
      cp "$core/init.cfg" "$tmp/original.cfg"
      sed -i 's/-1000 1000 ); do/-1000 1000 ) 768 512 384 256 192 128 64 32; do/' "$core/init.cfg"
      rc=0
      run_case || rc=$?
      cp "$tmp/original.cfg" "$core/init.cfg"
    fi
    # Newer kernels give /proc/cmdline a real size. Retain the raw skip,
    # then supply another stable text file with the required zero stat size.
    if [[ $rc = 77 && $item = diff/brief-vs-stat-zero-kernel-lies ]] && grep -q '/proc/cmdline has nonzero size' "$log";then
      echo "PROBE $mode $item stock SKIP /proc/cmdline nonzero"
      cp "$log" "$log.stock"
      test "$(stat -c %s /proc/version)" = 0
      sed 's|^boot=/proc/cmdline$|boot=/proc/version|' "$dir/$script" >"$dir/zero-stat"
      script=zero-stat
      rc=0
      run_case || rc=$?
    fi
    if [[ $mode = kujo && $t != diff && $rc = 0 ]];then
      grep -q "^$t (Kujo Tiny Builds)" "$log" || rc=99
    fi
    echo "SCRIPT $mode $item $rc"
    if [[ $rc != 0 ]];then tail -20 "$log";failed=1;fi
  done
done
exit "$failed"
