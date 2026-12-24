"""Compare pinned Linux builds in a Language Index checkout, or replay receipts."""
import gzip
import json
import os
from pathlib import Path
import shutil
from statistics import geometric_mean, median
import subprocess
import sys

from evaluation.matched import analysis, build, run, score, startup, tokens
from evaluation.matched.catalogue.kujo import files

GROUPS = {"source": ["source"], "direct": ["direct", "cached"],
          "vm": ["bytecode", "light"], "native": ["native"]}
SUITE = "47ef09b4cb339fe8c52e42b5fd6cdaba26560041b80642eccf310a2cda2df20a"


def schedule(group, pair):
    for s, task, b, _, argv, answer in run.schedule():
        modes = GROUPS[group]
        for mode in (modes[::-1] if (s + b) % 2 else modes):
            order = ["before", "after"]
            if group == "native":
                order.insert(1, "C")
            for side in (order[::-1] if (s + b + pair) % 2 else order):
                yield [s, task, b, mode, side], argv, answer
    for s, b, _ in startup.schedule(["Kujo"]):
        for mode in GROUPS[group]:
            for side in (["before", "after"] if (s + b + pair) % 2 else ["after", "before"]):
                yield [s, "startup", b, mode, side], startup.ARGS, startup.ANSWER


def collect(group, out, folders):
    root = out / "build"
    root.mkdir(parents=True)
    suite = root / "suite.kujo"
    suite.write_text(files()[suite.name])
    cpu = max(os.sched_getaffinity(0))
    meta = dict(group=group, cpu=cpu, builds={}, suite=build.sha(suite.read_bytes()))
    if meta["suite"] != SUITE:
        sys.exit("unexpected suite")
    commands = {}
    caches = {}
    os.environ.pop("KUJO_EAGER_RUNTIME", None)
    os.environ.pop("KUJO_BYTECODE_CACHE", None)
    for side, folder in zip(("before", "after"), folders, strict=True):
        exe = folder / "kujo"
        home = root / side
        home.mkdir()
        info = meta["builds"][side] = dict(revision=(folder / "revision").read_text().strip(),
            toolchain=(folder / "toolchain").read_text(), compiler=build.sha(exe.read_bytes()))
        if group == "native":
            binary = home / "suite"
            subprocess.run([exe, "native", "--batch", suite, "-o", binary], check=True)
            commands["native", side] = [binary]
            info.update(elf=build.sha(binary.read_bytes()), size=binary.stat().st_size)
        elif group == "vm":
            bc = home / "suite.kujobc"
            subprocess.run([exe, "build-bytecode", suite, "-o", bc], check=True)
            bc.chmod(0o444)
            light = home / "kujo-light"
            shutil.copy(folder / light.name, light)
            commands["light", side] = [light, "run-bytecode", bc, "--"]
            commands["bytecode", side] = [folder / "kujo-bytecode", bc, "--"]
            info.update(artifact=build.sha(bc.read_bytes()), light=build.sha(light.read_bytes()),
                        runner=build.sha((folder / "kujo-bytecode").read_bytes()))
        else:
            for mode in GROUPS[group]:
                commands[mode, side] = [exe, "run", suite]
            if group == "direct":
                cache = home / "cache"
                cache.mkdir(mode=0o700)
                caches[side] = str(cache)
                for i in range(2):
                    report = home / f"probe-{i}.json"
                    check = subprocess.run([exe, "run", "--measurements", report, suite, *startup.ARGS],
                        capture_output=True, check=True, env=dict(os.environ, KUJO_BYTECODE_CACHE=str(cache)))
                    ns = json.loads(report.read_text())["counters"]["bytecode_compile_wall_ns"]
                    if check.stdout != startup.ANSWER or check.stderr or (ns == 0) != bool(i):
                        sys.exit("unexpected cache probe")
                    info.setdefault("compile_ns", []).append(ns)
    if group == "native":
        meta["C"], commands["native", "C"] = build.build(root, "C")
    meter = root / "meter"
    subprocess.run(["gcc", "-O2", run.TIMER, "-o", meter], check=True)
    peak = run.launcher(root)
    os.sched_setaffinity(0, {cpu})
    (out / "manifest.json").write_text(json.dumps(meta, indent=2))
    for pair in range(3):
        with gzip.open(out / f"pair-{pair}.jsonl.gz", "xt") as log:
            for key, argv, answer in schedule(group, pair):
                mode, side = key[-2:]
                if mode == "cached":
                    os.environ["KUJO_BYTECODE_CACHE"] = caches[side]
                else:
                    os.environ.pop("KUJO_BYTECODE_CACHE", None)
                cost = startup.measure(meter, commands[mode, side], root, argv, answer,
                                       peak=None if key[1] == "startup" else peak)
                print(json.dumps([*key, *cost]), file=log)
        print("Verified", group, pair, flush=True)


