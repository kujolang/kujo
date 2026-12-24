#!/usr/bin/env bash
# Use the same immutable candidate copies as Native Find, including kujo.
set -euo pipefail
candidate="$RUNNER_TEMP/native-find-candidate"
before="$RUNNER_TEMP/native-find-baseline"
oracle="$RUNNER_TEMP/ripgrep-oracle"
revision=669cb4c755db20b26c3af3d923c042ae224c7496
git init -q "$oracle"
git -C "$oracle" fetch --quiet --depth 1 https://github.com/BurntSushi/ripgrep.git "$revision"
git -C "$oracle" checkout -q --detach FETCH_HEAD
test "$(git -C "$oracle" rev-parse HEAD)" = "$revision"
cargo +1.96.0 build --locked --release --features pcre2 --manifest-path "$oracle/Cargo.toml" --target-dir "$oracle/target"
bgrep="$RUNNER_TEMP/bgrep-0.1.9"
mkdir -p "$bgrep"
curl -fsSL --retry 3 --max-time 90 -o "$bgrep/release.tar.gz" \
  https://anoma.ly/release/bgrep/files/329abdc0d96467cb97d56cbfdc4f8c64dff051c97ae284deccbf1e81ac6d37fb/bgrep-0.1.9-linux-x64.tar.gz
printf '%s  %s\n' 329abdc0d96467cb97d56cbfdc4f8c64dff051c97ae284deccbf1e81ac6d37fb "$bgrep/release.tar.gz" | sha256sum -c
tar xzf "$bgrep/release.tar.gz" -C "$bgrep" bgrep
(cd "$candidate" && sha256sum -c "$GITHUB_WORKSPACE/qualification/candidate.sha256")
args=(--upstream "$oracle/target/release/rg" --kujo "$candidate/kujo" --kujo-rg "$candidate/rg"
      --candidate-profile "Rust 1.96.0 locked release default features plus find-fd,search-rg,search-pcre2")
python3 scripts/native_search_verify.py differential "${args[@]}" --report qualification/search-differential.json
python3 scripts/native_search_verify.py differential "${args[@]}" --standard-walk --report qualification/search-standard.json
reports=()
for seed in 20261211 20261212 20261213; do
  report="qualification/search-$seed.json"
  python3 scripts/native_search_verify.py benchmark "${args[@]}" --fresh-output --order-seed "$seed" \
    --before-kujo "$before/kujo" --before-rg "$before/rg" --rgrep "$(command -v grep)" \
    --bgrep "$bgrep/bgrep" --repeat 11 --warmup 2 --report "$report"
  reports+=("$report")
done
python3 scripts/native_search_scores.py "${reports[@]}" | tee qualification/search-summary.md
