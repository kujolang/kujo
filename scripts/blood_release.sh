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
    tar xf "$tools/archive" -C "$tools" "$@"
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
variant=$1
dir="$tools/$variant"
if [[ $variant == tag ]]; then
    (cd ../blood-src
     for app in bgrep bfd; do
         "$tools/sdk/blood" build "$app.main" -o "$tools/tag/$app"
     done)
fi
sha256sum "$tools"/{kujo,rg,fd,sdk/blood} target/release/{rg,fd} "$dir"/{bfd,bgrep} > "$out/binaries.sha256"
"$dir/bfd" --version | tee "$out/bfd-version.txt"
"$dir/bgrep" --version | tee "$out/bgrep-version.txt"
lscpu > "$out/cpu.txt"
status=0
for seed in 20261211 20261212 20261213; do
    python3 scripts/native_search_verify.py benchmark --fresh-output --repeat 11 --warmup 2 \
        --upstream "$tools/rg" --kujo "$tools/kujo" --kujo-rg target/release/rg \
        --bgrep "$dir/bgrep" --rgrep /usr/bin/grep --report "$out/search-$seed.json" \
        --order-seed "$seed" --candidate-profile "Kujo v1.11.0 published CLI and locked release rg; Blood $variant" || status=1
done

# Only run cache resets on the disposable GitHub-hosted runner.
[[ ${RUNNER_ENVIRONMENT:-} == github-hosted ]]
cat > "$tools/reset" <<'RESET'
#!/bin/sh
set -eu
sync
printf '3\n' | sudo -n tee /proc/sys/vm/drop_caches >/dev/null
RESET
chmod +x "$tools/reset"
measure() {
    local label=$1
    shift
    python3 scripts/native_find_benchmark.py --linux-measure "$tools/measure" \
        --kujo "$tools/kujo" --kujo-fd target/release/fd --fd "$tools/fd" --bfd "$dir/bfd" \
        --threads 1 8 --output "$out/$label.json" "$@" || status=1
}
cold=(--cold-cache-command "$tools/reset")
throughput=(--workload default --workload all --workload extension --workload traversal-only)
measure warm --corpus kujo-source src --generate "$tools/tree" --entries 30000 --rounds 3
measure cold --corpus kujo-source src --corpus generated-30000 "$tools/tree" --rounds 3 "${cold[@]}"
measure million --generate "$tools/million" --entries 1000000 --rounds 3 "${throughput[@]}"
measure wide --generate "$tools/wide" --entries 16384 --layout wide --rounds 11 "${throughput[@]}"
measure wide-cold --corpus generated-wide-16384 "$tools/wide" --rounds 5 "${throughput[@]}" "${cold[@]}"
fetch b1a2562be56e42afb3f8489d4c2a7ac472ac23098f1ef1c1e40da601f54625eb \
    https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.12.tar.xz
git clone --quiet --depth 1 --branch v1.32.0 https://github.com/kubernetes/kubernetes.git "$tools/kubernetes"
test "$(git -C "$tools/kubernetes" rev-parse HEAD)" = 70d3cc986aa8221cd1dfb1121852688902d3bf53
real=(--corpus linux-6.12 "$tools/linux-6.12" --corpus kubernetes-v1.32.0 "$tools/kubernetes" --rounds 5)
measure real "${real[@]}"
measure real-cold "${real[@]}" "${cold[@]}"
sha256sum -c "$out/binaries.sha256"
exit "$status"
