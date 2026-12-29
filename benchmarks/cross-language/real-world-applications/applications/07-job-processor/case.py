import hashlib
import json
import sqlite3
import time
from contextlib import closing
from concurrent.futures import ThreadPoolExecutor

sizes = [1000, 10000, 100000]


def prepare(path, n, c):
    if c > 16:
        raise ValueError("16 worker maximum")
    (path / "invoice.txt").write_text("Invoice line\n"*500)
    with closing(sqlite3.connect(path / "jobs.db")) as db:
        db.executescript("""
            CREATE TABLE inbox(id INTEGER,payload TEXT);
            CREATE TABLE workers(name TEXT PRIMARY KEY,progress INTEGER DEFAULT 0,stopped INTEGER DEFAULT 0);
            CREATE TABLE jobs(id INTEGER PRIMARY KEY,payload TEXT,priority INTEGER,due INTEGER,
                state TEXT DEFAULT 'queued',owner TEXT,attempts INTEGER DEFAULT 0,output TEXT DEFAULT '');
            CREATE INDEX ready ON jobs(state,priority DESC,id,due);
        """)
        db.executemany("INSERT INTO inbox VALUES(?,?)",
                       ((i, json.dumps(dict(name=f"Item{i}", a=i, b=7))) for i in range(1, n+1)))
        db.execute("INSERT INTO inbox SELECT * FROM inbox WHERE id%3=0")
        db.commit()


def run(path, n, c, command, measure):
    start = time.monotonic()
    result = measure([*command, "submit"])
    submitted = time.monotonic()
    with ThreadPoolExecutor(c) as pool:
        results = list(pool.map(lambda j: measure([*command, str(j)]), range(c)))
    elapsed = time.monotonic()-submitted
    result["attempts"] = sum(r["attempts"] for r in results)
    result["metrics"] = dict(submitted_s=n/(submitted-start), drained_s=n/elapsed,
                             database_bytes=(path / "jobs.db").stat().st_size)
    return result


def validate(path, n, c, result):
    digest = hashlib.sha256((path / "invoice.txt").read_bytes()).hexdigest()
    with closing(sqlite3.connect(path / "jobs.db")) as db:
        workers = db.execute("SELECT count(*),sum(progress),sum(stopped) FROM workers").fetchone()
        rows = db.execute("SELECT id,state,attempts,output FROM jobs ORDER BY id")
        count = 0
        for i in range(1, n+1):
            if i % 101 == 0:
                expected = (i, "cancelled", 0, "")
            elif i % 17 == 0:
                expected = (i, "dead", 3, "")
            else:
                value = ['{"sku":"Item%d"}' % i, digest, str(i+7), f"Item{i}: {7*i}", f"Item{i}"][i % 5]
                expected = (i, "complete", 1+int(i % 11 == 0), value)
            actual = next(rows)
            if actual != expected:
                raise ValueError((actual, expected))
            count += expected[2]
        if next(rows, None) or workers != (c, count, c) or result["submitted"] != n or result["attempts"] != count:
            raise ValueError(result)
