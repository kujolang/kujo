#!/bin/sh
# Exercise runtime-dependent behavior on Linux x86-64 using the two
# independent programs built in the benchmark README.
set -eu
input=${1:?pass the compiled input program}
routes=${2:?pass the compiled routes program}
test "$(printf 'café' | "$input")" = 26
test "$(printf 'abc' | "$input")" = 10
test "$(printf 'skip' | "$input")" = skipped
if printf '\377' | "$input"; then
    exit 1
else
    test "$?" = 4
fi

"$routes" &
pid=$!
cleanup() {
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
}
trap cleanup EXIT
sleep 0.1
kill -0 "$pid"
check_route() {
    result=$(curl --noproxy '*' --max-time 3 -sS -w ' %{http_code}' "http://127.0.0.1:18089$1")
    test "$result" = "$2"
}
check_route /one 'first 200'
check_route '/two?q=x' 'GET 200'
check_route /missing '/missing 404'
check_route /unregistered ' 404'
kill -0 "$pid"
