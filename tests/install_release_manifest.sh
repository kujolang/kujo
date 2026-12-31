#!/usr/bin/env bash
set -Eeuo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
temp_root="$(mktemp -d "${TMPDIR:-/tmp}/kujo-installer-test.XXXXXX")"
trap 'rm -rf "$temp_root"' EXIT

# An unpublished candidate must not move the public bootstrap ahead of the latest
# stable tag. The candidate remains testable through the documented override.
version="$(awk -F '"' '/^version = / { print $2; exit }' "$repo_root/Cargo.toml")"
# The full-history release-state guard verifies this line against Git tags.
stable_tag="$(sed -nE 's/^Stable release: \[(v[0-9]+\.[0-9]+\.[0-9]+)\].*/\1/p' "$repo_root/ROADMAP.md")"
[[ -n "$stable_tag" ]] || { echo "Missing stable version in ROADMAP.md" >&2; exit 1; }
default_output="$(env -u KUJO_RELEASE_VERSION -u KUJO_ECOSYSTEM_REF bash "$repo_root/install.sh" --dry-run --prefix "$temp_root/default" --bin-dir "$temp_root/default-bin")"
grep -F "would download and verify Kujo release $stable_tag" <<<"$default_output" >/dev/null
candidate_output="$(KUJO_RELEASE_VERSION="v$version" bash "$repo_root/install.sh" --dry-run --prefix "$temp_root/candidate" --bin-dir "$temp_root/candidate-bin")"
grep -F "would download and verify Kujo release v$version" <<<"$candidate_output" >/dev/null

manifest="$temp_root/dispatch.refs"
cat > "$manifest" <<'EOF'
# Exact dependency closure for Dispatch.
kujo=v1.0.2
ai-sdk=849dbbbba7a734938320dd9569d1ed7aa6240298
agents-sdk=d3904d348754b492bda298b6c30f49c1eb24b7ea
dispatch=v1.1.0
EOF

output="$(bash "$repo_root/install.sh" --dry-run --source --package dispatch --release-manifest "$manifest" --prefix "$temp_root/root" --bin-dir "$temp_root/bin")"
for expected in \
	"would build Kujo from source at ref v1.0.2" \
	"would download kujolang/ai-sdk at 849dbbbba7a734938320dd9569d1ed7aa6240298" \
	"would download kujolang/agents-sdk at d3904d348754b492bda298b6c30f49c1eb24b7ea" \
	"would download kujolang/dispatch at v1.1.0"; do
	grep -F "$expected" <<<"$output" >/dev/null || {
		echo "missing expected installer output: $expected" >&2
		exit 1
	}
done
if grep -F "kujolang/watchdog" <<<"$output" >/dev/null; then
	echo "single-package install unexpectedly selected unrelated AI profile repositories" >&2
	exit 1
fi

missing_manifest="$temp_root/missing.refs"
printf '%s\n' 'kujo=v1.0.2' 'ai-sdk=abc12345' 'agents-sdk=def67890' > "$missing_manifest"
if bash "$repo_root/install.sh" --dry-run --source --package dispatch --release-manifest "$missing_manifest" --prefix "$temp_root/missing-root" --bin-dir "$temp_root/missing-bin" >"$temp_root/missing.out" 2>&1; then
	echo "installer accepted a release manifest without the Dispatch pin" >&2
	exit 1
fi
grep -F "missing required repository pin: dispatch" "$temp_root/missing.out" >/dev/null

duplicate_manifest="$temp_root/duplicate.refs"
printf '%s\n' 'kujo=v1.0.2' 'kujo=v1.0.1' > "$duplicate_manifest"
if bash "$repo_root/install.sh" --dry-run --source --package dispatch --release-manifest "$duplicate_manifest" --prefix "$temp_root/duplicate-root" --bin-dir "$temp_root/duplicate-bin" >"$temp_root/duplicate.out" 2>&1; then
	echo "installer accepted duplicate repository pins" >&2
	exit 1
fi
grep -F "duplicate repository ref override: kujo" "$temp_root/duplicate.out" >/dev/null

if bash "$repo_root/install.sh" --dry-run --source --package dispatch --release-manifest http://example.invalid/refs >"$temp_root/http.out" 2>&1; then
	echo "installer accepted an insecure remote manifest URL" >&2
	exit 1
fi
grep -F "release manifests must use HTTPS" "$temp_root/http.out" >/dev/null

