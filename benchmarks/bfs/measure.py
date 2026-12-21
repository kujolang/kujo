import json
import os
import resource
import subprocess
import time
from pathlib import Path
from statistics import median
from verify import canonical, digest, encode, program, reference

ROOT = Path(os.environ.get("BFS_OUTPUT", "../../reports/bfs")).resolve()
BASE = ROOT / "round-000-baseline"
FLAGS = {"vm": [], "interpreter": ["--interpreter"], "jit": ["--jit"]}


def measure(
    folder,
    name,
    binary,
    engine,
    track,
    i,
    count=250000,
    warm=1000,
    cpu=None,
    *,
    source_override=None,
):
    graph = canonical()
    trace, route = reference(graph, 5, 93)
    raw = folder / "raw"
    raw.mkdir(parents=True, exist_ok=True)
    prefix = raw / f"{name}-{track}-{i}"
    binary = Path(binary).resolve()
    identity = dict(
        binary_sha256=digest(binary),
        engine=engine,
        count=count,
        warm=warm,
        track=track,
        cpu=cpu,
        fixture=digest(Path("fixtures/input.txt")),
    )
    cmd = [str(binary)]
    if engine in FLAGS:
        source = (
            source_override
            if source_override is not None
            else program(track, graph, 5, 93, count, warm)
        )
        identity["source"] = source
        cmd += ["run", *FLAGS[engine], str(prefix.with_suffix(".kujo"))]
    else:
        cmd += [str(warm), track]
    if cpu is not None:
        cmd = ["taskset", "-c", str(cpu), *cmd]
    receipt = prefix.with_suffix(".json")
    if receipt.exists():
        saved = json.loads(receipt.read_text())
        assert saved["identity"] == identity
        assert saved["stdout_sha256"] == digest(prefix.with_suffix(".out"))
        return saved
    if "source" in identity:
        prefix.with_suffix(".kujo").write_text(source)
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    begin = time.monotonic_ns()
    result = subprocess.run(
        cmd, input=encode(graph, 5, 93, count), capture_output=True, text=True
    )
    wall = time.monotonic_ns() - begin
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    prefix.with_suffix(".out").write_text(result.stdout)
    prefix.with_suffix(".err").write_text(result.stderr)
    result.check_returncode()
    lines = result.stdout.strip().splitlines()
    assert [list(map(int, row.split())) for row in lines[:-3]] == trace
    assert json.loads(lines[-3]) == route
    (a, w), (b, t) = [list(map(int, line.split())) for line in lines[-2:]]
    assert (a, b) == (warm * len(route), count * len(route)) and 0 < t <= wall
    record = dict(
        identity=identity,
        stdout_sha256=digest(prefix.with_suffix(".out")),
        cmd=cmd,
        wall_ns=wall,
        ns=t,
        warm_ns=w,
        cpu_seconds=after.ru_utime - before.ru_utime + after.ru_stime - before.ru_stime,
    )
    temporary = receipt.with_suffix(".tmp")
    temporary.write_text(json.dumps(record, indent=2))
    temporary.replace(receipt)
    print(prefix.name, t, flush=True)
    return record


def stats(records):
    samples = [r["ns"] for r in records]
    m = median(samples)
    n = records[0]["identity"]["count"]
    return dict(
        samples_ns=samples,
        median_ns=m,
        minimum_ns=min(samples),
        maximum_ns=max(samples),
        mad_ns=median(abs(t - m) for t in samples),
        ns_per_solve=m / n,
        solves_per_second=n * 1e9 / m,
        correct=True,
        binary_sha256=records[0]["identity"]["binary_sha256"],
    )
