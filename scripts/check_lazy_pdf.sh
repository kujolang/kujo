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
# Keep the same native image alive across aliases. Check transformed copies,
# saving, reopening, and sharing one module with a subsequent PDF request.
cat > "$d/images.kujo" <<'KUJO'
img := load_image(args()[0])
alias_img := img
large := img.resize(4, 3)
changed := img.set_pixel(0, 0, 34, 34, 34, 255)
print(alias_img.get_pixel(0, 0)[1] == 34)
rotated := large.rotate(90)
cut := rotated.crop(0, 0, 2, 3)
gray := cut.to_grayscale()
flipped := gray.flip("horizontal")
smooth := flipped.blur(1.0)
lighter := smooth.adjust_brightness(0.1)
final_img := lighter.adjust_contrast(0.2)
print(final_img.save(args()[1]))
copy_img := load_image(args()[1])
print(copy_img.height() == 3)
receipt := pdf_render_html("<p>Image ready</p>", {}, {})
print(receipt["ok"])
KUJO
for mode in vm interpreter; do
    args=()
    if [[ "$mode" == interpreter ]]; then args+=(--interpreter); fi
    LD_DEBUG=files "$cli" run "$d/images.kujo" "${args[@]}" -- "$d/logo.png" "$d/$mode.png" > "$d/result" 2> "$d/load" || {
        tail -60 "$d/load" >&2
        exit 1
    }
    diff -u "$d/expected" "$d/result"
    test "$(grep -c 'calling init: /proc/self/fd/' "$d/load")" = 1
done
cmp "$d/vm.png" "$d/interpreter.png"