def p95(samples):
    return sorted(samples)[(len(samples)*95-1)//100]


def replay(root):
    meta = json.loads((root / "manifest.json").read_text())
    if meta["suite"] != SUITE:
        sys.exit("unknown suite")
    group = meta["group"]
    pairs = []
    for pair in range(3):
        samples = {mode: [] for mode in GROUPS[group]}
        probes = {}
        with gzip.open(root / f"pair-{pair}.jsonl.gz", "rt") as log:
            for key, _, answer in schedule(group, pair):
                row = json.loads(next(log))
                if (len(row) != 12 or row[:5] != key or row[-1] != build.sha(answer)
                        or any(type(n) is not int or n < 0 for n in row[5:11])
                        or not row[5] or (key[1] != "startup" and min(row[6:8]) <= 0)):
                    raise ValueError(row)
                s, task, b, mode, side = key
                if task != "startup":
                    samples[mode].append([s, task, b, side, *row[5:]])
                elif b >= 0:
                    probes.setdefault((mode, side), []).append(row[5] / 1e6)
            if log.readline():
                sys.exit("unexpected extra rows")
        result = {}
        for mode, rows in samples.items():
            sessions = analysis.session_costs(rows)
            names = ["before", "after"] + (["C"] if group == "native" else [])
            tasks = {t: {n: list(map(median, zip(sessions[1, t, n], sessions[2, t, n])))
                         for n in names} for t in analysis.TASKS}
            families = {f: {n: [geometric_mean(tasks[t][n][i] for t in members)
                                   for i in range(3)] for n in names}
                        for f, members in analysis.FAMILIES.items()}
            result[mode] = dict(tasks=tasks, families=families, rows=rows)
            for side in ["before", "after"]:
                batch = [r[4]/1e6 for r in rows if r[2] >= 0 and r[3] == side]
                start = probes[mode, side]
                if len(batch) != 768 or len(start) != 600:
                    sys.exit("incomplete schedule")
                result[mode][side] = [median(f[side][i] for f in families.values()) for i in range(3)]
                result[mode][side].extend([p95(batch), median(start), p95(start)])
            if group == "native":
                archive = Path("data/runs/20261223T211537049602Z.json.gz").read_bytes()
                if build.sha(archive) != "e59026d29c9b34c97a3acb80cf68bfe52b1b76b2cfe5c2fa3358ce139ed5b9c8":
                    sys.exit("unknown edition")
                published = analysis.fold(json.loads(gzip.decompress(archive))["rows"])
                tokens.extend(published)
                panel = {t: {n: costs + published["tasks"][t]["C" if n == "C" else "Kujo"][3:]
                             for n, costs in task.items()} for t, task in tasks.items()}
                print(pair, "index", score.index(panel)["overall"], "edit", tasks["edit"])
        pairs.append(result)
    for mode in GROUPS[group]:
        data = [p[mode] for p in pairs]
        print(mode, "wall ms, CPU ms, RSS KiB, batch p95, startup median and p95 ms")
        for side in ("before", "after"):
            print(side, [round(median(vals), 5) for vals in zip(*(p[side] for p in data))])
            print(side, "max RSS KiB", max(r[6] for p in data for r in p["rows"] if r[2] >= 0 and r[3] == side))
        for i in range(6):
            base = [p["before"][i] for p in data]
            changes = [p["after"][i]/p["before"][i] for p in data]
            print(i, "spread", round(max(base)/min(base)-1, 5), "ratios",
                  [round(v, 5) for v in changes], "median", round(median(changes), 5))
            if i < 3:
                for level in ("families", "tasks"):
                    ratios = {k: median(p[level][k]["after"][i]/p[level][k]["before"][i]
                                        for p in data) for k in data[0][level]}
                    worst = max(ratios, key=ratios.get)
                    print(level, "improved", sum(v < 1 for v in ratios.values()), "worst", worst, round(ratios[worst], 5), "over 5%",
                          [k for k, v in ratios.items() if v > 1.05])


if __name__ == "__main__":
    output = Path(sys.argv[1]).resolve()
    if len(sys.argv) > 2:
        collect(sys.argv[2], output, [Path(p).resolve() for p in sys.argv[3:]])
    replay(output)
