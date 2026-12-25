#!/bin/bash
# Disposable Ubuntu runner only. Preserve modern collation, use the last
# single-byte Swedish grouping convention required by GNU's test.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
curl --retry 3 -fsSL https://raw.githubusercontent.com/bminor/glibc/glibc-2.26/localedata/locales/sv_SE -o sv_SE
echo '0ebd701e71f30a6a00027aff2e9a888737c92ce013311924ba212d463e696822  sv_SE' | sha256sum -c -
mkdir historical
awk '/^LC_NUMERIC$/{copy=1}copy{print}/^END LC_NUMERIC$/{copy=0}' sv_SE >numbers
awk '/^LC_NUMERIC$/{skip=1;while ((getline line < "numbers") > 0) print line} !skip{print} /^END LC_NUMERIC$/{skip=0}' /usr/share/i18n/locales/sv_SE >swedish
localedef --no-archive -i "$PWD/swedish" -f UTF-8 "$PWD/historical/sv_SE"
sudo test ! -e /usr/lib/locale/sv_SE
sudo cp -a historical/sv_SE /usr/lib/locale/sv_SE
test "$(LC_ALL=sv_SE locale thousands_sep)" = ' '
