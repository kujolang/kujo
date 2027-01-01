#!/bin/bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
: "${BLOODSHOT:?Set BLOODSHOT to a dedicated, prepared Bloodshot checkout}"
cp "$here/kujo112.blood" "$BLOODSHOT/src/examples/flagship/"
cd "$BLOODSHOT"
./scripts/bloodshot verify kujo112
./scripts/bloodshot render kujo112 target/kujo112.mp4 --no-audio
cp target/kujo112.mp4 "$here/plates.mp4"
ffmpeg -v error -y -i target/kujo112.wav "$here/Trace.flac"
touch "$here/plates.mp4"
