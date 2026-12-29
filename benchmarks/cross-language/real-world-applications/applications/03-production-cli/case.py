import csv
import hashlib
import json
import os
from collections import Counter

sizes = [1000, 10000, 100000]


def prepare(path, n, c):
    cfg = {"root": "tree", "include": "[.](bin|txt)$", "exclude": "ignore", "cache": True}
    (path / "config.json").write_text(json.dumps(cfg))
    for i in range(n):
        ext = "bin" if i % 2 else "txt"
        file = path / f"tree/d{i%50}/nested/ø {i}.{ext}"
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(b"" if i % 17 == 0 else bytes([i % 256]) * (i % 50 + 1))
        os.utime(file, (1700000000, 1700000000))
    (path / "tree/ignore.txt").write_text("excluded")
    (path / "tree/skip.md").write_text("excluded")
    if os.name == "posix":
        (path / "tree/missing.txt").symlink_to("absent")
        (path / "tree/loop").symlink_to(".")


def validate(path, n, c, result):
    expected = []
    for f in sorted((path / "tree").rglob("ø *")):
        expected.append((f.relative_to(path).as_posix(), f.stat().st_size, hashlib.sha256(f.read_bytes()).hexdigest()))
    assert len(expected) == n
    with (path / "files.csv").open() as f:
        rows = list(csv.DictReader(f))
    assert rows == [dict(path=name, size=str(size), digest=d) for name, size, d in expected]
    assert result == dict(files=n, bytes=sum(r[1] for r in expected),
                          duplicates=n-len({r[2] for r in expected}),
                          largest=max(r[1] for r in expected),
                          extensions=Counter(r[0].split(".")[-1] for r in expected), hits=0)
    assert json.loads((path / "cache.json").read_text()) == {
        name: [size, 1700000000, d] for name, size, d in expected}
