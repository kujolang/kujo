#!/usr/bin/env bash
# Only run on a fresh disposable hosted Linux guest. No inherited credentials.
set -euo pipefail
test "${GITHUB_ACTIONS:-}" = true
test "$(id -u)" != 0
pkg=$1
out=$RUNNER_TEMP/evidence
mkdir -p "$out"
case "$pkg" in
  coreutils-9.4) tools=(cat wc); sha=ea613a4cf44612326e917201bbbcdfbd301de21ffc3b59b6e5c07e040b275e52;;
  grep-3.11) tools=(grep); sha=1db2aedde89d0dea42b16d9528f894c8d15dae4e190b59aecc78f5a951276eab;;
  *) exit 2;;
esac
dir=$(dirname "$(realpath "$0")")
jq -r --arg pkg "$pkg" '.[]|select(.name==$pkg)|.tests|to_entries[]|select(.value[1]=="SKIP")|.key' "$dir/verification/suites.json" >"$out/skipped"
bin=$RUNNER_TEMP/original/target/new
jq -r --arg pkg "$pkg" '.[]|select(.name==$pkg)|.hashes|to_entries[]|.value+"  "+.key' "$dir/verification/suites.json" >"$out/candidate.hash"
(cd "$bin"; sha256sum -c "$out/candidate.hash"; chmod +x "${tools[@]}")
cd "$RUNNER_TEMP"
for site in https://ftp.gnu.org/gnu https://mirrors.kernel.org/gnu https://ftpmirror.gnu.org; do
  curl -fsSL --max-time 40 "$site/${pkg%-*}/$pkg.tar.xz" -o source.tar.xz && break
done
echo "$sha  source.tar.xz" | sha256sum -c -
sudo apt-get update -qq
sudo apt-get install -y --no-install-recommends acl attr cvs valgrind gdb libcap-dev libacl1-dev libattr1-dev libpcre2-dev gettext gawk libgmp-dev locales
for pair in fr_FR:ISO-8859-1 fr_FR:UTF-8 en_US:UTF-8 tr_TR:UTF-8 ja_JP:EUC-JP ja_JP:SHIFT_JIS zh_CN:GB18030 ru_RU:KOI8-R cs_CZ:UTF-8; do
  lang=${pair%:*}
  code=${pair#*:}
  name=$lang.$code
  case $code in ISO-8859-1) name=$lang;; SHIFT_JIS) name=ja_JP.SJIS;; esac
  sudo localedef --no-warnings=ascii -i "$lang" -f "$code" "$name"
done
locale -a >"$out/locales"
# Keep device tests off the runner's backing device.
mkdir /tmp/tiny-coverage
truncate -s 12G volume
mkfs.ext4 -q volume
sudo mount -o loop volume /tmp/tiny-coverage
sudo chown "$(id -u)" /tmp/tiny-coverage
tar xf source.tar.xz -C /tmp/tiny-coverage
cd /tmp/tiny-coverage/"$pkg"
export LC_ALL=C
flags=(--disable-nls)
if [[ $pkg = core* ]]; then flags+=(--enable-install-program=arch); fi
CFLAGS='-O2 -g0' ./configure "${flags[@]}" >"$out/configure.log" 2>&1 || { tail "$out/configure.log"; exit 1; }
make -j4 >"$out/build.log" 2>&1 || { tail "$out/build.log"; exit 1; }
make -j4 check TESTS= >"$out/helpers.log" 2>&1 || { tail "$out/helpers.log"; exit 1; }
sha256sum "${tools[@]/#/src/}" >"$out/control.hash"
# Automake removes script suffixes from .trs paths for package tests only.
sed -n "/^all_root_tests =/,/^$/p" Makefile >root-list
while read -r name; do
  case $name in
    tests/factor/*) echo "$name" >>"$out/deferred"; continue;;
    gnulib-tests/*) echo "${name#*/}" >>"$out/library"; continue;;
  esac
  file=$name
  for ext in sh pl xpl; do if test -f "$name.$ext"; then file=$name.$ext; break; fi; done
  if [[ $pkg = grep* ]]; then group=search; file=${file#*/}
  elif grep -q '^require_root_' "$file" || grep -Fq "$file" root-list; then group=privileged
  else group=ordinary; fi
  echo "$file" >>"$out/$group"
done <"$out/skipped"
for mode in control kujo; do
  if test "$mode" = kujo; then
    for x in "${tools[@]}"; do cp "$bin/$x" "src/$x"; done
  fi
  for group in library ordinary search privileged; do
    test -s "$out/$group" || continue
    sub=.
    prefix=()
    case $group in
      library) sub=gnulib-tests;;
      search) sub=tests;;
      privileged) prefix=(sudo unshare --mount --propagation private);;
    esac
    log=$out/$mode.$group
    tests=$(paste -sd' ' "$out/$group")
    echo "$mode $group $tests"
    # Pseudo-terminal enables tty/stty checks. Retain failures, skips and deadlines.
    export RUN_EXPENSIVE_TESTS=yes RUN_VERY_EXPENSIVE_TESTS=yes
    cmd=(make -j2 -C "$sub" -k check-TESTS "TESTS=$tests")
    printf -v command '%q ' "${cmd[@]}"
    status=0
    timeout -k 15 480 "${prefix[@]}" env SHELL=/bin/bash script -qec "$command" /dev/null >"$log.log" 2>&1 || status=$?
    echo "$status" >"$log.status"
    tr -d '\r' <"$log.log" | grep -E '^(FAIL|PASS|ERROR|SKIP|XPASS|XFAIL): ' | head -150 || true
    for t in $tests; do
      key=$t
      if [[ $sub = . ]]; then key=${t%.*}; fi
      result="$sub/$key.trs"
      if test -f "$result"; then
        echo "${sub#./}/$key $(awk '/^:global-test-result:/{print $2}' "$result")" >>"$out/$mode.results"
        sudo rm -- "$result"
      fi
    done
    if [[ $status = 124 || $status = 137 ]]; then exit 1; fi
  done
  if test "$mode" = kujo; then (cd src; sha256sum -c "$out/candidate.hash"); else sha256sum -c "$out/control.hash"; fi
done
