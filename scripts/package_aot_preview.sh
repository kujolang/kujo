#!/usr/bin/env bash
# Linux x86-64. Stage a preview without tagging, installing or releasing it.
set -euo pipefail
export LC_ALL=C TZ=UTC CARGO_INCREMENTAL=0
test "$(uname -sm)" = 'Linux x86_64'
test -z "$(git status --porcelain --untracked-files=no)"
rev=$(git rev-parse HEAD)
out=$PWD/target/aot-preview
kit=$PWD/target/preview-kit
mkdir -p target
mkdir "$out" "$kit"
export CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build --release --locked --no-default-features --features experimental-aot --bin kujo
git archive --format=tar --prefix=kujo-source/ "$rev" | gzip -n >"$out/kujo-preview-source.tar.gz"
cp target/release/kujo LICENSE THIRD_PARTY_NOTICES.md "$kit/"
cp benchmarks/aot-preview/* "$kit/"
{
    echo 'Kujo experimental standalone compiler, Linux x86-64'
    echo "source=$rev"
    echo "workflow=${GITHUB_SERVER_URL:-local}/${GITHUB_REPOSITORY:-local}/actions/runs/${GITHUB_RUN_ID:-local}"
    echo 'CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 cargo build --release --locked --no-default-features --features experimental-aot --bin kujo'
    sha256sum Cargo.lock
    (cd "$kit"; sha256sum kujo *.kujo *.in *.expected budgets.tsv measure.rs verify.sh)
    rustc -Vv
    cargo -V
    uname -srm
    cat /etc/os-release
    lscpu
    ldd --version
    ldd "$kit/kujo" | sed -E 's/ \(0x[0-9a-f]+\)//g'
} >"$out/provenance.txt"
cat "$out/provenance.txt"
cp "$out/provenance.txt" "$kit/"
cp -R "$kit" target/preview-run
(
    cd target/preview-run
    bash verify.sh
    cp executables.sha256 "$kit/reference.sha256"
    rustc --edition=2021 -Dwarnings -O measure.rs -o measure
    rc=0
    timeout 180 ./measure || rc=$?
    for file in results.tsv timing.tsv samples.tsv; do
        if test -s "$file"; then cp "$file" "$out/"; fi
    done
    cat results.tsv timing.tsv
    exit "$rc"
)
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$(git show -s --format=%ct "$rev")" \
    -C target -cf - preview-kit | gzip -n >"$out/kujo-preview-linux-x86_64.tar.gz"
(
    cd "$out"
    sha256sum *.tar.gz *.tsv provenance.txt >SHA256SUMS
    sha256sum -c SHA256SUMS
    sha256sum SHA256SUMS
)
