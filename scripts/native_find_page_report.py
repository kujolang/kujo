"""Summarize byte offsets from native_find_pages.py and readelf -SW."""
from collections import Counter
import json
from pathlib import Path
import re
import sys


def sections(path):
    result = []
    for line in path.read_text().splitlines():
        match = re.match(r"\s*\[\s*\d+\]\s+(\S+)\s+(\S+)\s+\w+\s+(\w+)\s+(\w+)\s+\w+\s+(\S+)", line)
        if match:
            name, kind, start, length, flags = match.groups()
            if "A" in flags and kind != "NOBITS":
                offset = int(start, 16)
                result.append((offset, offset + int(length, 16), name))
    if not result:
        raise ValueError(f"no file-backed sections in {path}")
    return result


def classify(offsets, size, layout):
    counts = Counter()
    for pos in offsets:
        names = [name for start, end, name in layout if start < pos + size and pos < end]
        counts[names[0] if len(names) == 1 else 'boundary' if names else 'other'] += 1
    return counts


def report(root):
    print("| Tool | Query | Present | New vs version | Cached | Cached only | Text | Entry | Optional | Constants | Read-only data | Runtime interior | Other files present |")
    print("|---|---|" + "---:|" * 11)
    for path in sorted(root.glob("pages-*.sections")):
        layout = sections(path)
        base = path.stem
        startup = json.loads((root / f"{base}-startup.json").read_text())
        version = set(startup["present"][startup["executable"]])
        queries = ["startup", "first", "all", "default", "regex"]
        if (root / f"{base}-parallel.json").exists():
            queries.append("parallel")
        if any(any(root.glob(f"pages-*-{case}-default.json")) for case in ("source", "generated")):
            queries.extend(["source-default", "generated-default"])
        for query in queries:
            sample = root / f"{base}-{query}.json"
            row = json.loads(sample.read_text())
            exe = row["executable"]
            assert exe == startup["executable"] and row["page_size"] == startup["page_size"]
            present = set(row["present"][exe])
            cached = set(row["cached"])
            files = sum(len(v) for k, v in row["present"].items() if k != exe)
            counts = classify(cached, row["page_size"], layout)
            values = [base[6:], query, len(present), len(present - version), len(cached),
                      len(cached - present), counts[".text"], counts[".kujo.entry"],
                      counts[".kujo.optional"], counts[".kujo.constants"],
                      counts[".rodata"], counts[".kujo.runtime"], files]
            print("| " + " | ".join(map(str, values)) + " |")


if __name__ == "__main__":
    report(Path(sys.argv[1]))
