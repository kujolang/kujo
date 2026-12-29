import csv
import hashlib
import json
import os
import re
import sys
from collections import Counter


def discover(root, include, exclude):
    pending = [root]
    while pending:
        with os.scandir(pending.pop()) as entries:
            for item in entries:
                if item.is_dir(follow_symlinks=False):
                    pending.append(item.path)
                elif item.is_file(follow_symlinks=False) and include(item.path) and not exclude(item.path):
                    yield item.path


def file_digest(path, size):
    with open(path, "rb", buffering=0) as src:
        if size <= 65536:
            data = src.read(size + 1)
            if len(data) == size:
                return hashlib.sha256(data).hexdigest()
            src.seek(0)
        h = hashlib.sha256()
        for block in iter(lambda: src.read(65536), b""):
            h.update(block)
        return h.hexdigest()


def scan(root, include, exclude, enabled, report):
    old = {}
    if enabled and os.path.exists("cache.json"):
        with open("cache.json", encoding="utf-8") as cache:
            old = json.load(cache)
    current = {}
    ext = Counter()
    seen = set()
    hits = total = largest = 0
    paths = sorted(discover(root, re.compile(include).search, re.compile(exclude).search))
    with open("files.csv", "w", newline="", encoding="utf-8") as out:
        writer = csv.writer(out)
        writer.writerow(["digest", "path", "size"])
        for path in paths:
            st = os.stat(path)
            size, modified = st.st_size, int(st.st_mtime)
            previous = old.get(path)
            if previous and previous[0] == size and previous[1] == modified:
                digest = previous[2]
                hits += 1
            else:
                digest = file_digest(path, size)
            if enabled:
                current[path] = [size, modified, digest]
            writer.writerow([digest, path, size])
            seen.add(digest)
            ext[path.rsplit(".", 1)[-1]] += 1
            largest = max(largest, size)
            total += size
    if enabled:
        with open("cache.json", "w", encoding="utf-8") as cache:
            cache.write(json.dumps(current, ensure_ascii=False, separators=(",", ":")))
    summary = dict(files=len(paths), bytes=total, duplicates=len(paths)-len(seen),
                   largest=largest, extensions=ext, hits=hits)
    print(f"{len(paths)} files, {total} bytes" if report else json.dumps(summary))


args = sys.argv[1:] or ["scan"]
if args[0] in ("help", "version"):
    print("inventory 1" if args[0] == "version" else "scan|report [--no-cache] [root]")
    sys.exit()
with open("config.json", encoding="utf-8") as config:
    cfg = json.load(config)
root = next((s for s in args[1:] if s != "--no-cache"), cfg["root"])
if args[0] not in ("scan", "report") or not os.path.isdir(root):
    print(json.dumps({"error": "command or root"}))
    sys.exit(2)
enabled = cfg["cache"] and "--no-cache" not in args
scan(root, cfg["include"], cfg["exclude"], enabled, args[0] == "report")
