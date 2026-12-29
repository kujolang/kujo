"""Materialize and verify eight source states without modifying measured files."""
import difflib
import hashlib
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

APP = Path(__file__).resolve().parents[1]
STAGES = ["seed", "bulk discount", "customer region", "schema upgrade",
          "regional report", "tax rounding", "extract discounts", "legacy region"]


def source(ext, stage):
    files = {p.stem: p.read_text() for p in APP.glob("*." + ext)
             if p.stem != "case" and not p.name.startswith("test_")}

    def replace(module, before, after=""):
        if files[module].count(before) != 1:
            raise ValueError(f"stage drift at {module} {before}")
        files[module] = files[module].replace(before, after)

    # Reverse the prescribed edits so that the last version is the measured source.
    py = ext == "py"
    if stage < 7:
        del files["customers"]
        replace("main", "from customers import migrate\n")
        replace("main", 'shop["customers"] = migrate(shop["customers"])\n')
    if stage < 5:
        replace("taxes", " + 50")
    if stage < 4:
        del files["reports"]
        replace("main", "from reports import regional_sales\n")
        replace("main", ',\n                      sales=regional_sales(invoices)'
                if py else ',"sales":regional_sales(invoices)')
    if stage < 3:
        replace("main", 'shop["schema"] = 2\n')
    if stage < 2:
        replace("invoices", 'buyer["region"], ' if py else 'buyer["region"],')
    if not stage:
        replace("discounts", "15 if units >= 5 else " if py else
                "if units >= 5 { percent = 15 }\n    else ")
    if stage < 6:
        files["products"] += "\n\n" + files.pop("discounts")
        replace("main", "from discounts import subtotal\n")
        replace("main", "from products import price", "from products import price, subtotal")
    return {name + "." + ext: text for name, text in files.items()}


def changes(old, new):
    added = removed = 0
    changed = sorted(k for k in old.keys() | new.keys() if old.get(k) != new.get(k))
    for name in changed:
        for line in difflib.ndiff(old.get(name, "").splitlines(), new.get(name, "").splitlines()):
            added += line.startswith("+ ")
            removed += line.startswith("- ")
    return dict(files=changed, added=added, removed=removed,
                bytes_delta=sum(len(s.encode()) for s in new.values())
                - sum(len(s.encode()) for s in old.values()))


def accept(stage, ext, folder, legacy=False):
    buyer = {"name": "Jo", "vip": True}
    if stage >= 2 and not legacy:
        buyer["region"] = "west"
    shop = {"schema": 1, "rate": 7, "customers": {"A": buyer},
            "products": {"B": {"cents": 105, "stock": 10}}}
    orders = [[1, "A", "B", 5], [2, "A", "B", 1], [3, "A", "B", 7]]
    path = folder / ("legacy" if legacy else "current")
    path.mkdir()
    (path / "shop.json").write_text(json.dumps(shop))
    (path / "orders.json").write_text(json.dumps(orders))
    runner = ([sys.executable, "-B"] if ext == "py" else
              [str(Path(os.environ["KUJO_BIN"]).resolve()), "run"])
    result = subprocess.run(runner + [str(folder / ("main." + ext))],
                            cwd=path, capture_output=True, text=True, timeout=20)
    if result.returncode or result.stderr:
        raise RuntimeError(result.stderr)
    # 525 gross yields 473 VIP or 447 bulk. 105 gross yields 95 VIP.
    # 7% of 95 cents is 6.65 cents, exposing the seeded truncation.
    region = "local" if legacy else "west"
    fields = [region] if stage >= 2 else []
    net, tax = (447, 31) if stage else (473, 33)
    other_tax = 7 if stage >= 5 else 6
    invoices = [[1, "Jo", *fields, net, tax, net+tax],
                [2, "Jo", *fields, 95, other_tax, 95+other_tax]]
    expected = {"issued": 2, "rejected": 1}
    if stage >= 4:
        expected["sales"] = {region: net + tax + 95 + other_tax}
    if stage >= 3:
        shop["schema"] = 2
    if legacy:
        buyer["region"] = "local"
    shop["products"]["B"]["stock"] = 4
    assert json.loads(result.stdout) == expected
    assert json.loads((path / "ledger.json").read_text()) == shop
    assert json.loads((path / "invoices.json").read_text()) == invoices
    assert json.loads((path / "audit.json").read_text()) == [
        [1, "issued"], [2, "issued"], [3, "rejected"]]


def run(root):
    records = []
    for ext in ("kujo", "py"):
        old = None
        for number, name in enumerate(STAGES):
            folder = root / ext / str(number)
            folder.mkdir(parents=True)
            new = source(ext, number)
            for filename, text in new.items():
                (folder / filename).write_text(text)
            accept(number, ext, folder)
            if number == 7:
                accept(number, ext, folder, legacy=True)
            digest = hashlib.sha256(json.dumps(new, sort_keys=True).encode()).hexdigest()
            records.append(dict(language=ext, stage=number, task=name, source=digest,
                                diff=changes(old, new) if old else None, passed=True))
            old = new
    print(json.dumps(records, indent=2))


if __name__ == "__main__":
    if not __debug__:
        sys.exit("assertions required")
    if len(sys.argv) == 2:
        run(Path(sys.argv[1]).resolve())
    else:
        with tempfile.TemporaryDirectory() as tmp:
            run(Path(tmp))
