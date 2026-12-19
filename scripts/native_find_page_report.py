"""Summarize byte offsets from native_find_pages.py and readelf -SW."""
from collections import Counter
import json
from pathlib import Path
import re
import argparse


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


def cached_ranges(offsets, page_size):
    """Return contiguous file offsets and page counts, not physical I/O requests."""
    if page_size <= 0:
        raise ValueError("invalid page size")
    ranges = []
    for offset in sorted(set(offsets)):
        if offset < 0 or offset % page_size:
            raise ValueError(f"misaligned file offset {offset}")
        if ranges and offset == ranges[-1][0] + ranges[-1][1] * page_size:
            start, count = ranges[-1]
            ranges[-1] = (start, count + 1)
        else:
            ranges.append((offset, 1))
    return ranges


def report(root, regions=False):
    if regions:
        print("| Tool | Query | Cached pages | Ranges | File offset + pages |")
        print("|---|---|---:|---:|---|")
    else:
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
        for optional in ("anchored", "extension"):
            if any(root.glob(f"pages-*-{optional}.json")):
                queries.append(optional)
        for query in queries:
            sample = root / f"{base}-{query}.json"
            row = json.loads(sample.read_text())
            exe = row["executable"]
            assert exe == startup["executable"] and row["page_size"] == startup["page_size"]
            present = set(row["present"][exe])
            cached = set(row["cached"])
            if regions:
                ranges = cached_ranges(cached, row["page_size"])
                spans = ", ".join(f"{start:#x} + {count}" for start, count in ranges)
                print(f"| {base[6:]} | {query} | {len(cached)} | {len(ranges)} | {spans} |")
                continue
            files = sum(len(v) for k, v in row["present"].items() if k != exe)
            counts = classify(cached, row["page_size"], layout)
            values = [base[6:], query, len(present), len(present - version), len(cached),
                      len(cached - present), counts[".text"], counts[".kujo.entry"],
                      counts[".kujo.optional"], counts[".kujo.constants"],
                      counts[".rodata"], counts[".kujo.runtime"], files]
            print("| " + " | ".join(map(str, values)) + " |")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--regions", action="store_true", help="show contiguous cached file ranges")
    args = parser.parse_args()
    report(args.directory, args.regions)
