"""Exercise paired candidates using the published independent application oracles."""
import csv
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ORIGINAL = HERE.parents[1] / "applications"
KUJO = Path(os.environ.get("KUJO_BIN", HERE.parents[4] / "target/release/kujo")).resolve()


def file_checks(cmd, path):
    # Both sides of the small-read boundary, links, punctuation, hidden files.
    config = {"root": "root", "cache": True, "include": "[.]bin$", "exclude": "ignore"}
    root = path / "root"
    root.mkdir()
    (root / "ignore.bin").write_bytes(b"omit")
    (root / "skip").symlink_to(root, target_is_directory=True)
    expected = []
    for index, size in enumerate([0, 1, 65536, 65537]):
        item = root / f".h/{index}, alt.bin"
        item.parent.mkdir(exist_ok=True)
        data = bytes([index]) * size
        item.write_bytes(data)
        expected.append([hashlib.sha256(data).hexdigest(), item.relative_to(path).as_posix(), str(size)])
    cfg = path / "config.json"
    cfg.write_text(json.dumps(config))
    report = json.loads(subprocess.check_output(cmd, cwd=path, timeout=30))
    assert report == dict(files=4, bytes=131074, duplicates=0, largest=65537, extensions={"bin": 4}, hits=0)
    with (path / "files.csv").open() as f:
        assert list(csv.reader(f)) == [["digest", "path", "size"], *expected]
    cfg.write_text(json.dumps(dict(config, include="absent")))
    report = json.loads(subprocess.check_output(cmd, cwd=path, timeout=30))
    assert report == dict(files=0, bytes=0, duplicates=0, largest=0, extensions={}, hits=0)
    assert (path / "files.csv").read_text().splitlines() == ["digest,path,size"]


def quote_checks(cmd, path):
    # Customer and SKU pairs have identical concatenations without delimiters.
    shop = {"rate": 10, "schema": 1,
            "products": {"bc": {"stock": 2, "cents": 101}, "c": {"stock": 4, "cents": 200}},
            "customers": {"a": {"name": "A", "vip": False},
                          "ab": {"name": "B", "vip": True, "region": "west"}}}
    orders = [[1, "a", "bc", 1], [2, "ab", "c", 1], [3, "a", "bc", 1],
              [4, "a", "bc", 1], [5, "ab", "c", 3]]
    (path / "shop.json").write_text(json.dumps(shop))
    (path / "orders.json").write_text(json.dumps(orders))
    report = json.loads(subprocess.check_output(cmd, cwd=path, timeout=30))
    assert report == dict(issued=4, rejected=1, sales={"local": 222, "west": 792})
    assert json.loads((path / "invoices.json").read_text()) == [
        [1, "A", "local", 101, 10, 111], [2, "B", "west", 180, 18, 198],
        [3, "A", "local", 101, 10, 111], [5, "B", "west", 540, 54, 594]]
    assert json.loads((path / "audit.json").read_text()) == [
        [1, "issued"], [2, "issued"], [3, "issued"], [4, "rejected"], [5, "issued"]]
    shop["schema"] = 2
    shop["customers"]["a"]["region"] = "local"
    for product in shop["products"].values():
        product["stock"] = 0
    assert json.loads((path / "ledger.json").read_text()) == shop


def check(number, sizes):
    app = next(HERE.glob(number + "-*"))
    spec = importlib.util.spec_from_file_location("case", ORIGINAL / app.name / "case.py")
    case = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(case)
    for cmd in [[KUJO, "run", app / "main.kujo"], [sys.executable, "-B", app / "main.py"]]:
        with tempfile.TemporaryDirectory() as tmp:
            (file_checks if number == '03' else quote_checks)(cmd, Path(tmp))
        for n in sizes:
            with tempfile.TemporaryDirectory() as tmp:
                path = Path(tmp)
                case.prepare(path, n, 1)
                result = subprocess.check_output(cmd, cwd=tmp, timeout=30)
                case.validate(path, n, 1, json.loads(result))
    if number == "03":
        subprocess.run([sys.executable, "-B", ORIGINAL / app.name / "test_cache.py"],
                       cwd=app, env=dict(os.environ, KUJO_BIN=str(KUJO)), timeout=60, check=True)
    print(app.name, "passed")


if __name__ == "__main__":
    check("09", (1, 53, 1000))
    check("03", (1, 75))
