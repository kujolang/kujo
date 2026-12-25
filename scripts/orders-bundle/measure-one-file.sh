#!/bin/sh
# Experimental POSIX self-extractor. Input and output must be trusted.
set -eu
test "$#" = 2 && test -d "$1" && test ! -e "$2"
test -x "$1/orders-report"
set -C
archive=$(mktemp)
trap 'rm -f "$archive"' EXIT
tar -C "$1" -czf "$archive" .
cat > "$2" <<'HEADER'
#!/bin/sh
set -eu
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tail -n +8 "$0" | tar -xzf - -C "$work"
"$work/orders-report" "$@"
exit 0
HEADER
cat "$archive" >> "$2"
chmod +x "$2"
