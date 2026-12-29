from contextlib import closing
import csv
import json
import sqlite3
from collections import Counter

sizes = [10000, 100000, 1000000]


def prepare(path, n, c):
    catalog = {"customers": {str(i): f"José {i}" for i in range(37)},
               "products": {str(i): 199 + i for i in range(13)}, "mode": "stream"}
    (path / "catalog.json").write_text(json.dumps(catalog))
    with (path / "orders.csv").open("w") as a, (path / "orders.jsonl").open("w") as b:
        writer = csv.writer(a)
        for i in range(n):
            row = list(map(str, (i - int(i % 41 == 1), i % 37, i % 13,
                                 "" if i % 31 == 0 else (i % 5) + 1,
                                 f"2026/07/{i%28+1:02}T09:00:00", "void" if i % 11 == 0 else "paid")))
            if i % 97 == 0:
                row[3] = "bad"
            if i < n // 2:
                writer.writerow(row)
            else:
                b.write(json.dumps(row) + "\n")


def validate(path, n, c, result):
    totals = Counter()
    seen = set()
    rejects = []
    with closing(sqlite3.connect(path / "sales.db")) as db, (path / "sales.csv").open() as f:
        sql = iter(db.execute("select id,name,day,cents from sales order by id"))
        rows = csv.reader(f)
        assert next(rows) == ["cents", "day", "id", "name"]
        for i in range(n):
            ident = i - int(i % 41 == 1)
            if i % 97 == 0 or i % 31 == 0:
                rejects.append((i, "invalid"))
            elif i % 11:
                if ident in seen:
                    rejects.append((i, "duplicate"))
                    continue
                seen.add(ident)
                name = f"José {i % 37}"
                cents = (199 + i % 13) * (i % 5 + 1)
                day = f"2026-07-{i%28+1:02}"
                assert next(sql) == (ident, name, day, cents)
                assert next(rows) == [str(cents), day, str(ident), name]
                totals[name] += cents
        assert next(sql, None) is None and next(rows, None) is None
        assert db.execute("select * from rejects order by pos").fetchall() == rejects
    expected = {"loaded": len(seen), "rejected": len(rejects), "totals": totals}
    assert result == expected == json.loads((path / "summary.json").read_text())
