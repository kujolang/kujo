#!/bin/bash
# Caller supplies the two isolated interpreters and four optional virtual environments.
set -euo pipefail
cd "$(dirname "$0")"
export PYTHON=${MODERN:?absolute CPython executable}
dest=${DEST:-output/release}
measure() {
  local reference=()
  if [ -n "${REFERENCE:-}" ]; then reference=(--runtime-reference "$REFERENCE"); fi
  ./suite run ${reference[@]+"${reference[@]}"} --out "$dest/$1" --resume "${@:2}"
}
case ${1:-baseline} in
baseline)
  measure primary
  measure parallel --apps 01,04,07,10 --clients 4
  measure scale --apps 01,05,06,09 --tier 1
  measure batches --apps 02,08 --tier 1 --rounds 3
  measure agent --apps 06 --n 100
  ;;
profiles)
  for test in 01:read 01:write 01:pagination 01:aggregation 02:memory 03:rescan 05:dim384 05:dim768 05:dim1536 08:none 08:sparse 08:dense; do
    measure profiles --apps "${test%:*}" --profile "${test#*:}"
  done;;
ecosystem)
  for i in 01 02 04 05; do
    c=1
    if [ "$i" = 04 ];then c=4;fi
    PYTHON="${PACKAGES:?venv prefix}$i/bin/python" measure packages --apps "$i" --clients "$c" --track B
  done;;
historical)
  PYTHON=${HISTORICAL:?absolute CPython executable} measure historical;;
soak)
  measure endurance --apps 10 --clients 4 --rounds 1 --warmups 0 --seconds "${SECONDS_PER_SERVER:-300}";;
*) exit 2;;
esac
