import hashlib
import json
import sqlite3
import threading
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
            db = sqlite3.connect("state.db", isolation_level=None, timeout=10,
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


cache = {}
stop = threading.Event()


def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()


def refresh():
    cache["version"] = json.loads(Path("settings.json").read_text())["version"]
    cache["digest"] = digest(Path("catalog.txt").read_text())


def maintain():
    while not stop.wait(0.5):
        refresh()


def dispatch(path, body):
    if path == "/cache":
        return {"digest": cache["digest"]}
    if path == "/file":
        return {"digest": digest(Path("catalog.txt").read_text())}
    if path == "/reload":
        refresh()
        return {"version": cache["version"]}
    if path == "/payload":
        return {"digest": digest(body["content"])}
    with connection() as db:
        db.execute("PRAGMA synchronous=FULL")
        if path == "/record":
            return dict(db.execute("SELECT id,price FROM items WHERE id=1").fetchone())
        if path == "/report":
            return dict(db.execute("SELECT sum(price) AS total FROM items").fetchone())
        return {
            "changed": db.execute(
                "UPDATE items SET orders=orders+? WHERE id=1", (body["qty"],)
            ).rowcount
        }


class Handler(BaseHTTPRequestHandler):
    def handle_request(self):
        if self.path == "/stop":
            self.server.shutdown()
            return
        if self.path == "/health":
            response = {"ok": 1}
        else:
            raw = self.rfile.read(int(self.headers.get("Content-Length", 0)))
            data = json.loads(raw) if raw else None
            response = dispatch(self.path, data)
        body = json.dumps(response, separators=(",", ":")).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    do_GET = do_POST = handle_request

    def log_message(self, *args):
        pass


refresh()
worker = threading.Thread(target=maintain, daemon=True)
worker.start()
ThreadingHTTPServer.request_queue_size = 256
with ThreadingHTTPServer(
    ("127.0.0.1", int(Path("port").read_text())), Handler
) as server:
    server.serve_forever(poll_interval=0.002)
stop.set()
worker.join()
close_pool()
