"""Run separately from scoring. Reuse edition 12's volume panel and oracle."""
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys

from evaluation.matched import correctness, run, startup, volume
from evaluation.matched.catalogue.kujo import files

exe = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir()
suite = out / "suite.kujo"
suite.write_text(files()[suite.name])
assert hashlib.sha256(suite.read_bytes()).hexdigest() == "47ef09b4cb339fe8c52e42b5fd6cdaba26560041b80642eccf310a2cda2df20a"
meter = out / "meter"
subprocess.run(["gcc", "-O2", run.TIMER, "-o", meter], check=True)
cmd = [str(exe), "run", str(suite)]
cache = out / "warm"
cache.mkdir(mode=0o700)
os.environ.pop("KUJO_BYTECODE_CACHE", None)
metrics = ["source_parse_wall_ns", "bytecode_compile_wall_ns", "vm_setup_wall_ns", "vm_inclusive_wall_ns"]
report = {"binary": hashlib.sha256(exe.read_bytes()).hexdigest()}
for mode in sys.argv[3:]:
    if mode == "warm":
        os.environ["KUJO_BYTECODE_CACHE"] = str(cache)
        startup.measure(meter, cmd, out, startup.ARGS, startup.ANSWER)
    elif mode != "off" or "KUJO_BYTECODE_CACHE" in os.environ:
        sys.exit("expected off then optional warm")
    counts = []
    additional = 0
    for session, task, block, _, argv, expected in run.schedule():
        if (session, block) != (1, 0):
            continue
        path = out / f"{mode}-{task}.json"
        probe = subprocess.run([exe, "run", "--measurements", path, suite, *argv],
                               cwd=out, capture_output=True, check=True, timeout=30)
        assert probe.stdout == expected and not probe.stderr
        c = json.loads(path.read_text())["counters"]
        assert (c["bytecode_compile_wall_ns"] == 0) == (mode == "warm")
        counts.append([c[key] for key in metrics])
        values, answer = correctness.examples(task)
        p = subprocess.run([*cmd, argv[0], *values], cwd=out, capture_output=True,
                           check=True, timeout=30)
        assert p.stdout == answer and not p.stderr
        additional += len(values)
    assert len(counts) == 96
    rows = []
    for s, task, block, name, size in volume.plan(["Kujo"]):
        argv, expected = volume.fixture(s, task, block, size)
        rows.append([s, task, block, name, size,
                     *startup.measure(meter, cmd, out, argv, expected, timeout=180)])
    (out / (mode + "-volume.json")).write_text(json.dumps(rows))
    costs = volume.summarize(rows, ["Kujo"])["Kujo"]
    report[mode] = dict(profiles=len(counts), extra=additional,
                        median_ns=dict(zip(metrics, map(statistics.median, zip(*counts)))),
                        answers_per_second=[1e6 / cost for cost in costs])
    print(report[mode], flush=True)
(out / "diagnostics.json").write_text(json.dumps(report, indent=2))
