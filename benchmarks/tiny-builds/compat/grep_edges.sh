#!/usr/bin/env bash
# Run on a Linux filesystem supporting sparse files, with generated locales.
set -eu
candidate=$(realpath "$1/grep")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
check() {
  local code=0 expected=0
  /usr/bin/grep "$@" >reference || expected=$?
  timeout 15 "$candidate" "$@" >actual || code=$?
  test "$expected" -lt 2 && test "$code" = "$expected" || exit 1
  cmp reference actual
}
export LC_ALL=C
truncate -s 8G hole
printf 'x\n' >>hole
(ulimit -v 10240; check --binary-file=without-match x hole)
seq -f 'token%06g' 40000 >patterns
printf 'wild.card\n' >>patterns
check -v -f patterns patterns
printf 'prefix token000201\nwildXcard\nabsent\n' >input
check -f patterns input
check -F -x -f patterns input
printf '\203A\n\203AA\n\301\301AA\n' >sjis
printf '\2010\2077\n\2010\20777\n' >gb
printf '\210m\n\210mm\n' >big
for loc in ja_JP.SJIS zh_CN.gb18030 zh_HK.big5hkscs; do
  test "$(LC_ALL=$loc locale charmap)" != ANSI_X3.4-1968
done
LC_ALL=ja_JP.SJIS check -F A sjis
LC_ALL=ja_JP.SJIS check -E '^$|A' sjis
LC_ALL=zh_CN.gb18030 check -E '.{0,1}7' gb
LC_ALL=zh_HK.big5hkscs check '.*m' big
