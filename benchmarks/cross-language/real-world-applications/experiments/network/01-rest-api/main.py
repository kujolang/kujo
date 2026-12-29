import json
import sqlite3
from contextlib import contextmanager
from queue import Empty, SimpleQueue
from threading import BoundedSemaphore
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

# Lease exclusive connections to request threads, allocating on first use.
slots = BoundedSemaphore(4)
idle = SimpleQueue()


@contextmanager
def connection():
    if not slots.acquire(timeout=10):
        raise TimeoutError("database busy")
    try:
        try:
            db = idle.get_nowait()
        except Empty:
            db = sqlite3.connect("stock.db", isolation_level=None, timeout=10,
                                 check_same_thread=False)
            db.row_factory = sqlite3.Row
        try:
            yield db
        except BaseException:
            db.close()  # SQLite rolls back any pending changes on close.
            raise
        else:
            idle.put(db)
    finally:
        slots.release()


def close_pool():
    while True:
        try:
            idle.get_nowait().close()
        except Empty:
            return



def insert_all(db, rows):
    if not isinstance(rows, list) or not 1 <= len(rows) <= 100:
        raise ValueError()
    db.execute("BEGIN IMMEDIATE")
    for row in rows:
        if (not isinstance(row, dict)
                or any(type(row[k]) is not int or row[k] < 1 for k in ("id", "group_id", "qty"))
                or row["group_id"] > 4 or not isinstance(row["name"], str) or not row["name"]):
            raise ValueError()
        if not db.execute("INSERT OR IGNORE INTO stock VALUES(:id,:group_id,:name,:qty)", row).rowcount:
            db.rollback()
            return 409, {"error": "duplicate"}
    db.commit()
    return 201, {"changed": len(rows)}


def dispatch(db, verb, path, data):
    if path == "/summary":
        return 200, list(map(dict, db.execute(
            "SELECT group_id,sum(qty) AS units FROM stock GROUP BY group_id ORDER BY group_id")))
    if path == "/list":
        if (type(data["offset"]) is not int or data["offset"] < 0
                or type(data["group_id"]) is not int or not isinstance(data["search"], str)):
            raise ValueError()
        return 200, list(map(dict, db.execute(
            "SELECT * FROM stock WHERE group_id=? AND name LIKE ? ORDER BY qty DESC,id LIMIT 10 OFFSET ?",
            (data["group_id"], "%" + data["search"] + "%", data["offset"]))))
    if verb == "POST":
        return insert_all(db, [data] if path == "/stock" else data)
    id_ = int(path.split("/")[-1])
    if verb == "GET":
        row = db.execute("SELECT * FROM stock WHERE id=?", (id_,)).fetchone()
        if row:
            return 200, dict(row)
    elif verb == "DELETE":
        if db.execute("DELETE FROM stock WHERE id=?", (id_,)).rowcount:
            return 200, {"changed": 1}
    else:
        if type(data["qty"]) is not int or data["qty"] <= 0:
            raise ValueError()
        if db.execute("UPDATE stock SET qty=? WHERE id=?", (data["qty"], id_)).rowcount:
            return 200, {"changed": 1}
    return 404, {"error": "missing"}


class Handler(BaseHTTPRequestHandler):
    def handle_request(self):
        if self.path == "/stop":
            self.server.shutdown()
            return
        if self.path == "/health":
            code, response = 200, {"ok": 1}
        else:
            try:
                with connection() as db:
                    db.execute("PRAGMA foreign_keys=ON")
                    db.execute("PRAGMA synchronous=FULL")
                    raw = self.rfile.read(int(self.headers.get("Content-Length", 0)))
                    data = json.loads(raw) if raw else None
                    code, response = dispatch(db, self.command, self.path, data)
            except (TypeError, ValueError, KeyError):
                code, response = 400, {"error": "invalid"}
        body = json.dumps(response, separators=(",", ":")).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    do_GET = do_POST = do_PUT = do_DELETE = handle_request

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    ThreadingHTTPServer.request_queue_size = 256
    with ThreadingHTTPServer(("127.0.0.1", int(Path("port").read_text())), Handler) as server:
        server.serve_forever(poll_interval=0.002)
    close_pool()
