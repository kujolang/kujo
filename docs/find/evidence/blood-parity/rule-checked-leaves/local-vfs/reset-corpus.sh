#!/bin/sh
set -eu
trial=$1
case "$trial" in /dev/shm/kujo-find-corpus-vfs.*) ;; *) exit 2 ;; esac
target=$trial/corpus
loop=$(cat "$trial/loop-device")
test "$(findmnt -n -M "$target" -o SOURCE)" = "$loop"
sudo -n umount "$target"
sudo -n mount -o ro,nosuid,nodev,noatime "$loop" "$target"
