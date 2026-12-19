#!/usr/bin/env bash
set -euo pipefail
cli="${1:-target/release/kujo}"
d="$(mktemp -d)"
trap 'rm -rf "$d"' EXIT
cat > "$d/render.kujo" <<'KUJO'
let first := pdf_render_html("<h1>Invoice</h1>", {}, {})
let second := pdf_render_html("<h1>Invoice</h1>", {}, {})
print(first["ok"])
print(first["pages"] == 1)
print(first["bytes"] > 100)
print(first["output_sha256"] == second["output_sha256"])
KUJO
printf 'true\ntrue\ntrue\ntrue\n' > "$d/expected"
for mode in vm interpreter; do
    args=(--untrusted)
    if [[ "$mode" == interpreter ]]; then args+=(--interpreter); fi
    LD_DEBUG=files "$cli" run "$d/render.kujo" "${args[@]}" > "$d/result" 2> "$d/load"
    diff -u "$d/expected" "$d/result"
    test "$(grep -c 'calling init: /proc/self/fd/' "$d/load")" = 1
done
echo 'print(1)' > "$d/plain.kujo"
LD_DEBUG=files "$cli" run "$d/plain.kujo" > "$d/result" 2> "$d/load"
grep -qx '1' "$d/result"
if grep -q 'calling init: /proc/self/fd/' "$d/load"; then exit 1; fi
# Exercise the raw binary asset boundary as well as text-only requests.
printf '%s' 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=' | base64 -d > "$d/logo.png"
cat > "$d/assets.kujo" <<'KUJO'
let png := read_binary_file(args()[0])
let font := read_binary_file(args()[1])
let html := "<header><img src=\"logo.png\" width=\"32\" height=\"32\"></header><p style=\"font-family:Sansation\">José · naïve · €9,850</p>"
let result := pdf_render_html(html, {"page_size": "Letter"}, {"images": {"logo.png": png}, "fonts": {"Sansation": font}})
print(result["ok"])
print(result["pages"] == 1)
print(result["bytes"] > 100)
print(result["bytes"] == len(result["pdf_bytes"]))
KUJO
"$cli" run "$d/assets.kujo" -- "$d/logo.png" tests/fixtures/pdf/Sansation-Regular.ttf > "$d/result"
diff -u "$d/expected" "$d/result"
