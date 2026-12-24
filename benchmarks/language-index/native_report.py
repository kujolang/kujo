"""Verify every native receipt and recompute upstream scores and paired gates."""
import csv
import gzip
import hashlib
import json
from pathlib import Path
from statistics import geometric_mean, median
import sys

from evaluation.matched import analysis, run, score, tokens, startup, volume

root = Path(sys.argv[1])
meta = json.loads((root / "manifest.json").read_text())
controls = ["C", "C++", "Go", "Rust", "Python"]
before = "phase5" if "phase5" in meta["binaries"] else "phase4"
variants = [before, "native"]
names = controls + variants
if set(meta["binaries"]) != set(names) or meta["suite"] != "47ef09b4cb339fe8c52e42b5fd6cdaba26560041b80642eccf310a2cda2df20a":
    sys.exit("unexpected field or suite")

# Refuse to mix binaries from a different VM panel or token counts from
# another source emitter.
evidence = Path(__file__).with_name("evidence") / "linux"
if before == "phase5":
    ref = json.loads((evidence / "native-final/manifest.json").read_text())
    if meta["binaries"][before] != ref["binaries"]["native"]:
        sys.exit("different Phase 5 binary")
else:
    vm = json.loads((evidence / "vm-final/manifest.json").read_text())
    if meta["artifact"] != vm["artifact"]["sha256"] or meta["binaries"][before] != vm["light"]:
        sys.exit("different Kujo builds")
published_tokens = json.loads(tokens.FILE.read_text())["records"]
for name in controls:
    if published_tokens[name]["sha256"] not in meta["versions"][name]["sources"].values():
        sys.exit(f"source mismatch for {name}")
if meta["suite"] != published_tokens["Kujo"]["sha256"]:
    sys.exit("source mismatch for Kujo")

raw = Path("data/runs/20261223T211537049602Z.json.gz").read_bytes()
if hashlib.sha256(raw).hexdigest() != "e59026d29c9b34c97a3acb80cf68bfe52b1b76b2cfe5c2fa3358ce139ed5b9c8":
    sys.exit("unknown reference")
published = analysis.fold(json.loads(gzip.decompress(raw))["rows"])
tokens.extend(published)
field = score.index(published["tasks"])["overall"]
ranks = score.positions(field)
if ranks["Kujo"] != 69 or field["Kujo"] != [22.57, 1.45, 10.57, 55.68]:
    sys.exit("unknown Kujo control")


def extras():
    for s, block, _ in startup.schedule(["Kujo"]):
        yield s, "startup", block, ["Kujo"], startup.ARGS, startup.ANSWER
    for s, task, block, _, size in volume.plan(["Kujo"]):
        if size == 1280:
            yield s, task, block, ["Kujo"], *volume.fixture(s, task, block, size)


def read(pair, group, schedule):
    path = root / f"{group}-{pair}.jsonl"
    with (path.open() if path.exists() else gzip.open(str(path) + ".gz", "rt")) as stream:
        for session, task, block, order, _, answer in schedule:
            modes = variants[::-1] if (session + block + pair) % 2 else variants
            for name in order:
                for mode in (modes if name == "Kujo" else [name] if name in controls else []):
                    row = json.loads(next(stream))
                    if (row[:4] != [session, task, block, mode] or len(row) != 11
                            or row[-1] != hashlib.sha256(answer).hexdigest()
                            or any(type(n) is not int or n < 0 for n in row[4:10])
                            or not row[4] or (group == "trial" and min(row[5:7]) <= 0)):
                        raise ValueError(row)
                    yield row
        if stream.readline():
            sys.exit("extra launch")


