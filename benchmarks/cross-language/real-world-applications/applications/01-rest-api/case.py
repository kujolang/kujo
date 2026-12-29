import json
import math
import socket
import sqlite3
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
from http.client import HTTPConnection, RemoteDisconnected

sizes = [1000, 10000, 100000]


def row(i):
    return dict(id=i, group_id=i % 4 + 1, name=f"Gear-{i}", qty=i % 37 + 1)


def prepare(path, n, c):
    with closing(sqlite3.connect(path / "stock.db")) as db:
        db.executescript("""
            CREATE TABLE category(id INTEGER PRIMARY KEY);
            INSERT INTO category VALUES(1),(2),(3),(4);
            CREATE TABLE stock(id INTEGER PRIMARY KEY,group_id INTEGER REFERENCES category(id),
                name TEXT NOT NULL,qty INTEGER CHECK(qty>0));
            CREATE INDEX pages ON stock(group_id,qty DESC,id);
        """)
        db.executemany("INSERT INTO stock VALUES(:id,:group_id,:name,:qty)", (row(i) for i in range(1, n+1)))
        db.commit()


def endpoint(path):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
        (path / "port").write_text(str(port))

    def request(spec):
        method, route, body, code, expected = spec
        start = time.monotonic()
        with closing(HTTPConnection("127.0.0.1", port, timeout=15)) as client:
            client.request(method, route, json.dumps(body).encode() if body is not None else None,
                           {"Content-Type": "application/json", "Connection": "close"})
            res = client.getresponse()
            value = json.loads(res.read())
            if (res.status, value) != (code, expected):
                raise ValueError((route, res.status, value, code, expected))
        return (time.monotonic() - start)*1000
    return request


def ready(proc, request):
    start = time.monotonic()
    while True:
        try:
            request(("GET", "/health", None, 200, {"ok": 1}))
            return (time.monotonic() - start)*1000
        except ConnectionRefusedError:
            if proc.poll() is not None or time.monotonic() - start > 30:
                raise
            time.sleep(.002)


def stop(request):
    try:
        request(("POST", "/stop", None, 200, {}))
    except RemoteDisconnected:
        return
    # A graceful ASGI shutdown sends the validated JSON acknowledgement first.


def metrics(samples, seconds):
    times = sorted(samples)
    return dict(requests=len(times), rps=len(times)/seconds, max_ms=times[-1],
                **{f"p{q}_ms": times[math.ceil(len(times)*q/100)-1] for q in (50, 90, 95, 99)})


def run(path, n, c, command, measure):
    request = endpoint(path)
    groups = [[row(i) for i in range(g, n+1, 4)] for g in (4, 1, 2, 3)]
    totals = [dict(group_id=k+1, units=sum(r["qty"] for r in group)) for k, group in enumerate(groups)]
    page = sorted(groups[0], key=lambda r: -r["qty"])[5:15]
    calls = [("GET", f"/stock/{i}", None, 200, row(i)) for i in range(1, 33)]
    calls += [("GET", "/summary", None, 200, totals),
              ("POST", "/list", dict(offset=5, group_id=1, search="ear"), 200, page)] * 8
    changes = [("POST", "/stock", row(i), 201, {"changed": 1}) for i in range(n+1, n+17)]
    checks = [
        ("POST", "/bulk", [row(n+19), row(1)], 409, {"error": "duplicate"}),
        ("GET", f"/stock/{n+19}", None, 404, {"error": "missing"}),
        ("POST", "/stock", {}, 400, {"error": "invalid"}),
        ("POST", "/bulk", [row(n+17), row(n+18)], 201, {"changed": 2}),
        ("PUT", "/stock/1", {"qty": 71}, 200, {"changed": 1}),
        ("DELETE", "/stock/2", None, 200, {"changed": 1})]

    profile=(path/"profile").read_text() if (path/"profile").exists() else "default"
    # Keep the same 16 distinct creates in every profile. Write pressure
    # comes from independent updates to records already in the fixture.
    if profile=="read":calls=calls[:24]*2
    if profile=="pagination":calls=[calls[-1]]*48
    if profile=="aggregation":calls=[calls[-2]]*48
    if profile=="write":
        calls=[("PUT",f"/stock/{i}",{"qty":71},200,{"changed":1}) for i in range(3,51)]

    def driver(proc):
        startup = ready(proc, request)
        with ThreadPoolExecutor(c) as pool:
            start = time.monotonic()
            times = list(pool.map(request, calls)) + list(pool.map(request, changes))
            elapsed = time.monotonic() - start
        for spec in checks:
            request(spec)
        stop(request)
        return {"checks": len(checks), "metrics": dict(metrics(times, elapsed), startup_ms=startup)}
    return measure(command, driver)


def validate(path, n, c, result):
    if result["checks"] != 6 or result["metrics"]["requests"] != 64:
        raise ValueError(result)
    with closing(sqlite3.connect(path / "stock.db")) as db:
        if db.execute("PRAGMA foreign_key_check").fetchall():
            raise ValueError("foreign key")
        rows = db.execute("SELECT * FROM stock ORDER BY id")
        for i in range(1, n+19):
            if i == 2:
                continue
            expected = row(i)
            if i == 1 or (3<=i<=50 and (path/"profile").exists() and (path/"profile").read_text()=="write"):
                expected["qty"] = 71
            if next(rows) != tuple(expected.values()):
                raise ValueError(i)
        if next(rows, None):
            raise ValueError("extra rows")
