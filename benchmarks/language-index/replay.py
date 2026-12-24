"""Replay three paired trial logs with edition 12's inputs and session reducer."""
import gzip
import hashlib
import json
import math
from pathlib import Path
from statistics import geometric_mean, mean, median
import sys

from evaluation.matched import analysis, run, startup, volume

root = Path(sys.argv[1])
manifest = json.loads((root / "manifest.json").read_text())
if manifest["smoke"] or manifest["suite"] != "47ef09b4cb339fe8c52e42b5fd6cdaba26560041b80642eccf310a2cda2df20a":
    sys.exit("expected full edition 12 trials")


def expected_rows():
    for s, task, block, _, _, output in run.schedule():
        yield ["batch", s, task, block, "Kujo"], hashlib.sha256(output).hexdigest()
    for s, block, _ in startup.schedule(["Kujo"]):
        yield ["startup", s, block], hashlib.sha256(startup.ANSWER).hexdigest()
        if not manifest["control"] and "artifact" not in manifest and 0 <= block < 50:
            yield ["fill", s, block], hashlib.sha256(startup.ANSWER).hexdigest()
    for s, task, block, _, size in volume.plan(["Kujo"]):
        if size == 1280:
            _, output = volume.fixture(s, task, block, size)
            yield ["volume", s, task, block, size], hashlib.sha256(output).hexdigest()


def p95(values):
    return sorted(values)[math.ceil(len(values)*.95)-1]


def replay(pair, expected, task_walls):
    path = root / f"trial-{pair}.jsonl"
    stream = path.open() if path.exists() else gzip.open(str(path)+".gz", "rt")
    batch = {"off": [], "warm": []}
    if "phase4" in manifest:
        batch.update(scalar=[], phase2=[])
    elif "light" in manifest:
        batch.update(source=[], cached=[])
    starts = {m: {1: [], 2: []} for m in batch}
    large = {m: [] for m in batch}
    fills = []
    with stream:
        for spec, digest in expected:
            modes = ["cold"] if spec[0] == "fill" else list(batch)[::(-1 if pair%2 else 1)]
            for mode in modes:
                row = json.loads(next(stream))
                kind, arm, *values = row
                keys, metrics = values[:-7], values[-7:]
                if ([kind, *keys] != spec or mode != arm or metrics[-1] != digest or
                        not all(type(n) is int and n >= 0 for n in metrics[:-1]) or
                        min(metrics[:3]) <= 0):
                    raise ValueError((pair, spec, mode, row))
                if kind == "batch":
                    batch[arm].append(values)
                elif kind == "fill":
                    fills.append(metrics[0]/1e6)
                elif kind == "startup" and keys[1] >= 0:
                    starts[arm][keys[0]].append(metrics[0]/1e6)
                elif kind == "volume" and keys[2] >= 0:
                    large[arm].append(1280e9/metrics[0])
        if stream.readline():
            raise ValueError("extra trial")
    result = {}
    for mode, rows in batch.items():
        sessions = analysis.session_costs(rows)
        families = {}
        for name, members in analysis.FAMILIES.items():
            tasks = [list(map(median, zip(sessions[1,t,"Kujo"], sessions[2,t,"Kujo"])))
                     for t in members]
            if mode in ("off", "warm") or "phase4" in manifest:
                for task, costs in zip(members, tasks):
                    task_walls.setdefault(task, {})[mode] = costs[0]
            families[name] = list(map(geometric_mean, zip(*tasks)))
        result[mode] = dict(cost=list(map(median, zip(*families.values()))),
                            families=families, volume=median(large[mode]),
                            startup=mean(map(median, starts[mode].values())),
                            startup_p95=p95(starts[mode][1]+starts[mode][2]),
                            batch_p95=p95([row[4]/1e6 for row in rows if row[2]>=0]))
    if fills:
        result["fill_p95"] = p95(fills)
    return result


expected = list(expected_rows())
task_walls = [{} for _ in range(3)]
pairs = [replay(i, expected, task_walls[i]) for i in range(3)]
# libm exp/log can round the same geometric mean one ULP apart across hosts.
def matches(actual, saved):
    if isinstance(actual, dict):
        return actual.keys() == saved.keys() and all(matches(v, saved[k]) for k,v in actual.items())
    if isinstance(actual, list):
        return len(actual) == len(saved) and all(matches(a,b) for a,b in zip(actual,saved))
    return math.isclose(actual, saved, rel_tol=1e-14)


if not matches(pairs, json.loads((root/"results.json").read_text())):
    sys.exit("recomputed figures differ from receipt")
print("Verified 3 pairs including all warmups, batch, startup and volume answers")
# Surface individual slowdowns that can disappear in the family aggregate.
# Admission continues to use the published family rule.
if "light" in manifest:
    for task in sorted(task_walls[0]):
        ratios = [trial[task]["warm"]/trial[task]["off"] for trial in task_walls]
        if median(ratios) > 1.05:
            print("task wall regression", task, ratios)
