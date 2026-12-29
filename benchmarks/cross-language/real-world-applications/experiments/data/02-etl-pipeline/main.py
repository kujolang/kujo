import csv
import json
import sqlite3
from pathlib import Path


def orders():
    with open("orders.csv", newline="") as f:
        yield from csv.reader(f)
    with open("orders.jsonl") as f:
        yield from map(json.loads, f)


def ingest(db, source, customers, products):
    # Reuse the cursor and the catalog lookups across the stream.
    execute = db.cursor().execute
    for pos, row in enumerate(source):
        if len(row) != 6 or not row[3].isascii() or not row[3].isdigit():
            execute("insert into rejects values(?, 'invalid')", (pos,))
        elif row[5] == "paid":
            ident, customer, product, units, timestamp, _ = row
            sale = (int(ident), customers[customer], timestamp[:10].replace("/", "-"),
                    int(units) * products[product])
            if not execute("insert into sales values(?,?,?,?) on conflict(id) do nothing", sale).rowcount:
                execute("insert into rejects values(?, 'duplicate')", (pos,))


catalog = json.loads(Path("catalog.json").read_text())
db = sqlite3.connect("sales.db")
db.execute("begin")
db.execute("create table sales(id integer primary key,name text not null,day text,cents integer not null check(typeof(cents)='integer'))")
db.execute("create table rejects(pos integer primary key,reason text)")
source = list(orders()) if catalog["mode"] == "memory" else orders()
ingest(db, source, catalog["customers"], catalog["products"])
db.commit()
with open("sales.csv", "w", newline="") as f:
    out = csv.writer(f)
    out.writerow(["cents", "day", "id", "name"])
    out.writerows(db.execute("select cents,day,id,name from sales order by id"))
summary = {"loaded": db.execute("select count(*) from sales").fetchone()[0],
           "rejected": db.execute("select count(*) from rejects").fetchone()[0],
           "totals": dict(db.execute("select name,sum(cents) from sales group by name"))}
db.close()
text = json.dumps(summary)
Path("summary.json").write_text(text)
print(text)
