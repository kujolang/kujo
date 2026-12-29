import json
import math
import threading
import time
from collections import Counter
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler

sizes = [100, 1000, 10000]


def prepare(path, n, c):
    (path / "config.json").write_text(json.dumps(dict(count=n, limit=c)))


class Fixture(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        started = time.monotonic()
        item, page, attempt = key = tuple(map(int, self.path[1:].split("/")))
        mode = item % 20
        with self.server.lock:
            self.server.seen[key] += 1
            self.server.active += 1
            self.server.peak = max(self.server.peak, self.server.active)
        try:
            status = 200
            if page == 1 and not attempt:
                status = {1: 404, 2: 429, 3: 500}.get(mode, 200)
                if mode == 5:
                    return
                if item == 999:
                    time.sleep(1.25)
                if mode in (6, 7):
                    time.sleep(0.005 if mode == 6 else (item % 7) * 0.001)
            body = (
                b"{"
                if mode == 4
                else json.dumps(
                    dict(
                        id=item,
                        page=page,
                        value=item * page,
                        padding="a" * (32768 if mode == 8 else 8),
                    )
                ).encode()
            )
            self.send_response(status)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        except (ConnectionResetError, BrokenPipeError):
            pass
        finally:
            with self.server.lock:
                self.server.active -= 1
                self.server.times.append(1000 * (time.monotonic() - started))


class Server(ThreadingHTTPServer):
    request_queue_size = 256
    daemon_threads = False


def run(path, n, c, command, measure):
    with Server(("127.0.0.1", 0), Fixture) as server:
        server.lock, server.seen = threading.Lock(), Counter()
        server.times = []
        server.peak = server.active = 0
        (path / "port").write_text(str(server.server_port))
        thread = threading.Thread(target=server.serve_forever, args=(0.01,))
        thread.start()
        try:
            result = measure(command)
        finally:
            server.shutdown()
            thread.join()
    expected = Counter((i, 1, 0) for i in range(n))
    expected.update((i, 1, 1) for i in range(n) if i % 20 in (2, 3, 5) or i == 999)
    expected.update((i, 2, 0) for i in range(n) if i % 20 not in (1, 4))
    if server.seen != expected or server.active:
        raise ValueError((server.seen - expected, expected - server.seen))
    result["metrics"] = dict(
        requests=len(expected),
        peak_handlers=server.peak,
        successes=n - result["failed"],
    )
    times = sorted(result.pop("ns"))
    if len(times) != n or any(type(v) not in (int, float) or not math.isfinite(v) or v <= 0 for v in times):
        raise ValueError("item durations")
    for q in (50, 90, 95, 99):
        result["metrics"][f"p{q}_ms"] = times[math.ceil(q * n / 100) - 1] / 1e6
        result["metrics"][f"fixture_p{q}_ms"] = sorted(server.times)[
            math.ceil(q * len(server.times) / 100) - 1
        ]
    return result


def validate(path, n, c, result):
    good = [i for i in range(n) if i % 20 not in (1, 4)]
    if (result["failed"], result["total"], result["retries"]) != (
        n - len(good),
        3 * sum(good),
        sum(i % 20 in (2, 3, 5) or i == 999 for i in range(n)),
    ):
        raise ValueError(result)
