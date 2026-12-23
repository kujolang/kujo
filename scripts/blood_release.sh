#!/usr/bin/env bash
set -euo pipefail
out="$PWD/results"
tools="$RUNNER_TEMP/comparators"
mkdir -p "$tools"/{sdk,stable,tag} "$out"
cd release
rustup toolchain install 1.96.0 --profile minimal
cargo +1.96.0 build --locked --release --no-default-features \
    --features runtime-network,search-rg,search-pcre2,find-fd --bin rg --bin fd
fetch() {
    local sha=$1 url=$2
    shift 2
    curl -fsSL --retry 3 "$url" -o "$tools/archive"
    echo "$sha  $tools/archive" | sha256sum -c -
    tar xzf "$tools/archive" -C "$tools" "$@"
}
fetch f9d517b45cfcfb97248002f9564f69300898079f5d79149c9dd31d06827dd3d4 \
    https://github.com/kujolang/kujo/releases/download/v1.11.0/kujo-v1.11.0-linux-x64.tar.gz kujo
fetch 54268ab4643c00a290a29b0086066d64b3f56236dd805ec64629a86f9bd29fd0 \
    https://github.com/BurntSushi/ripgrep/releases/download/16.0.0/ripgrep-16.0.0-x86_64-unknown-linux-musl.tar.gz \
    --strip-components=1 ripgrep-16.0.0-x86_64-unknown-linux-musl/rg
fetch 985e24041e9ef6e9a38e9e088743405dde23d7220aa96740f091862167d9ff28 \
    https://github.com/sharkdp/fd/releases/download/v10.5.2/fd-v10.5.2-x86_64-unknown-linux-gnu.tar.gz \
    --strip-components=1 fd-v10.5.2-x86_64-unknown-linux-gnu/fd
fetch 1ed9c1a22f26a5de04901a0cd2ac4e5dc86fc74dc1151231d30cc01f88a1b9c8 \
    https://github.com/anomalyco/blood/releases/download/v0.0.19/blood-0.0.19-linux-x86_64.tar.gz -C sdk
stable() {
    fetch "$3" "https://anoma.ly/release/$1/files/$3/$1-$2-linux-x64.tar.gz" -C stable "$1"
}
stable bgrep 0.1.9 329abdc0d96467cb97d56cbfdc4f8c64dff051c97ae284deccbf1e81ac6d37fb
stable bfd 0.1.5 24678737810d733349fb859d10bc9365d0c903a0b89f4a674df3fc1b7a86306d
cc -O2 -static benchmarks/native-find/linux_measure.c -o "$tools/measure"
"$tools/kujo" --version | grep -Fx 'kujo 1.11.0'
for variant in stable tag; do
    if [[ $variant == tag ]]; then
        (cd ../blood-src
         for app in bgrep bfd; do
             "$tools/sdk/blood" build "$app.main" -o "$tools/tag/$app"
         done)
    fi
    dir="$tools/$variant"
    sha256sum "$tools"/{kujo,rg,fd,sdk/blood} target/release/{rg,fd} "$dir"/{bfd,bgrep} > "$out/$variant.sha256"
    "$dir/bfd" --version | tee "$out/$variant-version.txt"
    python3 scripts/native_search_verify.py benchmark --fresh-output --repeat 11 --warmup 2 \
        --upstream "$tools/rg" --kujo "$tools/kujo" --kujo-rg target/release/rg \
        --bgrep "$dir/bgrep" --rgrep /usr/bin/grep --report "$out/$variant-search.json" \
        --candidate-profile "Kujo v1.11.0 published CLI and locked release rg; Blood $variant"
    python3 scripts/native_find_benchmark.py --linux-measure "$tools/measure" \
        --kujo "$tools/kujo" --kujo-fd target/release/fd --fd "$tools/fd" --bfd "$dir/bfd" \
        --corpus kujo-source src --generate "$RUNNER_TEMP/tree-$variant" --entries 30000 \
        --threads 1 8 --rounds 11 --output "$out/$variant-find.json"
done
