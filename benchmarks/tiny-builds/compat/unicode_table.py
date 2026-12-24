"""Rebuild the inline Unicode range table from Unicode's pinned data archive."""
import hashlib
from pathlib import Path
import sys
import zipfile

archive = Path(sys.argv[1])
if hashlib.sha256(archive.read_bytes()).hexdigest() != "033a5276b5d7af8844589f8e3482f3977a8385e71d107d375055465178c23600":
    sys.exit("Expected https://www.unicode.org/Public/zipped/14.0.0/UCD.zip")
ucd = zipfile.ZipFile(archive)


def rows(name):
    for line in ucd.read(name + ".txt").decode().splitlines():
        value = line.partition("#")[0].strip()
        if value:
            yield [field.strip() for field in value.split(";")]


scripts = {fields[2]: fields[1] for fields in rows("PropertyValueAliases") if fields[0] == "sc"}
aliases = "".join("|" + name + ":" + short for name, short in sorted(scripts.items()))
categories = ["Cn"] * 0x110000
primary = ["Zzzz"] * len(categories)
for cp, name, category, *_ in rows("UnicodeData"):
    point = int(cp, 16)
    if name.endswith(", First>"):
        first = point
    elif name.endswith(", Last>"):
        categories[first:point+1] = [category] * (point + 1 - first)
    else:
        categories[point] = category
for span, script in rows("Scripts"):
    ends = span.split("..")
    a, b = int(ends[0], 16), int(ends[-1], 16)
    primary[a:b+1] = [scripts[script]] * (b + 1 - a)

# Simple (single scalar) folds and the primary base of accented letters.
# Never apply compatibility decomposition or multi-character case expansions.
folds = {int(cp, 16): int(mapped, 16)
         for cp, status, mapped, *_ in rows("CaseFolding") if status in ("C", "S")}
base = {}
for cp, _, category, _, _, decomposition, *_ in rows("UnicodeData"):
    parts = decomposition.split()
    if category.startswith("L") and len(parts) == 2 and not parts[0].startswith("<"):
        if categories[int(parts[1], 16)] == "Mn":
            base[int(cp, 16)] = int(parts[0], 16)
for cp in base:
    while base[cp] in base:
        base[cp] = base[base[cp]]



# First-level directory words hold the page and start index. A final
# sentinel supplies the end for the last page. Each payload is padded
# for one checked, unaligned 32-bit read at its last record.
def literal(data):
    return ", ".join('"' + data[i:i+4096].hex() + '"' for i in range(0, len(data), 4096))


def emit_table(out, name, mapping, shift, width):
    pages = {}
    data = bytearray()
    mask = (1 << shift) - 1
    for i, (point, value) in enumerate(sorted(mapping.items())):
        pages.setdefault(point >> shift, i)
        data.extend(((value << shift) | (point & mask)).to_bytes(width, 'little'))
    pages[65535] = len(mapping)
    directory = b''.join(((start << 16) | page).to_bytes(4, 'little')
                         for page, start in pages.items())
    data.extend(bytes(4-width))
    out.write(f'func {name}_pages() {{ return native_hex({literal(directory)}) }}\n')
    out.write(f'func {name}_table() {{ return native_hex({literal(data)}) }}\n')


pairs = {}
records = {}
last = None
for cp, pair in enumerate(zip(categories, primary)):
    if pair != last:
        records[cp] = pairs.setdefault(pair, len(pairs))
        last = pair

# Store category and script separately so that the 632 combinations
# share their component strings.
cats = sorted(set(a for a, b in pairs))
tags = sorted(set(b for a, b in pairs))
keys = bytes(k for a, b in pairs for k in (cats.index(a), tags.index(b)))
path = Path(__file__).with_name("grep.kujo")

# Emit a standalone Kujo probe of the actual page searches. Only replace
# the property predicate's final name comparison with its pair offset.
if sys.argv[2:] == ["--probe"]:
    src = path.read_text()

    def part(start, end):
        return src[src.index(start):src.index(end)]

    lookup = part("func page_index(", "    if native_size(name) == 1")
    print(part("func fold(", "func number("))
    print(lookup.replace("property(point, name)", "pair_offset(point)")
          .replace("return false", "return -1") + "    return pair\n}")
    print(part("func mapped_point(", "// In Turkic"))
    print(src[src.index("func script_names()"):])
    print("""
func put(out, i, v) {
    native_set(out, i, native_and(v, 255))
    native_set(out, i + 1, native_and(native_shr(v, 8), 255))
    native_set(out, i + 2, native_shr(v, 16))
}
let out := native_bytes(8192)
mut i := 0
mut p := 0
while p < 1114112 {
    let pair := pair_offset(p)
    native_set(out, i, native_byte(property_pairs(), pair))
    native_set(out, i + 1, native_byte(property_pairs(), pair + 1))
    put(out, i + 2, mapped_point(p, true))
    put(out, i + 5, mapped_point(p, false))
    i = i + 8
    if i == 8192 {
        if native_try_write(native_view(out, i)) != 0 { native_exit(1) }
        i = 0
    }
    p = p + 1
}
""")
    # Independent of the page encoder, using the original UCD rows.
    sha = hashlib.sha256()
    for cp, (cat, tag) in enumerate(zip(categories, primary)):
        sha.update(bytes((cats.index(cat), tags.index(tag))))
        sha.update(folds.get(cp, cp).to_bytes(3, "little"))
        sha.update(base.get(cp, cp).to_bytes(3, "little"))
    print(sha.hexdigest() + "  -", file=sys.stderr)
    sys.exit(0)

if len(sys.argv) != 2:
    sys.exit("Usage: unicode_table.py /path/to/UCD.zip [--probe]")

marker = "// Generated Unicode 14.0.0 range data"
original = path.read_text().partition(marker)[0].rstrip()
with path.open("w") as out:
    out.write(original + "\n\n" + marker + " (unicode_table.py, UNICODE-LICENSE.txt).\n")
    out.write('func script_names() { return "' + aliases + '" }\n')
    out.write('func category_tags() { return "' + ''.join(cats) + '" }\n')
    out.write('func script_tags() { return "' + ''.join(tags) + '" }\n')
    out.write(f'func property_pairs() {{ return native_hex({literal(keys)}) }}\n')
    emit_table(out, 'unicode', records, 6, 2)
    for name, mapping in [("fold", folds), ("base", base)]:
        # All mappings in the pinned edition preserve the Unicode plane.
        assert all(key >> 16 == value >> 16 for key, value in mapping.items())
        emit_table(out, name, {k: v & 65535 for k, v in mapping.items()}, 8, 3)
