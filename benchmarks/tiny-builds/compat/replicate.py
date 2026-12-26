"""Independent Linux runner. No imports from the original timing or fixture code."""
import hashlib
import itertools
import json
import os
from pathlib import Path
import random
import signal
import statistics
import sys
import tempfile
import time

root = Path(__file__).resolve().parent
strategies = sys.argv[3:] == ["--strategies"]
pre_size = sys.argv[3:] == ["--pre-size"]
baseline, candidate = [Path(arg).resolve() for arg in sys.argv[1:3]]
original = [json.loads(line) for line in (root / "results/sample.jsonl").read_text().splitlines()]
rng = random.Random(90411)
cpu = max(os.sched_getaffinity(0))
os.sched_setaffinity(0, {cpu})
env = {"LC_ALL": "C", "PATH": "/usr/bin:/bin"}


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def run(path, args, source, destination):
    with source.open("rb") as inp, destination.open("wb") as out:
        actions = [(os.POSIX_SPAWN_DUP2, inp.fileno(), 0),
                   (os.POSIX_SPAWN_DUP2, out.fileno(), 1)]
        argv = [path.name, *args]
        then = time.monotonic_ns()
        pid = os.posix_spawn(path, argv, env, file_actions=actions)
        try:
            signal.alarm(240)
            status = os.waitpid(pid, 0)[1]
            elapsed = time.monotonic_ns() - then
        except BaseException:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
            raise
        finally:
            signal.alarm(0)
        if status:
            raise RuntimeError((path, args, status))
    return elapsed


def timeout(*_):
    raise TimeoutError()


signal.signal(signal.SIGALRM, timeout)
with tempfile.TemporaryDirectory(dir="/dev/shm") as tmp:
    os.chdir(tmp)
    corpus = Path("sample.txt")
    output = Path("result")
    with corpus.open("wb") as f:
        for i in range(262144):
            label = "ERROR request failed" if i % 256 == 23 else "INFO request completed"
            f.write(f"{label:63}\n".encode())
    if digest(corpus) != original[0]["sha256"]:
        raise ValueError("input hash")
    rows = []
    for r in original[1:]:
        cmd, *args = r["commands"][1]
        tool = Path(cmd).name
        if (strategies or pre_size) and tool != "grep":
            continue
        bins = [baseline / tool, candidate / tool, Path("/usr/bin") / tool]
        hashes = list(map(digest, bins))
        expected = "dd528d16fd8eb18d8c48755e5f21b7442c484092c8c29e9ab16b1e7621eeb40d" if pre_size else r["binaries"][0]
        if not strategies and hashes[0] != expected:
            raise ValueError("original binary hash mismatch")
        order = list(itertools.permutations(range(3))) * 3
        rng.shuffle(order)
        rows.append(dict(same_gnu=hashes[2] == r["binaries"][1], tool=tool, args=args, mode=r["mode"], hashes=hashes,
                         order=order, samples=[], stdout_sha256=r["stdout_sha256"]))
    schedule = []
    for trial in range(-1, 18):
        indices = list(range(len(rows)))
        rng.shuffle(indices)
        schedule.append(indices)
        for idx in indices:
            row = rows[idx]
            order = range(3) if trial == -1 else row["order"][trial]
            src = corpus if row["mode"] == "stdin" else Path("/dev/null")
            values = [0]*3
            for k in order:
                path = [baseline, candidate, Path("/usr/bin")][k] / row["tool"]
                values[k] = run(path, row["args"], src, output)
                if digest(output) != row["stdout_sha256"]:
                    raise ValueError((path, row["args"], "output hash"))
            if trial == -1:
                row["warmup"] = values
            else:
                row["samples"].append(values)
    for row in rows:
        row["median_ns"] = list(map(statistics.median, zip(*row["samples"])))
        row["paired_wins"] = [sum(x[k] < x[2] for x in row["samples"]) for k in (0, 1)]
    print(json.dumps(dict(cpu=cpu, kernel=os.uname().release, sha256=digest(corpus),
                          columns=["buffered", "mapped", "GNU"] if strategies else ["3c5417b7" if pre_size else "original", "candidate", "GNU"], schedule=schedule, rows=rows)))
