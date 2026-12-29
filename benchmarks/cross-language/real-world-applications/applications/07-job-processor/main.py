import hashlib
import json
import sqlite3
import sys
import time
from pathlib import Path


def execute_job(item, payload):
    data = json.loads(payload)
    mode = item % 5
    if mode == 0:
        return json.dumps({"sku": data["name"]}, separators=(",", ":"))
    if mode == 1:
        return hashlib.sha256(Path("invoice.txt").read_text().encode()).hexdigest()
    if mode == 2:
        return str(data["a"] + data["b"])
    if mode == 3:
        return f'{data["name"]}: {data["a"] * data["b"]}'
    time.sleep(.001)
    return data["name"]


db = sqlite3.connect("jobs.db", isolation_level=None, timeout=30)
db.execute("PRAGMA synchronous=FULL")
arg = sys.argv[1]
if arg == "submit":
    db.execute("BEGIN IMMEDIATE")
    db.execute("INSERT OR IGNORE INTO jobs(id,payload,priority,due) SELECT id,payload,id%7,id%4 FROM inbox")
    db.execute("UPDATE jobs SET state='cancelled' WHERE id%101=0 AND state='queued'")
    db.commit()
    print(json.dumps(dict(submitted=db.execute("SELECT count(*) FROM jobs").fetchone()[0])))
elif arg == "recover":
    db.execute("BEGIN IMMEDIATE")
    count = db.execute("UPDATE jobs SET state='queued',owner=NULL WHERE state='running'").rowcount
    db.execute("UPDATE workers SET stopped=1")
    db.commit()
    print(json.dumps(dict(recovered=count)))
else:
    db.execute("INSERT INTO workers(name) VALUES(?)", (arg,))
    done = tick = 0
    while True:
        db.execute("BEGIN IMMEDIATE")
        batch = db.execute("""UPDATE jobs SET state='running',owner=? WHERE id IN
            (SELECT id FROM jobs WHERE state='queued' AND due<=? ORDER BY priority DESC,id LIMIT 32)
            RETURNING id,payload,attempts""", (arg, tick)).fetchall()
        db.commit()
        if arg == "interrupt":
            print(json.dumps(dict(claimed=len(batch))))
            sys.exit(0)
        tick += 1
        if not batch:
            if not db.execute("SELECT count(*) FROM jobs WHERE state='queued'").fetchone()[0]:
                break
            continue
        updates = []
        for item, payload, attempts in batch:
            if item % 17 == 0 or (item % 11 == 0 and not attempts):
                state, output = ("dead" if attempts >= 2 else "queued"), ""
            else:
                state, output = "complete", execute_job(item, payload)
            updates.append((state, output, tick+1, item, arg))
        db.execute("BEGIN IMMEDIATE")
        db.executemany("""UPDATE jobs SET state=?,output=?,due=?,attempts=attempts+1
            WHERE id=? AND owner=? AND state='running'""", updates)
        done += len(batch)
        db.execute("UPDATE workers SET progress=? WHERE name=?", (done, arg))
        db.commit()
    db.execute("UPDATE workers SET stopped=1 WHERE name=?", (arg,))
    print(json.dumps(dict(attempts=done)))
db.close()
