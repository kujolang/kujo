"""Alternate two release binaries without changing task code or expected data."""

import argparse
import json
import os
from pathlib import Path
import random
import signal
import statistics
import tempfile

from campaign import (
    APPS,
    HERE,
    canonical,
    digest,
    load_case,
    save,
    sha,
    shell,
    summarize,
    tree,
    trial,
)
from run import cases, measure, timeout, write_csv


def script_cycle(binaries, dest, rounds):
    tasks = dict(cases(1, 431))
    if len(tasks) != 25:
        raise ValueError("incomplete script set")
    rng = random.Random(431)
    env = dict(
        PATH=os.defpath, LC_ALL="C", TZ="UTC", PYTHONHASHSEED="0", PYTHONUTF8="1"
    )
    signal.signal(signal.SIGALRM, timeout)
    rows = []
    original = Path.cwd()
    try:
        with tempfile.TemporaryDirectory() as td:
            os.chdir(td)
            for r in range(-2, rounds):
                names = list(tasks)
                rng.shuffle(names)
                for i, name in enumerate(names):
                    _, _, raw, expected = tasks[name]
                    src = HERE.parent / "serious-scripting/tasks" / (name + ".kujo")
                    for variant in order(r + i):
                        Path("input").write_bytes(raw)
                        binary = binaries[variant]
                        m = measure([str(binary), "run", str(src)], env, expected)
                        if Path("input").read_bytes() != raw:
                            raise ValueError("input modified")
                        rows.append(
                            dict(
                                task=name,
                                variant=variant,
                                round=r,
                                input=digest(raw),
                                source=sha(src),
                                expected=digest(canonical(expected)),
                                wall_ms=m["wall_ms"],
                                rss_mib=m.pop("rss_bytes") / 1048576,
                                cpu_ms=m["system_ms"] + m["user_ms"],
                                stdout=m["stdout_sha256"],
                            )
                        )
                write_csv(dest / "scripts.csv", rows)
    finally:
        os.chdir(original)
    return rows


def order(r):
    return ("after", "before") if r % 2 else ("before", "after")


def apps_cycle(binaries, dest, rounds, apps):
    rows = []
    for number in apps:
        folder = next(APPS.glob(number + "-*"))
        case = load_case(folder)
        n = case.sizes[0]
        manifest = tree(folder)
        inputs = None
        for r in range(-2, rounds):
            for variant in order(r):
                with tempfile.TemporaryDirectory() as td:
                    path = Path(td).resolve()
                    case.prepare(path, n, 1)
                    current = tree(path)
                    if inputs is None:
                        inputs = current
                    if inputs != current:
                        raise ValueError("fixture drift")
                    observed = trial(
                        case,
                        path,
                        n,
                        1,
                        [str(binaries[variant]), "run", str(folder / "main.kujo")],
                        0,
                    )
                    metrics = observed["metrics"]
                    rows.append(
                        dict(
                            task=folder.name,
                            variant=variant,
                            round=r,
                            input=digest(canonical(inputs)),
                            source=digest(canonical(manifest)),
                            expected=observed["expected_hash"],
                            wall_ms=metrics["wall_ms"],
                            rss_mib=metrics["rss_mib"],
                            cpu_ms=metrics["cpu_ms"],
                            stdout=observed["result_hash"],
                        )
                    )
            write_csv(dest / "applications.csv", rows)
        if tree(folder) != manifest:
            raise ValueError("source drift")
    return rows


def compare(rows, rounds):
    for task in sorted(set(s["task"] for s in rows)):
        trials = [s for s in rows if s["task"] == task and s["round"] >= 0]
        if len(trials) != rounds * 2 or len(
            set((s["round"], s["variant"]) for s in trials)
        ) != len(trials):
            raise ValueError("coverage")
        for k in ("expected", "source", "input"):
            if len(set(s[k] for s in trials)) != 1:
                raise ValueError(k)
        for metric in ("wall_ms", "rss_mib", "cpu_ms"):
            data = {
                k: [s[metric] for s in trials if s["variant"] == k] for k in order(0)
            }
            a, b = map(summarize, data.values())
            if min(data["before"]) <= 0:
                raise ValueError("zero denominator")
            ratios = [v / u for u, v in zip(data["before"], data["after"])]
            limit = max(0.1, 3 * a["mad"] / a["median"], 3 * b["mad"] / b["median"])
            yield dict(
                task=task,
                metric=metric,
                before=a["median"],
                after=b["median"],
                paired=statistics.median(ratios),
                before_mad=a["mad"],
                after_mad=b["mad"],
                limit=limit,
                review=statistics.median(ratios) > 1 + limit,
            )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--apps", default="02,07")
    parser.add_argument("--rounds", type=int, default=15)
    args = parser.parse_args()
    dest = args.out.resolve()
    dest.mkdir(parents=True)
    binaries = {k: getattr(args, k).resolve() for k in order(0)}
    info = dict(
        hashes={k: sha(v) for k, v in binaries.items()},
        revision=shell("git", "rev-parse", "HEAD"),
        seed=431,
        rounds=args.rounds,
    )
    save(dest / "comparison.json", info)
    rows = apps_cycle(binaries, dest, args.rounds, args.apps.split(","))
    rows += script_cycle(binaries, dest, args.rounds)
    write_csv(dest / "changes.csv", list(compare(rows, args.rounds)))
    if info["hashes"] != {k: sha(v) for k, v in binaries.items()}:
        raise ValueError("binary drift")
    print(json.dumps(info))
