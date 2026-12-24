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

# Twelve ASCII bytes per run. Encode hex nibbles as 0..? for cheap decoding.
records = []
last = None
for cp, pair in enumerate(zip(categories, primary)):
    if pair != last:
        records.append("".join(chr(48 + int(x, 16)) for x in f"{cp:06x}") + "".join(pair))
        last = pair
path = Path(__file__).with_name("grep.kujo")
marker = "// Generated Unicode 14.0.0 range data"
original = path.read_text().partition(marker)[0].rstrip()
chunks = []
for i in range(0, len(records), 600):
    data = "".join(records[i:i+600])
    chunks.append(f'    if index < {i+600} {{ return native_span("{data}", (index - {i}) * 12, (index - {i} + 1) * 12) }}')
path.write_text(original + "\n\n" + marker + " (unicode_table.py, UNICODE-LICENSE.txt).\n"
                + 'func unicode_record(index) {\n' + "\n".join(chunks) + '\n    return ""\n}\n'
                + 'func script_names() { return "' + aliases + '" }\n'
                + 'func unicode_records() { return ' + str(len(records)) + ' }\n')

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

with path.open("a") as out:
    for name, mapping in [("fold", folds), ("base", base)]:
        encoded = ["".join(chr(48 + int(x, 16)) for x in f"{key:06x}{value:06x}")
                   for key, value in sorted(mapping.items())]
        out.write(f"func {name}_records() {{ return {len(encoded)} }}\n")
        out.write(f"func {name}_record(index) {{\n")
        for i in range(0, len(encoded), 600):
            data = "".join(encoded[i:i+600])
            out.write(f'    if index < {i+600} {{ return native_span("{data}", (index - {i}) * 12, (index - {i} + 1) * 12) }}\n')
        out.write('    return ""\n}\n')
