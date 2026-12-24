#!/bin/sh
# Keep instrumentation out of timed trials. Requires Valgrind and unstripped binaries.
set -eu
bin=$1
cd "$2"
profile() {
    name=$1
    shift
    valgrind --tool=massif --time-unit=B --detailed-freq=1 --max-snapshots=32 \
        --massif-out-file=alloc.out "$@" > /dev/null
    ms_print --threshold=2 alloc.out > "$name-alloc.txt"
    valgrind --tool=callgrind --callgrind-out-file=instructions.out "$@" > /dev/null
    callgrind_annotate --auto=no --inclusive=yes --threshold=98 instructions.out > "$name-calls.txt"
}
profile source "$bin/kujo" run one.kujo
profile run "$bin/kujo-run" one.kujo
profile data "$bin/kujo-data" run one.kujo
profile artifact "$bin/kujo-bytecode" one.kujobc
profile light "$bin/kujo-light" run-bytecode one.kujobc
profile imports "$bin/kujo-bytecode" imports.kujobc
