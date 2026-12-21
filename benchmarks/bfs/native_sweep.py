"""Paired full batches for the separate, experimental LLVM backend."""

import argparse
import json
import os
import platform
from pathlib import Path
import subprocess
from statistics import median
import time
import csv
from verify import canonical, digest, program, reference
from measure import ROOT, measure, stats
from render import render

NAMES = [
    "control",
    "index",
    "packed",
    "iterator",
    "integer",
    "ownership",
    "calls",
    "typed",
    "aot",
    "detach",
    "storage",
]
LLVM = Path(os.environ["LLVM_BIN"])
EXPERIMENT = ROOT / "llvm"
RUST = ROOT / "bfs"


def save(path, obj):
    tmp = path.with_suffix(".tmp")
    tmp.write_text(json.dumps(obj, indent=2) + "\n")
    tmp.replace(path)


def build(folder, level, track, text):
    dst = folder / f"l{level}-{track}"
    src = dst.with_suffix(".kujo")
    compiler = Path(os.environ.get("KUJO_LLVM", "../../target/release/kujo-llvm"))
    identity = dict(
        source=text,
        level=level,
        compiler=digest(compiler),
        runtime=digest(Path("../../src/bin/kujo-llvm/runtime.c")),
        driver=digest(Path("../../scripts/kujo-llvm.sh")),
    )
    if not dst.exists():
        src.write_text(text)
        start = time.monotonic_ns()
        cmd = [
            "../../scripts/kujo-llvm.sh",
            "--allow-clock",
            str(level),
            str(src),
            str(dst),
        ]
        with dst.with_suffix(".log").open("w") as log:
            subprocess.run(cmd, check=True, stderr=log)
        save(
            dst / "build.json",
            dict(identity=identity, cmd=cmd, elapsed_ns=time.monotonic_ns() - start),
        )
    assert json.loads((dst / "build.json").read_text())["identity"] == identity
    return (
        [str(dst / "program")]
        if level >= 8
        else [str(LLVM / "lli"), str(dst / "program.bc")]
    )


def sample(folder, tag, i, cmd, trace, path, count):
    prefix = folder / "raw" / f"{tag}-{i}"
    identity = [digest(Path(x)) for x in cmd]
    receipt = prefix.with_suffix(".json")
    if receipt.exists():
        result = json.loads(receipt.read_text())
        assert result["digests"] == identity and result["stdout_sha256"] == digest(
            prefix.with_suffix(".out")
        )
        return result
    start = time.monotonic_ns()
    proc = subprocess.run(cmd, capture_output=True, text=True)
    wall = time.monotonic_ns() - start
    prefix.with_suffix(".out").write_text(proc.stdout)
    prefix.with_suffix(".err").write_text(proc.stderr)
    proc.check_returncode()
    lines = proc.stdout.splitlines()
    assert (
        lines[:-3] == [f"{x} {y}" for x, y in trace] and json.loads(lines[-3]) == path
    )
    (a, w), (b, t) = [list(map(int, line.split())) for line in lines[-2:]]
    assert a == 1000 * len(path) and b == count * len(path) and 0 < t <= wall
    result = dict(
        cmd=cmd,
        digests=identity,
        wall_ns=wall,
        ns=t,
        warm_ns=w,
        stdout_sha256=digest(prefix.with_suffix(".out")),
        identity=dict(binary_sha256=identity[-1], count=count),
    )
    save(receipt, result)
    print(tag, i, t, flush=True)
    return result


def run(level, control):
    graph = canonical()
    trace, path = reference(graph, 5, 93)
    folder = EXPERIMENT / f"round-{level:03}-{NAMES[level]}"
    (folder / "raw").mkdir(parents=True, exist_ok=True)
    if (folder / "benchmark.json").exists():
        raise SystemExit("Round already measured")
    jobs = {}
    for track in ["fixed", "dynamic"]:
        src = program(track, graph, 5, 93, 250000)
        for tag, n in [("control", control), ("llvm", level)]:
            jobs[tag + "-" + track] = build(folder, n, track, src)
    rows = {k: [] for k in jobs}
    for i in range(5):
        for k in list(jobs)[:: 1 if i % 2 == 0 else -1]:
            rows[k].append(sample(folder, k, i, jobs[k], trace, path, 250000))
        for track in ["fixed", "dynamic"]:
            rows.setdefault("rust-" + track, []).append(
                measure(folder, "rust", RUST, "rust", track, i)
            )
    data = {k: stats(v) for k, v in rows.items()}
    for name, v in data.items():
        n = control if name.startswith("control") else level
        v["label"] = (
            "1.96.0  /  opt-level 3"
            if name.startswith("rust")
            else "1.10.0  /  LLVM " + ("AOT" if n >= 8 else "JIT") + f"  /  L{n}"
        )
    paired = {
        t: [a["ns"] / b["ns"] for a, b in zip(rows["control-" + t], rows["llvm-" + t])]
        for t in ("fixed", "dynamic")
    }
    m = data["llvm-fixed"]["median_ns"]
    base = (
        data["control-fixed"]["median_ns"]
        if level == 1
        else json.loads((EXPERIMENT / "round-001-index/benchmark.json").read_text())[
            "implementations"
        ]["control-fixed"]["median_ns"]
    )
    report = dict(
        schema_version=1,
        name=NAMES[level],
        round=level,
        control=control,
        machine=platform.platform(),
        affinity=None,
        commit=subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
        fixture=digest(Path("fixtures/input.txt")),
        samples=5,
        count=250000,
        warm=1000,
        implementations={**data, "rattle-fixed": None, "rattle-dynamic": None},
        paired=paired,
        comparison=dict(
            baseline_speedup=base / m,
            previous_round_speedup=data["control-fixed"]["median_ns"] / m,
            rust_time_ratio=m / data["rust-fixed"]["median_ns"],
            rattle_time_ratio=None,
        ),
        video=folder.name + ".mp4",
        status="experimental",
    )
    save(folder / "benchmark.json", report)
    with (folder / "benchmark.csv").open("w") as file:
        writer = csv.writer(file)
        writer.writerow(["configuration", "sample", "ns", "wall_ns"])
        for key, values in rows.items():
            for i, v in enumerate(values):
                writer.writerow([key, i, v["ns"], v["wall_ns"]])
    print({k: median(v) for k, v in paired.items()}, flush=True)
    render(folder, report)
    from native_history import charts
    from runner import dashboard

    charts()
    dashboard()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("level", type=int, choices=range(1, len(NAMES)))
    parser.add_argument("control", type=int)
    args = parser.parse_args()
    assert 0 <= args.control < args.level
    run(args.level, args.control)
