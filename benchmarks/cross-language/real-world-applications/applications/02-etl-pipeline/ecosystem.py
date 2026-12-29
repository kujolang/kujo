"""Track B. Parse and join with pandas, preserve SQLite transaction semantics."""
import csv
import json
import sqlite3
from pathlib import Path

import pandas as pd

catalog = json.loads(Path("catalog.json").read_text())
db = sqlite3.connect("sales.db")
db.execute("begin")
db.execute("create table sales(id integer primary key,name text,day text,cents integer)")
db.execute("create table rejects(pos integer primary key,reason text)")


def orders():
    with pd.read_csv("orders.csv", header=None, dtype=str, na_filter=False,
                     chunksize=4096) as reader:
        yield from reader
    with pd.read_json("orders.jsonl", lines=True, dtype=False,
                      convert_dates=False, chunksize=4096) as reader:
        yield from reader


source = orders()
if catalog["mode"] == "memory":
    source = list(source)
offset = 0
for batch in source:
    batch.columns = ["ident", "customer", "product", "units", "time", "status"]
    batch.index = range(offset, offset + len(batch))
    offset += len(batch)
    valid = batch.units.str.isdigit()
    db.executemany("insert into rejects values(?, 'invalid')",
                   ((i,) for i in batch.index[~valid]))
    paid = batch[valid & batch.status.eq("paid")]
    sales = pd.DataFrame({
        "id": paid.ident.astype("int64"),
        "name": paid.customer.map(catalog["customers"]),
        "day": paid.time.str.slice(0, 10).str.replace("/", "-", regex=False),
        "cents": paid.units.astype("int64") * paid["product"].map(catalog["products"]),
    })
    # The primary key also covers duplicates crossing format and chunk boundaries.
    for pos, ident, name, day, cents in sales.itertuples(name=None):
        if not db.execute("insert or ignore into sales values(?,?,?,?)",
                          (ident, name, day, cents)).rowcount:
            db.execute("insert into rejects values(?, 'duplicate')", (pos,))
db.commit()
with open("sales.csv", "w", newline="") as f:
    out = csv.writer(f)
    out.writerow(["cents", "day", "id", "name"])
    out.writerows(db.execute("select cents,day,id,name from sales order by id"))
summary = {"loaded": db.execute("select count(*) from sales").fetchone()[0],
           "rejected": db.execute("select count(*) from rejects").fetchone()[0],
           "totals": dict(db.execute("select name,sum(cents) from sales group by name"))}
db.close()
Path("summary.json").write_text(json.dumps(summary))
print(json.dumps(summary))
