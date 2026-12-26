#!/bin/bash
# Disposable Ubuntu runner. Only package installation and locale setup need root.
set -euo pipefail
pkg=$1
mode=$2
here=$(cd "$(dirname "$0")" && pwd)
export AUDIT_DIR="$RUNNER_TEMP/audit" BUILD_DIR="$RUNNER_TEMP/build"
mkdir -p "$BUILD_DIR" "$AUDIT_DIR"
cd "$BUILD_DIR"
if [[ $mode == control ]]; then
  sudo apt-get update -qq
  sudo apt-get install -y -qq libpcre2-dev libgmp-dev locales perl gawk xz-utils gettext time acl attr libacl1-dev libattr1-dev strace
  for locale in de_DE en_US fr_FR ja_JP tr_TR; do
    sudo localedef -i "$locale" -f UTF-8 "$locale.UTF-8"
  done
  sudo localedef --no-warnings=ascii -i ja_JP -f SHIFT_JIS ja_JP.SJIS
  sudo localedef -i ja_JP -f EUC-JP ja_JP.eucJP
  sudo localedef -i zh_CN -f GB18030 zh_CN.gb18030
  sudo localedef -i zh_HK -f BIG5-HKSCS zh_HK.big5hkscs
  sudo localedef -i fr_FR -f ISO-8859-1 fr_FR
  for base in ftp.gnu.org/gnu mirrors.kernel.org/gnu ftpmirror.gnu.org; do
    curl --retry 2 -fsSL "https://$base/${pkg%-*}/$pkg.tar.xz" -o "$AUDIT_DIR/$pkg.tar.xz" && break
  done
  bash "$here/upstream.sh" "$pkg" build
fi
bash "$here/upstream.sh" "$pkg" "$mode"
if [[ $pkg == grep-3.11 ]]; then
  LC_ALL=C RUN_EXPENSIVE_TESTS=yes RUN_VERY_EXPENSIVE_TESTS=yes timeout 240 make -C "$pkg/tests" check-TESTS \
    TESTS='big-hole sjis-mb false-match-mb-non-utf8 many-regex-performance' >"$mode.final" 2>&1
fi
