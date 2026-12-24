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


# One little-endian word per property transition. The lower 21 bits
# hold the start scalar. The upper 11 index a dictionary of six-byte pairs.
pairs = {}
records = []
last = None
for cp, pair in enumerate(zip(categories, primary)):
    if pair != last:
        index = pairs.setdefault(pair, len(pairs))
        assert index < 2048
        records.append(cp | (index << 21))
        last = pair

def literal(data):
    return ", ".join('"' + data[i:i+4096].hex() + '"' for i in range(0, len(data), 4096))


path = Path(__file__).with_name("grep.kujo")
marker = "// Generated Unicode 14.0.0 range data"
original = path.read_text().partition(marker)[0].rstrip()
with path.open("w") as out:
    out.write(original + "\n\n" + marker + " (unicode_table.py, UNICODE-LICENSE.txt).\n")
    out.write('func script_names() { return "' + aliases + '" }\n')
    out.write('func property_pairs() { return "' + ''.join(a+b for a,b in pairs) + '" }\n')
    words = b''.join(word.to_bytes(4, "little") for word in records)
    out.write(f'func unicode_table() {{ return native_hex({literal(words)}) }}\n')
    out.write(f'func unicode_records() {{ return {len(records)} }}\n')
    for name, mapping in [("fold", folds), ("base", base)]:
        # Coalesce consecutive scalars whose mappings advance in lockstep.
        runs = []
        for key, value in sorted(mapping.items()):
            if runs:
                start, dest, length = runs[-1]
                if key == start+length and value == dest+length and length < 2048:
                    runs[-1] = (start, dest, length+1)
                    continue
            runs.append((key, value, 1))
        data = bytearray()
        for start, dest, length in runs:
            data.extend((start | ((length-1) << 21)).to_bytes(4, 'little'))
            data.extend(dest.to_bytes(4, 'little'))
        out.write(f'func {name}_records() {{ return {len(runs)} }}\n')
        out.write(f'func {name}_table() {{ return native_hex({literal(data)}) }}\n')
