#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
kujo --version
kujo run --untrusted examples/project_log_analyzer.kujo
kujo run --untrusted examples/project_data_pipeline.kujo
kujo run --untrusted examples/json_schema_validate.kujo
cp examples/stdlib_compression.kujo "$scratch"
(cd "$scratch"; kujo run --untrusted --allow-fs-read --allow-fs-write --allow-clock --allow-fs-delete stdlib_compression.kujo >zip.log
grep -A4 'Extracted 3 files' zip.log
for f in document.txt notes.txt data.json; do test -s "restored/$f"; done)
kujo run --untrusted --allow-fs-read --allow-ai examples/ai_replay_cassette.kujo
sh media/serious-scripting/verify.sh
