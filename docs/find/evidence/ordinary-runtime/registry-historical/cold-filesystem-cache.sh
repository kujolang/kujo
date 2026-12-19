#!/bin/sh
set -eu
sync
printf '3\n' | sudo -n tee /proc/sys/vm/drop_caches >/dev/null
