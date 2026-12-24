#!/usr/bin/env bash
# Linux x64 stable archives from https://anoma.ly/release/APP/cli/stable.json
set -euo pipefail
mkdir "${1:?pass a fresh output directory}"
cd "$1"
fetch() {
    local tool=$1 version=$2 digest=$3
    curl -fsSL --retry 3 "https://anoma.ly/release/$tool/files/$digest/$tool-$version-linux-x64.tar.gz" -o "$tool.tgz"
    echo "$digest  $tool.tgz" | sha256sum -c -
    tar xf "$tool.tgz" "$tool"
    "./$tool" --version
}
fetch bdu 0.1.3 f71f66a55a413dc58d6f110ac93d5b9003d0582fa21769a921f28d7a392589b9
fetch bawk 0.1.3 49ce3d651b142fc0a16c5d56e4fbb58f33e96eda275df0b1e77d1195aadc63b9
fetch bjq 0.1.2 8757312032b4f1be78102a0773683cab7369937d70bacd451622c1c1d7fa939e
