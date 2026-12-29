from collections import Counter
import hashlib
import json
import math
import os
import socket
import sqlite3
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
from http.client import HTTPConnection, RemoteDisconnected

sizes = [1000, 10000, 100000]


def prepare(path, n, c):
    (path / "catalog.txt").write_text("Gear\n" * 4096)
    (path / "settings.json").write_text('{"version":1}')
    with closing(sqlite3.connect(path / "state.db")) as db:
        db.execute(
            "CREATE TABLE items(id INTEGER PRIMARY KEY,price INTEGER,orders INTEGER DEFAULT 0)"
        )
        db.executemany(
            "INSERT INTO items(id,price) VALUES(?,?)",
            ((i, 7 * i) for i in range(1, n + 1)),
        )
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
            client.request(
                method,
                route,
                json.dumps(body).encode() if body is not None else None,
                {"Content-Type": "application/json", "Connection": "close"},
            )
            res = client.getresponse()
            value = json.loads(res.read())
            if (res.status, value) != (code, expected):
                raise ValueError((route, res.status, value, code, expected))
        return (time.monotonic() - start) * 1000

    return request


def ready(proc, request):
    start = time.monotonic()
    while True:
        try:
            request(("GET", "/health", None, 200, {"ok": 1}))
            return (time.monotonic() - start) * 1000
        except ConnectionRefusedError:
            if proc.poll() is not None or time.monotonic() - start > 5:
                raise
            time.sleep(0.002)


def stop(request):
    try:
        request(("POST", "/stop", None, 200, {}))
    except RemoteDisconnected:
        return
    raise ValueError("Shutdown must close the socket")


def metrics(samples, seconds):
    times = sorted(samples)
    return dict(
        requests=len(times),
        rps=len(times) / seconds,
        max_ms=times[-1],
        **{
            f"p{q}_ms": times[math.ceil(len(times) * q / 100) - 1]
            for q in (50, 90, 95, 99)
        },
    )


def snapshot(pid, path):
    out = {"database_bytes": (path / "state.db").stat().st_size}

    def read(*cmd):
        return subprocess.check_output(
            cmd, timeout=2, text=True, stderr=subprocess.DEVNULL
        )

    try:
        rss, cpu = read("ps", "-p", str(pid), "-o", "rss=,pcpu=").split()
        out.update(rss_kib=int(rss), cpu_pct=float(cpu))
        listing = read(
            "ps",
            "-M" if sys.platform == "darwin" else "-L",
            "-p",
            str(pid),
            "-o",
            "pid=",
        )
        out["threads"] = len(listing.splitlines())
        files = read("lsof", "-nP", "-a", "-p", str(pid), "-FftT").splitlines()
        out["fd"] = sum(line.startswith("f") and line[1:].isdigit() for line in files)
        out["connections"] = files.count("TST=ESTABLISHED")
    except (OSError, ValueError, subprocess.SubprocessError):
        pass
    return out


def run(path, n, c, command, measure):
    request = endpoint(path)
    seconds = int(os.environ.get("RWA_SECONDS", 0))
    digest = hashlib.sha256((path / "catalog.txt").read_bytes()).hexdigest()
    payload = "x" * 65536
    calls = [
        ("GET", "/health", None, 200, {"ok": 1}),
        ("GET", "/record", None, 200, {"id": 1, "price": 7}),
        ("POST", "/order", {"qty": 2}, 200, {"changed": 1}),
        ("GET", "/cache", None, 200, {"digest": digest}),
        ("GET", "/file", None, 200, {"digest": digest}),
        ("GET", "/report", None, 200, {"total": 7 * n * (n + 1) // 2}),
        ("POST", "/reload", None, 200, {"version": 2}),
        (
            "POST",
            "/payload",
            {"content": payload},
            200,
            {"digest": hashlib.sha256(payload.encode()).hexdigest()},
        ),
    ]

    def driver(proc):
        startup = ready(proc, request)
        temp = path / "new.json"
        temp.write_text('{"version":2}')
        temp.replace(path / "settings.json")
        series, chunk, histogram = [], [], Counter()
        maximum = 0
        with ThreadPoolExecutor(c) as pool:
            list(pool.map(request, calls))
            start = previous = time.monotonic()
            next_interval = 5
            while True:
                elapsed = time.monotonic() - start
                batch = calls * (4 if not seconds or elapsed % 30 < 10 else 1)
                chunk.extend(pool.map(request, batch))
                if seconds and elapsed % 30 >= 25:
                    time.sleep(0.2)
                now = time.monotonic()
                finished = now - start >= seconds
                if now - start >= next_interval or finished:
                    series.append(
                        dict(
                            snapshot(proc.pid, path),
                            elapsed_s=now - start,
                            **metrics(chunk, now - previous),
                        )
                    )
                    maximum = max(maximum, max(chunk))
                    histogram.update(math.ceil(ms * 100) for ms in chunk)
                    chunk.clear()
                    next_interval += 5
                    previous = now
                if finished:
                    break
        stop(request)
        count = sum(histogram.values())
        overall = dict(
            requests=count,
            rps=count / (now - start),
            max_ms=maximum,
            startup_ms=startup,
            elapsed_s=now - start,
        )
        seen = 0
        for bucket, frequency in sorted(histogram.items()):
            seen += frequency
            for q in (50, 90, 95, 99):
                if seen >= math.ceil(count * q / 100):
                    overall.setdefault(f"p{q}_ms", bucket / 100)
        return {"intervals": series, "metrics": overall}

    return measure(command, driver)


def validate(path, n, c, result):
    requests = result["metrics"]["requests"]
    if (
        requests < 8
        or requests % 8
        or requests != sum(s["requests"] for s in result["intervals"])
    ):
        raise ValueError("request count")
    with closing(sqlite3.connect(path / "state.db")) as db:
        rows = db.execute("SELECT * FROM items ORDER BY id")
        for i in range(1, n + 1):
            if next(rows) != (i, 7 * i, 2 * (requests // 8 + 1) if i == 1 else 0):
                raise ValueError(i)
        if next(rows, None):
            raise ValueError("extra row")
