#!/bin/bash
# Run only in a disposable Linux guest, in the directory containing the seven ELFs.
set -euo pipefail
test "$(id -u)" != 0
export LC_ALL=C RUN_EXPENSIVE_TESTS=yes RUN_VERY_EXPENSIVE_TESTS=yes
root=$PWD
mkdir -p ledger
runtest --version
for spec in coreutils-9.4 diffutils-3.10 findutils-4.9.0;do
  archive=$spec.tar.xz
  test -f "$archive" || curl -fsSL --retry 3 "https://mirrors.kernel.org/gnu/${spec%-*}/$archive" -o "$archive"
done
sha256sum -c <<'SUM'
ea613a4cf44612326e917201bbbcdfbd301de21ffc3b59b6e5c07e040b275e52  coreutils-9.4.tar.xz
90e5e93cc724e4ebe12ede80df1634063c7a855692685919bfe60b556c9bd09e  diffutils-3.10.tar.xz
a2bfb8c09d436770edc59f50fa483e785b161a3b7b9d547573cb08065fd462fe  findutils-4.9.0.tar.xz
SUM
for spec in coreutils-9.4 diffutils-3.10 findutils-4.9.0;do
  if ! test -f "$spec/Makefile";then
    tar -xf "$spec.tar.xz"
    (cd "$spec"; CFLAGS='-O1 -g0' ./configure --disable-nls >../ledger/$spec.configure 2>&1)
  fi
  (cd "$spec";make -j2 >../ledger/$spec.build 2>&1)
done
# One substitution at a time. GNU helper commands stay in place.
run_tool() (
  tool=$1
  case "$tool" in
    find|xargs) dir=findutils-4.9.0; bin=$tool/$tool;;
    diff) dir=diffutils-3.10; bin=src/diff;;
    *) dir=coreutils-9.4; bin=src/$tool;;
  esac
  cd "$dir"
  configured=$(sed -n 's/^abs_top_builddir = //p' Makefile)
  test "$configured" -ef .
  test ! -e "$bin.stock"
  cp "$bin" "$bin.stock"
  trap 'cp "$bin.stock" "$bin"; unlink "$bin.stock"' EXIT
  for mode in control kujo;do
    dest="$root/ledger/$mode-$tool"
    mkdir -p "$dest"
    if test "$mode" = kujo;then cp "$root/$tool" "$bin";cmp "$root/$tool" "$bin";fi
    sha256sum "$bin" >"$dest/sha"
    "$bin" --version | head -1 >"$dest/version"
    if test "$mode" = kujo;then grep -q 'Kujo Tiny Builds' "$dest/version";fi
    (
      if test "$tool" = diff;then
        cd tests
        files=$(sed -n '/^TESTS = /,/^$/p' Makefile | tail -n+2 | tr -d '\\' | xargs)
        files=$(printf '%s\n' $files |grep -vxE 'cmp|diff3'|xargs)
      else
        files=$(find tests/"$tool" -type f \( -name '*.sh' -o -name '*.pl' \) | sort |xargs)
      fi
      test -n "$files"
      echo "$files" >"$dest/manifest"
      # Preserve automake's test environment and Perl helpers.
      make -j2 check-TESTS TESTS="$files" VERBOSE=no \
        'LOG_COMPILER=timeout -k 5 120 $(SHELL)' \
        'SH_LOG_COMPILER=timeout -k 5 120 $(SHELL)' \
        'PL_LOG_COMPILER=timeout -k 5 300 $(TESTSUITE_PERL) $(TESTSUITE_PERL_OPTIONS)' \
        >"$dest/suite.out" 2>&1 || echo "$?" >"$dest/make.status"
      for f in $files;do
        base=${f%.*}
        if test -f "$f.trs"; then base=$f;fi
        status=ERROR
        if test -f "$base.trs";then
          status=$(awk '/^:global-test-result:/{print $2;exit}' "$base.trs")
          cp "$base.log" "$dest/$(basename "$base").log"
          if grep -q 'exit status: 124' "$base.log";then status=TIMEOUT;fi
        fi
        echo "GNU $mode $tool $f ${status:-ERROR}"
      done
    )
    if [[ $tool = find || $tool = xargs ]];then
      (
        cd "$tool/testsuite"
        if test -f "$tool.sum";then unlink "$tool.sum";fi
        timeout -k 5 900 make check-DEJAGNU >"$dest/deja.out" 2>&1 || echo "$?" >"$dest/deja.status"
        if test -s "$tool.sum";then
          cp "$tool.sum" "$tool.log" "$dest/"
          awk -v prefix="GNU $mode $tool" '/^(XPASS|XFAIL|FAIL|PASS|UNRESOLVED|UNSUPPORTED|UNTESTED|ERROR): /{result=$1;sub(/:$/,"",result);$1="";gsub(/[[:space:]]+/,"_");print prefix,"dejagnu"$0,result}' "$tool.sum"
        else echo "GNU $mode $tool dejagnu ERROR"; fi
      )
    fi
    sha256sum -c "$dest/sha"
  done
)
for t in cut tr tail du diff find xargs;do run_tool "$t";done
