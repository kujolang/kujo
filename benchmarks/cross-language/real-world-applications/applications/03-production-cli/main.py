import csv
import hashlib
import json
import os
import re
import sys
from collections import Counter
from pathlib import Path

args = sys.argv[1:] or ["scan"]
if args[0] in ("help", "version"):
    print("inventory 1" if args[0] == "version" else "scan|report [--no-cache] [root]")
    sys.exit()
cfg = json.loads(Path("config.json").read_text())
root = next((s for s in args[1:] if s != "--no-cache"), cfg["root"])
if args[0] not in ("scan", "report") or not os.path.isdir(root):
    print(json.dumps({"error": "command or root"}))
    sys.exit(2)
cache = Path("cache.json")
enabled = cfg["cache"] and "--no-cache" not in args
old = json.loads(cache.read_text()) if enabled and cache.exists() else {}
current = {}
ext = Counter()
seen = set()
hits = total = largest = 0
paths = []
for base, dirs, files in os.walk(root):
    for name in files:
        p = os.path.join(base, name)
        if not os.path.islink(p) and re.search(cfg["include"], p) and not re.search(cfg["exclude"], p):
            paths.append(p)
with open("files.csv", "w", newline="") as out:
    writer = csv.writer(out)
    writer.writerow(["digest", "path", "size"])
    for p in sorted(paths):
        st = os.stat(p)
        key = [st.st_size, int(st.st_mtime)]
        if p in old and old[p][:2] == key:
            digest = old[p][2]
            hits += 1
        else:
            h = hashlib.sha256()
            with open(p, "rb") as src:
                for block in iter(lambda: src.read(65536), b""):
                    h.update(block)
            digest = h.hexdigest()
        current[p] = key + [digest]
        writer.writerow([digest, p, st.st_size])
        seen.add(digest)
        ext[p.split(".")[-1]] += 1
        largest = max(largest, st.st_size)
        total += st.st_size
if enabled:
    cache.write_text(json.dumps(current))
summary = dict(files=len(paths), bytes=total, duplicates=len(paths)-len(seen),
               largest=largest, extensions=ext, hits=hits)
print(json.dumps(summary) if args[0] == "scan" else f"{len(paths)} files, {total} bytes")
