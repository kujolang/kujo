"""Phase 4 diagnostic reducer. Import only from a pinned upstream checkout."""
import gzip
import hashlib
import json
from pathlib import Path
from statistics import mean, median

from evaluation.matched import analysis, score, tokens


def opportunities():
    raw = Path("data/runs/20261223T211537049602Z.json.gz").read_bytes()
    if hashlib.sha256(raw).hexdigest() != "e59026d29c9b34c97a3acb80cf68bfe52b1b76b2cfe5c2fa3358ce139ed5b9c8":
        raise ValueError("wrong edition")
    data = analysis.fold(json.loads(gzip.decompress(raw))["rows"])
    tokens.extend(data)
    scores = score.index(data["tasks"])
    if scores["overall"]["Kujo"] != [22.57, 1.45, 10.57, 55.68]:
        raise ValueError("published control changed")
    # Maximum recoverable time and memory points with source held fixed.
    return {f: (200 - row["Kujo"][1] - row["Kujo"][2]) / (3 * len(analysis.FAMILIES))
            for f, row in scores["families"].items()}


def stages(pairs, task_walls):
    """Attribute the register and storage changes on their own controls."""
    for mode in ("phase2", "off", "scalar", "warm"):
        values = [[*r[mode]["cost"], r[mode]["startup"], r[mode]["batch_p95"],
                   r[mode]["volume"], wall["josephus"][mode]]
                  for r, wall in zip(pairs, task_walls)]
        print(mode, "wall CPU RSS startup batch-p95 volume Josephus",
              [round(median(x), 4) for x in zip(*values)])
    for before, after in (("off", "scalar"), ("scalar", "warm")):
        for i, metric in enumerate(("wall", "CPU", "RSS")):
            changes = [r[after]["cost"][i]/r[before]["cost"][i] for r in pairs]
            print(before, after, metric, "median ratio", median(changes))
        print(before, after, "throughput ratio",
              median(r[after]["volume"]/r[before]["volume"] for r in pairs))


def diagnostics(root, manifest, pairs):
    data = json.loads((root / "alloc.json").read_text())
    tasks = data["tasks"]
    if data["sha256"] != manifest["artifact"]["sha256"] or set(tasks) != set(analysis.TASKS):
        raise ValueError("wrong artifact or incomplete task profile")
    for name, row in tasks.items():
        for mode in ("before", "after"):
            values = row[mode]
            if (len(values) != 6 or values[3] != 160 or min(values[-2:]) <= 0
                    or any(type(v) is not int or v < 0 for v in values)):
                raise ValueError(f"invalid profile for {name}")
        if row["before"][0] != row["after"][0]:
            raise ValueError(f"instruction mismatch for {name}")
    profiles = {}
    for f, members in analysis.FAMILIES.items():
        profiles[f] = [[mean(tasks[t][mode][i] for t in members)/160 for i in range(6)]
                       for mode in ("before", "after")]
    ranked = sorted(profiles, key=lambda f: profiles[f][0][-1], reverse=True)
    print("allocation ranking and before/after counters per answer")
    print("bytecodes, stack calls, argument slots copied, lines, requests, requested bytes")
    for f in ranked:
        before, after = profiles[f]
        print(f, [round(n, 2) for n in before], [round(n, 2) for n in after],
              "byte ratio", round(after[-1]/before[-1], 5))
    print("published family opportunity", sorted(opportunities().items(), key=lambda p: -p[1]))
    for mode in ("off", "scalar", "warm"):
        cpu = {f: median(row[mode]["families"][f][1] for row in pairs) for f in ranked}
        print(mode, "family CPU ms", sorted(cpu.items(), key=lambda p: -p[1]))
    return [f + " allocated bytes" for f in ranked[:3]
            if profiles[f][1][-1] > .70 * profiles[f][0][-1]]