for i, metric in enumerate(["wall", "cpu", "rss"]):
    base = [r["off"]["cost"][i] for r in pairs]
    ratios = [r["warm"]["cost"][i]/r["off"]["cost"][i] for r in pairs]
    families = {f: median(r["warm"]["families"][f][i]/r["off"]["families"][f][i]
                          for r in pairs) for f in analysis.FAMILIES}
    worst = max(families, key=families.get)
    print(metric, "spread", max(base)/min(base)-1, "median ratio", median(ratios),
          "worst family", worst, families[worst])
for key in ("startup", "startup_p95", "batch_p95", "volume"):
    print(key, median(r["warm"][key]/r["off"][key] for r in pairs))
if not manifest["control"] and "artifact" not in manifest:
    print("first-fill p95 ratio", median(r["fill_p95"]/r["off"]["startup_p95"] for r in pairs))

if "artifact" in manifest:
    samples = manifest["artifact"]["builds"]
    if len(samples) != 11 or any(len(s) != 3 or min(s) <= 0 for s in samples):
        sys.exit("expected eleven successful artifact builds")
    build_ms = median(s[0] for s in samples)/1e6
    print("artifact bytes", manifest["artifact"]["bytes"], "build ms", build_ms,
          "build peak KiB", median(s[2] for s in samples))
    # Both artifact runners pay the same build cost. Amortize against source.
    if "phase4" not in manifest:
        baseline = "source" if "light" in manifest else "off"
        saved = median(r[baseline]["startup"] - r["warm"]["startup"] for r in pairs)
        print("break-even launches", math.ceil(build_ms/saved) if saved > 0 else "none")
    for i, r in enumerate(pairs, 1):
        print("pair", i, "startup ratio", r["warm"]["startup"]/r["off"]["startup"],
              "RSS ratio", r["warm"]["cost"][2]/r["off"]["cost"][2])

    def ratio(row, key):
        if key == "startup":
            return row["warm"][key] / row["off"][key]
        return row["warm"]["cost"][key] / row["off"]["cost"][key]

    failures = []
    if "phase4" in manifest:
        from vm_report import diagnostics, stages
        stages(pairs, task_walls)
        failures.extend(diagnostics(root, manifest, pairs))
        for key, limit, label in ((0, .70, "wall"), (1, .70, "CPU"), ("volume", .5, "inverse throughput")):
            gains = [r["off"]["volume"]/r["warm"]["volume"] if key == "volume"
                     else ratio(r, key) for r in pairs]
            print(label, gains)
            if median(gains) > limit or sum(v < 1 for v in gains) < 2:
                failures.append(label)
        for mode in ("off", "phase2"):
            ratios = [t["josephus"]["warm"]/t["josephus"][mode] for t in task_walls]
            print("Josephus vs", mode, ratios)
            if median(ratios) >= 1:
                failures.append("Josephus vs " + mode)
    elif "light" in manifest:
        for before, after in [("source", "warm"), ("source", "cached"), ("off", "warm")]:
            print(before, after, "startup and batch p95 ratios",
                  *(median(r[after][k]/r[before][k] for r in pairs)
                    for k in ("startup", "batch_p95")))
        for key, limit, name in (("startup", 3, "absolute startup"), (2, 4096, "absolute RSS")):
            values = [r["warm"]["startup"] if key == "startup" else r["warm"]["cost"][key] for r in pairs]
            if median(values) > limit:
                failures.append(name)
        if median(r["warm"]["startup"]/r["source"]["startup"] for r in pairs) > .8:
            failures.append("Phase 2 startup")
        if median(r["warm"]["batch_p95"]/r["source"]["batch_p95"] for r in pairs) > 1:
            failures.append("batch p95")
    bounds = () if "phase4" in manifest else (("startup", 0.80, "startup"), (2, 0.90, "RSS"))
    for key, limit, name in bounds:
        if "light" in manifest:
            limit = .5
        gains = [ratio(r, key) for r in pairs]
        if median(gains) > limit or sum(v < 1 for v in gains) < 2:
            failures.append(name)
    for i, name in enumerate(("wall", "CPU", "RSS")):
        control = [row["off"]["cost"][i] for row in pairs]
        if i < 2 and max(control)/min(control) > 1.05:
            failures.append(name + " spread")
        for family in analysis.FAMILIES:
            values = [r["warm"]["families"][family][i] / r["off"]["families"][family][i]
                      for r in pairs]
            if median(values) > 1.05:
                failures.append(f"{family} {name} regression")
    phase = 4 if "phase4" in manifest else 3 if "light" in manifest else 2
    print(f"Phase {phase} numeric gates:", ", ".join(failures) if failures else "pass")
    if "--require-gates" in sys.argv[2:] and failures:
        sys.exit(1)
