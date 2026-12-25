#!/bin/sh
# Run on Linux x86-64 with curl and a free loopback port 8080.
set -eu
binary=${1:?pass the compiled pong ELF path}
tmp=$(mktemp -d)
"$binary" &
pid=$!
cleanup() {
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    rm -rf "$tmp"
}
trap cleanup EXIT
printf pong >"$tmp/expected"
request() {
    curl --noproxy '*' --max-time 3 -sS -o "$tmp/body" -w '%{http_code}' "http://127.0.0.1:8080$1"
}
sleep 0.1
kill -0 "$pid"
for path in / /missing /; do
    status=$(request "$path")
    if [ "$path" = / ]; then
        test "$status" = 200
        cmp "$tmp/body" "$tmp/expected"
    else
        test "$status" = 404
    fi
done
kill -0 "$pid"
wc -c <"$binary"
