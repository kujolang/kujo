"""Rebuild the paired local C comparison and the historical reference table."""
import gzip
import hashlib
import json
from pathlib import Path
from statistics import geometric_mean, median
import sys

from evaluation.matched import analysis, run, score, tokens

root = Path(sys.argv[1])
meta = json.loads((root / "field.json").read_text())
p = root / "field.jsonl"
stream = p.open() if p.exists() else gzip.open(str(p) + ".gz", "rt")
controls = ["C", "C++", "Go", "Rust", "Python"]
variants = ["source", "phase2", "phase3", "phase4"]
names = controls + variants
if set(meta["binaries"]) != set(names) or meta["suite"] != "47ef09b4cb339fe8c52e42b5fd6cdaba26560041b80642eccf310a2cda2df20a":
    sys.exit("unexpected field or suite")

# Refuse to mix binaries from a different VM panel or token counts from
# another source emitter.
vm = json.loads((root.parent / "vm-final/manifest.json").read_text())
expected = {"phase2": vm["artifact"]["binary"], "phase3": vm["phase4"]["phase3"],
            "phase4": vm["light"], "source": vm["binary"]}
if meta["artifact"] != vm["artifact"]["sha256"] or any(
        meta["binaries"][name] != digest for name, digest in expected.items()):
    sys.exit("different Kujo builds")
published_tokens = json.loads(tokens.FILE.read_text())["records"]
for name in controls:
    if published_tokens[name]["sha256"] not in meta["versions"][name]["sources"].values():
        sys.exit(f"source mismatch for {name}")
if meta["suite"] != published_tokens["Kujo"]["sha256"]:
    sys.exit("source mismatch for Kujo")

rows = []
with stream:
    for session, task, block, order, _, answer in run.schedule():
        modes = variants[::-1] if (session + block) % 2 else variants
        for name in order:
            for mode in (modes if name == "Kujo" else [name] if name in controls else []):
                row = json.loads(next(stream))
                if (row[:4] != [session, task, block, mode] or len(row) != 11
                        or row[-1] != hashlib.sha256(answer).hexdigest()
                        or min(row[4:7]) <= 0 or any(type(n) is not int or n < 0 for n in row[4:10])):
                    raise ValueError((session, task, block, mode))
                rows.append(row)
    if stream.readline() or len(rows) != 960 * len(names):
        sys.exit("wrong number of launches")

raw = Path("data/runs/20261223T211537049602Z.json.gz").read_bytes()
if hashlib.sha256(raw).hexdigest() != "e59026d29c9b34c97a3acb80cf68bfe52b1b76b2cfe5c2fa3358ce139ed5b9c8":
    sys.exit("unknown reference")
published = analysis.fold(json.loads(gzip.decompress(raw))["rows"])
tokens.extend(published)
field = score.index(published["tasks"])["overall"]
ranks = score.positions(field)
if ranks["Kujo"] != 69 or field["Kujo"] != [22.57, 1.45, 10.57, 55.68]:
    sys.exit("unknown Kujo control")
sessions = analysis.session_costs(rows)
tasks = {}
for task in analysis.TASKS:
    tasks[task] = {}
    for mode in names:
        times = [median(x) for x in zip(sessions[1, task, mode], sessions[2, task, mode])]
        counts = published["tasks"][task]["Kujo" if mode in variants else mode][3:]
        tasks[task][mode] = times + counts
local = score.index(tasks)
print("Reference field", len(field), "entries")
for name in sorted(ranks, key=ranks.get):
    print("original", ranks[name], name, *field[name])
print("Same-host: wall ms, CPU ms, KiB, index, time, memory, source")
for name in names:
    totals = [median(geometric_mean(tasks[t][name][i] for t in members)
                     for members in analysis.FAMILIES.values()) for i in range(3)]
    print(name, *[round(n, 4) for n in totals], *local["overall"][name])
    if name in variants:
        hypothetical = dict(field, Kujo=local["overall"][name])
        print("  frozen-field insertion", score.positions(hypothetical)["Kujo"])
    else:
        print("  Kujo phase4 task wins (wall, CPU, RSS)",
              *[sum(v["phase4"][i] < v[name][i] for v in tasks.values()) for i in range(3)])
print("Phase 5 targets met (wall, CPU, RSS)",
      *[sum(v["phase4"][i] <= limit * v["C"][i] for v in tasks.values())
        for i, limit in enumerate((.55, .55, .05))])
print("Family index, time, memory and source scores")
for family, values in local["families"].items():
    print(family, "phase3", values["phase3"], "phase4", values["phase4"])