mkdir "$temp_root/fixture-bin"
cat > "$temp_root/fixture-bin/curl" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
authenticated=no
while (( $# )); do
	case "$1" in
		-H) [[ "$2" == 'Authorization: Bearer fixture-token' ]]; authenticated=yes; shift ;;
		--proto-redir) [[ "$2" == '=https' ]]; shift ;;
		-o) output="$2"; shift ;;
	esac
	shift
done
[[ "$authenticated" == "$EXPECTED_AUTHENTICATION" ]]
cp "$FIXTURE_MANIFEST" "$output"
EOF
chmod +x "$temp_root/fixture-bin/curl"

check_remote_manifest() {
	PATH="$temp_root/fixture-bin:$PATH" KUJO_GITHUB_TOKEN=fixture-token \
		EXPECTED_AUTHENTICATION="$2" FIXTURE_MANIFEST="$manifest" \
		bash "$repo_root/install.sh" --dry-run --source --package dispatch --release-manifest "$1" \
		--prefix "$temp_root/root" --bin-dir "$temp_root/bin" > "$temp_root/remote.out"
	grep -F 'would download kujolang/dispatch at v1.1.0' "$temp_root/remote.out" >/dev/null
}

check_remote_manifest 'https://example.invalid/release.refs' no
check_remote_manifest 'https://raw.githubusercontent.com/kujolang/dispatch/main/release.refs' yes

cat > "$temp_root/fixture-bin/curl" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
while (( $# )); do
	case "$1" in
		https://*) url="$1" ;;
		-o) output="$2"; shift ;;
	esac
	shift
done
case "$url" in
	*.tar.gz) printf 'fixture archive' > "$output" ;;
	*.tar.gz.sha256) printf 'fixture archive' | shasum -a 256 > "$output" ;;
	*) exit 1 ;;
esac
EOF
cat > "$temp_root/fixture-bin/tar" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
[[ "$3" == -C ]]
printf 'candidate executable' > "$4/kujo"
exit "$EXTRACTION_STATUS"
EOF
chmod +x "$temp_root/fixture-bin/tar"
mkdir "$temp_root/downloads" "$temp_root/existing-bin"
printf 'existing executable' > "$temp_root/existing-bin/kujo"

check_failed_install() {
	if PATH="$temp_root/fixture-bin:$PATH" TMPDIR="$temp_root/downloads" EXTRACTION_STATUS="$1" \
		bash "$repo_root/install.sh" --repo-ref kujo=v1.0.2 --prefix "$temp_root/root" \
		--bin-dir "$temp_root/existing-bin" > "$temp_root/install.out" 2>&1; then
		echo 'installer reported success after a failed release install' >&2
		exit 1
	fi
	grep -F "$2" "$temp_root/install.out" >/dev/null
	[[ "$(<"$temp_root/existing-bin/kujo")" == 'existing executable' ]]
	[[ -z "$(find "$temp_root/downloads" -mindepth 1 -print -quit)" ]]
	[[ -z "$(find "$temp_root/existing-bin" -name '.kujo-stage.*' -print -quit)" ]]
}

check_failed_install 1 'cannot extract Kujo release artifact'
while IFS='=' read -r repo ref; do
	[[ -n "$ref" ]] || continue
	mkdir -p "$temp_root/root/sources/$repo"
	printf '%s\n' "$ref" > "$temp_root/root/sources/$repo/.kujo-install-ref"
done < "$manifest"
PATH="$temp_root/fixture-bin:$PATH" TMPDIR="$temp_root/downloads" EXTRACTION_STATUS=0 \
	bash "$repo_root/install.sh" --package dispatch --release-manifest "$manifest" \
	--prefix "$temp_root/root" --bin-dir "$temp_root/existing-bin" > "$temp_root/install.out" 2>&1
[[ "$(<"$temp_root/existing-bin/kujo")" == 'candidate executable' && -x "$temp_root/existing-bin/kujo" ]]
[[ -z "$(find "$temp_root/downloads" -mindepth 1 -print -quit)" ]]
[[ -z "$(find "$temp_root/existing-bin" -name '.kujo-stage.*' -print -quit)" ]]

printf 'existing executable' > "$temp_root/existing-bin/kujo"
cat > "$temp_root/fixture-bin/cp" <<'EOF'
#!/usr/bin/env bash
printf 'partial executable' > "$2"
exit 1
EOF
chmod +x "$temp_root/fixture-bin/cp"
check_failed_install 0 'cannot install Kujo release executable'

echo "installer release-manifest contract passed"
