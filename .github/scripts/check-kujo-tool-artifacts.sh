#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

artifact_ignore_file="${ARTIFACT_IGNORE_FILE:-config/kujo-tool-artifacts.gitignore}"
repo_gitignore_file="${REPO_GITIGNORE_FILE:-.gitignore}"
base_sha="${1:-${BASE_SHA:-}}"
head_sha="${2:-${HEAD_SHA:-HEAD}}"

if [[ ! -f "$artifact_ignore_file" ]]; then
  echo "[tool-artifacts] ERROR: missing artifact ignore source: $artifact_ignore_file"
  exit 1
fi
if [[ ! -f "$repo_gitignore_file" ]]; then
  echo "[tool-artifacts] ERROR: missing repository gitignore: $repo_gitignore_file"
  exit 1
fi

missing_rules=()
while IFS= read -r rule; do
  if [[ -n "$rule" && "$rule" != \#* ]] && ! grep -Fqx -- "$rule" "$repo_gitignore_file"; then
    missing_rules+=("$rule")
  fi
done < "$artifact_ignore_file"

if (( ${#missing_rules[@]} > 0 )); then
  echo "[tool-artifacts] ERROR: repository gitignore is missing rules from $artifact_ignore_file"
  printf '[tool-artifacts] Missing rule: %s\n' "${missing_rules[@]}"
  exit 1
fi

requested_head="$head_sha"
if ! head_sha="$(git rev-parse --verify --end-of-options "$requested_head^{commit}" 2>/dev/null)"; then
  echo "[tool-artifacts] ERROR: head SHA is not available locally: $requested_head"
  exit 1
fi

if [[ -z "$base_sha" || "$base_sha" == "0000000000000000000000000000000000000000" ]]; then
  base_sha="$(git rev-parse --verify "$head_sha^" 2>/dev/null)" || base_sha=""
else
  requested_base="$base_sha"
  if ! base_sha="$(git rev-parse --verify --end-of-options "$requested_base^{commit}" 2>/dev/null)"; then
    echo "[tool-artifacts] ERROR: base SHA is not available locally: $requested_base"
    exit 1
  fi
fi

matcher_dir="$(mktemp -d)"
trap 'rm -rf "$matcher_dir"' EXIT
cp "$artifact_ignore_file" "$matcher_dir/.gitignore"
git -C "$matcher_dir" init -q

# At a root commit or shallow boundary, inspect all paths in the available tree.
# Materialize Git output so a failed enumeration cannot look like an empty scan.
paths_file="$matcher_dir/paths"
if [[ -z "$base_sha" ]]; then
  git ls-tree -r --name-only -z "$head_sha" >"$paths_file"
else
  git log --format='%H' "$base_sha..$head_sha" >"$matcher_dir/commits"
  while IFS= read -r commit; do
    git diff-tree --root --no-commit-id --name-only --diff-filter=ACMRTUXB -r -m -z "$commit"
  done <"$matcher_dir/commits" >"$paths_file"
fi

violations=()
while IFS= read -r -d '' changed_path; do
  if git -C "$matcher_dir" check-ignore --no-index -q -- "$changed_path"; then
    if git check-ignore --no-index -q -- "$changed_path"; then
      :
    elif [[ "$?" == 1 ]]; then
      continue
    else
      echo "[tool-artifacts] ERROR: could not check repository path: $changed_path"
      exit 1
    fi
    match="$(git -C "$matcher_dir" check-ignore --no-index -v -- "$changed_path")"
    violations+=("$changed_path ($match)")
  elif [[ "$?" != 1 ]]; then
    echo "[tool-artifacts] ERROR: could not check artifact path: $changed_path"
    exit 1
  fi
done <"$paths_file"

if (( ${#violations[@]} > 0 )); then
  echo "[tool-artifacts] ERROR: pushed commits add or modify ignored Kujo tool artifacts"
  printf '[tool-artifacts] Artifact path: %s\n' "${violations[@]}"
  exit 1
fi

echo "[tool-artifacts] OK: all source rules are present and no pushed commit adds or modifies an effectively ignored artifact"
