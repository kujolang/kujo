#!/usr/bin/env bash
set -euo pipefail

OUTPUT_MD="docs/generated/UNSAFE_INVENTORY.md"
OUTPUT_CSV="docs/generated/UNSAFE_INVENTORY.csv"
STRICT=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --output-md)
      OUTPUT_MD="$2"
      shift 2
      ;;
    --output-csv)
      OUTPUT_CSV="$2"
      shift 2
      ;;
    --strict)
      STRICT=1
      shift
      ;;
    *)
      echo "Unknown argument: $1" >&2
      exit 1
      ;;
  esac
done

mkdir -p "$(dirname "$OUTPUT_MD")" "$(dirname "$OUTPUT_CSV")"

# Use an independent target directory when invoked from Cargo contract tests.
export INVENTORY_MD="$OUTPUT_MD" INVENTORY_CSV="$OUTPUT_CSV"
export INVENTORY_DATE="$(date +%Y-%m-%d)"
args=(--tables)
if [[ "$STRICT" -eq 1 ]]; then args+=(--strict --zero); fi
json="${OUTPUT_CSV%.csv}.json"
temporary="$(mktemp)"
trap 'rm -f "$temporary"' EXIT
cargo run --quiet --locked --manifest-path scripts/unsafe-inventory/Cargo.toml \
    --target-dir "${CARGO_TARGET_DIR:-target}/inventory" -- "${args[@]}" > "$temporary"
cp "$temporary" "$json"
echo "Generated $OUTPUT_MD, $OUTPUT_CSV and $json"