def p95(values):
    return sorted(values)[(len(values)*95-1)//100]


def summarize(pair):
    rows = list(read(pair, "trial", run.schedule()))
    extra = list(read(pair, "extra", extras()))
    if len(rows) != 960 * len(names) or len(extra) != 746 * len(variants):
        sys.exit("missing launches")
    sessions = analysis.session_costs(rows)
    tasks = {}
    for task in analysis.TASKS:
        tasks[task] = {}
        for mode in names:
            times = [median(x) for x in zip(sessions[1, task, mode], sessions[2, task, mode])]
            counts = published["tasks"][task]["Kujo" if mode in variants else mode][3:]
            tasks[task][mode] = times + counts
    local = score.index(tasks)
    # Preserve each task's measured Kujo:C ratios when estimating the
    # sensitivity of the historical insertion to dropping one family.
    frozen = {}
    for task, costs in tasks.items():
        old = published["tasks"][task]
        adjusted = [old["C"][i] * costs["native"][i] / costs["C"][i] for i in range(3)]
        frozen[task] = dict(old, Kujo=adjusted + costs["native"][3:])
    insertion = score.index(frozen)
    if insertion["overall"]["Kujo"] != local["overall"]["native"]:
        sys.exit("ratio reconstruction changed the score")
    print(pair, "historical omission range", insertion["rankRange"]["Kujo"])
    metrics = {}
    families = {}
    for family, members in analysis.FAMILIES.items():
        families[family] = {name: [geometric_mean(tasks[t][name][i] for t in members)
                                   for i in range(3)] for name in names}
    for name in names:
        totals = [median(f[name][i] for f in families.values()) for i in range(3)]
        metrics[name] = totals + local["overall"][name]
        if name in variants:
            probe = [r[4]/1e6 for r in extra if r[3] == name and r[2] >= 0 and r[1] == "startup"]
            large = [1280e9/r[4] for r in extra if r[3] == name and r[2] >= 0 and r[1] != "startup"]
            batch = [r[4]/1e6 for r in rows if r[3] == name and r[2] >= 0]
            metrics[name] += [median(probe), p95(probe), median(batch), p95(batch), median(large)]
            print(pair, name, rounded(metrics[name]), "insertion",
                  score.positions(dict(field, Kujo=local["overall"][name]))["Kujo"])
    for i, limit in enumerate((.55, .55, .05)):
        ratios = [(v["native"][i]/v["C"][i], t) for t, v in tasks.items()]
        print(pair, i, "meet", sum(r <= limit for r, _ in ratios), "worst", max(ratios))
    for name in names:
        print(pair, "edit", name, rounded(tasks["edit"][name][:3]))
    return metrics, tasks, families, local["families"]


def rounded(xs):
    return [round(x, 5) for x in xs]


def middle(rows):
    return [median(col) for col in zip(*rows)]


if len(meta["builds"]) != 11 or any(len(b) != 3 or min(b) <= 0 for b in meta["builds"]):
    sys.exit("invalid compiler samples")
print("Build median and maximum ns/us/KiB", middle(meta["builds"]), list(map(max, zip(*meta["builds"]))))
print("wall cpu rss index time memory source startup p50/p95 batch p50/p95 throughput")
pairs = [summarize(i) for i in range(3)]
if len(sys.argv) == 3:
    with Path(sys.argv[2]).open("x", newline="") as target:
        writer = csv.writer(target, lineterminator="\n")
        writer.writerow(["task", *[f"{name}_{metric}" for name in names
                                   for metric in ("wall_ms", "cpu_ms", "rss_kib")],
                         "wall_ratio", "cpu_ratio", "rss_ratio"])
        for task in analysis.TASKS:
            costs = [tasks[task] for _, tasks, *_ in pairs]
            medians = [median(row[name][i] for row in costs) for name in names for i in range(3)]
            ratios = [median(row["native"][i]/row[before][i] for row in costs) for i in range(3)]
            writer.writerow([task, *rounded(medians), *rounded(ratios)])
for name in names:
    values = middle([m[name] for m, *_ in pairs])
    wins = [[sum(t["native"][i] < t[name][i] for t in tasks.values()) for i in range(3)]
            for _, tasks, *_ in pairs]
    print(name, rounded(values), "wins", wins)
for i in (0, 1, 2, 7, 8, 9, 10, 11):
    base = [m[before][i] for m, *_ in pairs]
    ratios = [m["native"][i]/m[before][i] for m, *_ in pairs]
    print(i, "baseline spread", round(max(base)/min(base)-1, 5), "ratios", rounded(ratios), median(ratios))
for family in analysis.FAMILIES:
    ratios = middle([[f[family]["native"][i]/f[family][before][i] for i in range(3)]
                     for _, _, f, _ in pairs])
    print(family, "ratios", rounded(ratios),
          *[middle([scores[family][name] for *_, scores in pairs]) for name in variants])
