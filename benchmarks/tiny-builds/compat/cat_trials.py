"""Paired Linux cat-only experiment. Keep replicate.py and its ten rows unchanged."""
import hashlib
import itertools
import json
import os
from pathlib import Path
import random
import statistics
import sys
import tempfile
import time

previous, candidate = [Path(p).resolve() for p in sys.argv[1:]]
bins = [previous / "cat", candidate / "cat", Path("/usr/bin/cat")]
cpu = max(os.sched_getaffinity(0))
os.sched_setaffinity(0, {cpu})
rng = random.Random(90411)
env = {"PATH": "/usr/bin", "LC_ALL": "C"}


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def measure(binary, src, args):
    with src.open("rb") as inp, output.open("wb") as out:
        actions = [(os.POSIX_SPAWN_DUP2, inp.fileno(), 0), (os.POSIX_SPAWN_DUP2, out.fileno(), 1)]
        argv = ["cat", *args]
        then = time.monotonic_ns()
        pid = os.posix_spawn(binary, argv, env, file_actions=actions)
        status = os.waitpid(pid, 0)[1]
        elapsed = time.monotonic_ns() - then
    if status:
        raise RuntimeError((binary, args, status))
    return elapsed


with tempfile.TemporaryDirectory(dir="/dev/shm") as tmp:
    os.chdir(tmp)
    output = Path("out")
    corpus = b"".join(f"{('ERROR request failed' if i % 256 == 23 else 'INFO request completed'):63}\n".encode()
                      for i in range(262144))
    if hashlib.sha256(corpus).hexdigest() != "4e044095df4150bab81eca040a1798496a8455401ac53d202007c8f954dcac9f":
        raise ValueError("unexpected input")
    rows = []
    for size, flag in [(4096, ""), (65536, ""), (1048576, ""), (16777216, ""),
                       (1048576, "-s"), (1048576, "-T"), (1048576, "-n")]:
        path = Path(f"in-{size}-{flag}")
        data = corpus[:size]
        if flag in ("-T", "-s"):
            # Exercise the actual transformation, including across read boundaries.
            data = bytearray(data)
            for i in range(65536, size, 131072):
                data[i:i+2] = b"\n\n" if flag == "-s" else b"\t\t"
        path.write_bytes(data)
        for mode in ["file", "stdin"]:
            order = list(itertools.permutations(range(3))) * 3
            rng.shuffle(order)
            rows.append(dict(size=size, flag=flag, mode=mode, file=str(path),
                             sha256=digest(path), samples=[], order=order))
    for trial in range(-1, 18):
        indices = list(range(len(rows)))
        rng.shuffle(indices)
        for i in indices:
            r = rows[i]
            source = Path(r["file"])
            args = [r["flag"]] if r["flag"] else []
            if r["mode"] == "file":
                args.append(str(source))
                source = Path("/dev/null")
            values = [0] * 3
            for j in ([2, 0, 1] if trial == -1 else r["order"][trial]):
                values[j] = measure(bins[j], source, args)
                actual = digest(output)
                if actual != r.setdefault("stdout_sha256", actual):
                    raise ValueError((r["file"], j))
            if trial == -1:
                r["warmup"] = values
            else:
                r["samples"].append(values)
    for r in rows:
        r["median_ns"] = list(map(statistics.median, zip(*r["samples"])))
        r["paired_wins"] = [sum(s[1] < s[j] for s in r["samples"]) for j in (0, 2)]
    print(json.dumps(dict(cpu=cpu, kernel=os.uname().release, hashes=list(map(digest, bins)),
                          columns=["de182097", "candidate", "GNU"], rows=rows)))
