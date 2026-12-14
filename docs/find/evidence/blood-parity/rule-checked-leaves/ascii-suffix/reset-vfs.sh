#!/usr/bin/env bash
set -euo pipefail
[[ $1 =~ ^/dev/loop[0-9]+$ && $2 == /dev/shm/kujo-find-ascii-vfs.*/corpus ]]
sudo -n umount "$2"
sudo -n mount -o ro "$1" "$2"
