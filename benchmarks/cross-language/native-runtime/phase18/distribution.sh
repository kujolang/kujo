#!/usr/bin/env bash
# Exercise only our freshly built, unpublished trial. Never accept an archive
# path from outside the build, and never download a platform binary.
set -euo pipefail
bin=$1
out=$2
mkdir "$out"
mkdir "$out/packed" "$out/installed"
exe=kujo
if [[ ${RUNNER_OS:-} == Windows ]]; then exe=kujo.exe; fi
cp "$bin" "$out/packed/$exe"
if [[ "$exe" == kujo.exe ]]; then
  export TRIAL_DIR="$out"
  pwsh -NoProfile -Command '$ErrorActionPreference="Stop"; Compress-Archive -LiteralPath "$env:TRIAL_DIR/packed/kujo.exe" -DestinationPath "$env:TRIAL_DIR/trial.zip"; Expand-Archive -LiteralPath "$env:TRIAL_DIR/trial.zip" -DestinationPath "$env:TRIAL_DIR/installed"'
else
  tar -czf "$out/trial.tar.gz" -C "$out/packed" "$exe"
  tar -xzf "$out/trial.tar.gz" -C "$out/installed"
fi
cmp "$bin" "$out/installed/$exe"
node benchmarks/cross-language/native-runtime/phase18/distribution.cjs "$bin" "$out/installed/$exe" target/packages/install >target/results/distribution.json
