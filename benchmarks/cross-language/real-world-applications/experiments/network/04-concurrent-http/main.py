import json
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
from http.client import HTTPConnection, HTTPException
from pathlib import Path

port = int(Path("port").read_text())
config = json.loads(Path("config.json").read_text())


def page(item, number):
    for attempt in range(2):
        try:
            with closing(HTTPConnection("127.0.0.1", port, timeout=1)) as client:
                client.request("GET", f"/{item}/{number}/{attempt}")
                response = client.getresponse()
                if response.status == 404:
                    return -1, attempt
                if response.status == 200:
                    try:
                        data = json.loads(response.read(65536))
                        if (
                            data["id"] == item
                            and data["page"] == number
                            and type(data["value"]) is int
                        ):
                            return data["value"], attempt
                    except (ValueError, KeyError, TypeError):
                        pass
                    return -1, attempt
        except (OSError, HTTPException):
            pass
        if not attempt:
            time.sleep(0.002)
    return -1, 1


def fetch(item):
    start = time.monotonic_ns()
    first, retries = page(item, 1)
    if first < 0:
        return first, retries, time.monotonic_ns() - start
    second, additional = page(item, 2)
    return (
        (first + second if second >= 0 else -1),
        retries + additional,
        time.monotonic_ns() - start,
    )


def collect(first, end):
    durations = []
    subtotal = retries = failed = 0
    for item in range(first, end):
        value, attempts, duration = fetch(item)
        durations.append(duration)
        retries += attempts
        if value < 0:
            failed += 1
        else:
            subtotal += value
    return durations, subtotal, retries, failed


timings = []
total = retries = failed = 0
count = config["count"]
workers = min(config["limit"], count)
with ThreadPoolExecutor(workers) as pool:
    jobs = [
        pool.submit(collect, i * count // workers, (i + 1) * count // workers)
        for i in range(workers)
    ]
    for job in jobs:
        durations, subtotal, attempts, errors = job.result()
        timings.extend(durations)
        total += subtotal
        retries += attempts
        failed += errors
print(json.dumps(dict(ns=timings, failed=failed, total=total, retries=retries)))
