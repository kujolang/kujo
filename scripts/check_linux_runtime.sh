#!/usr/bin/env bash
# Exercise the downloaded package in disposable containers as an unprivileged user.
set -euo pipefail
bin=$(realpath "$1")
policy=$(mktemp)
trap 'unlink "$policy"' EXIT
echo '{"defaultAction":"SCMP_ACT_ALLOW","syscalls":[{"names":["memfd_create"],"action":"SCMP_ACT_ERRNO","errnoRet":1}]}' >"$policy"

for mode in memory disk; do
  opts=()
  if [[ $mode == disk ]]; then opts+=(--security-opt "seccomp=$policy"); fi
  docker run --rm --network none -i "${opts[@]}" -v "$bin:/kujo:ro" ubuntu:22.04 bash -eus -- "$mode" <<'CHECK'
echo "Testing $1 image without procfs"
mkdir -p /host/{lib,lib64,tmp,dev,bin}
cp -a /lib/x86_64-linux-gnu /host/lib/
cp -L /lib64/ld-linux-x86-64.so.2 /host/lib64/
cp /kujo /host/bin/kujo
ln -s bin/kujo /host/cli
echo 'print("restricted host")' >/host/hello.kujo
chmod 1777 /host/tmp
test ! -e /host/proc
run() { chroot --userspec=65534:65534 /host ./cli "$@"; }
test "$(run run /hello.kujo)" = 'restricted host'
test "$(printf '{"ok":true}\n' | run jq '.ok')" = 'true'
for tool in du awk jq find grep; do run "$tool" --help >/dev/null; done
test -z "$(ls -A /host/tmp)"
chmod 0777 /host/tmp
if [[ $1 == memory ]]; then
  test "$(run run /hello.kujo)" = 'restricted host'
else
  status=0
  run run /hello.kujo 2>error || status=$?
  test "$status" = 6
  grep -F 'untrusted /tmp' error
fi
test -z "$(ls -A /host/tmp)"
CHECK
done
