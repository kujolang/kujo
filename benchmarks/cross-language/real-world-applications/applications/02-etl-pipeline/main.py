import csv
import json
import sqlite3
from pathlib import Path

catalog = json.loads(Path("catalog.json").read_text())
db = sqlite3.connect("sales.db")
db.execute("begin")
db.execute("create table sales(id integer primary key,name text,day text,cents integer)")
db.execute("create table rejects(pos integer primary key,reason text)")


def orders():
    with open("orders.csv") as f:
        yield from csv.reader(f)
    with open("orders.jsonl") as f:
        yield from map(json.loads, f)


source = orders()
if catalog["mode"] == "memory":
    source = list(source)
for pos, row in enumerate(source):
    if len(row) != 6 or not row[3].isdigit():
        db.execute("insert into rejects values(?, 'invalid')", (pos,))
    elif row[5] == "paid":
        ident, customer, product, units, timestamp, _ = row
        day = timestamp.split("T")[0].replace("/", "-")
        sale = int(ident), catalog["customers"][customer], day, int(units) * catalog["products"][product]
        if not db.execute("insert or ignore into sales values(?,?,?,?)", sale).rowcount:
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
