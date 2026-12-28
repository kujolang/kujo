"""Add a matched release comparison to an existing verified Benchmark Center.

Extend the POSIX controller so time, wait4 memory, environment and validation
are identical to the original trials. Never regenerate historical agent rows.
"""

import argparse
from collections import Counter
import json
import os
from pathlib import Path
import random
import shutil
import signal
from statistics import median
import tempfile

import run
from center_load import ENV, SIZES, fixture
from center_pairs import RUNTIME
from six_prompts import EXT, LANG
from six_runtime import commands, build_go
from six_snapshot import PUBLIC, SITE, verify_runtime

CENTER = PUBLIC.parent / "center"


def distributions():
    # Unlike the fixed 0..999 Python reference, both of these languages
    # support unrestricted signed keys. Use an independent frequency oracle.
    rng = random.Random(782)
    for label, values in [
        ("repeated", [499, 500] * 32000),
        ("signed", rng.choices(range(-2000, 3000), k=64000)),
        ("sparse", [n for i in range(32000) for n in (-99991 * i, 999 + 99991 * i)]),
    ]:
        rng.shuffle(values)
        counts = Counter(values)
        want = sum(n * counts[999 - x] for x, n in counts.items() if x < 500)
        yield label, json.dumps(values).encode(), want


def workloads():
    for size in SIZES:
        yield "pairs", str(size), *fixture("pairs", size), ["before", *LANG], 14
    for name, raw, want in distributions():
        yield "pairs", name, raw, want, ["before", "kujo", "go"], 12
    for task, (_, _, raw, want) in run.cases():
        yield task, "suite", raw, want, ["before", "kujo"], 10


def rotation(modes, cycle):
    cut = cycle % len(modes)
    return modes[cut:] + modes[:cut]


def summarize(rows, modes, rounds):
    if len(rows) != (rounds + 2) * len(modes):
        raise ValueError("incomplete trial")
    for row, (cycle, position, lang) in zip(
        rows,
        (
            (c, i, key)
            for c in range(-2, rounds)
            for i, key in enumerate(rotation(modes, c))
        ),
    ):
        if (row["round"], row["position"], row["language"]) != (cycle, position, lang):
            raise ValueError("rotation changed")
    stats = {}
    for mode in modes:
        sample = [r for r in rows if r["language"] == mode and r["round"] >= 0]
        wall = median(r["wall_ms"] for r in sample)
        stats[mode] = dict(
            wall=wall,
            mad=median(abs(r["wall_ms"] - wall) for r in sample),
            memory=median(r["rss_bytes"] for r in sample) / 1048576,
            cpu=median(r["user_ms"] + r["system_ms"] for r in sample),
        )
    return stats


def main(previous):
    previous = previous.resolve()
    if (
        run.command("git", "status", "--porcelain")
        or run.command("git", "branch", "--show-current") != "main"
    ):
        raise ValueError("use clean main")
    _, base = verify_runtime(RUNTIME)
    if json.loads((CENTER / "results.json").read_text())["manifest"] != base:
        raise ValueError("wrong archive")
    revision = run.command("git", "rev-parse", "HEAD")
    jobs = commands(run.build_main()[1])
    jobs["before"] = [str(previous), "run"]
    hashes = {k: run.digest(Path(cmd[0]).read_bytes()) for k, cmd in jobs.items()}
    if {
        **{k: v for k, v in hashes.items() if k in LANG},
        "kujo": hashes["before"],
    } != base["sha256"]:
        raise ValueError("unmatched binary or toolchain")
    if hashes["kujo"] == hashes["before"]:
        raise ValueError("unchanged runtime")
    signal.signal(signal.SIGALRM, run.timeout)
    samples = []
    report = dict(
        revision=revision, previous=base["revision"], sha256=hashes, trials=[]
    )
    with tempfile.TemporaryDirectory() as tmp:
        wd = Path(tmp).resolve()
        go = wd / "pairs"
        build_go(jobs["go"][0], run.HERE / "tasks/pairs.go", go)
        report["go_binary"] = run.digest(go.read_bytes())
        cwd = Path.cwd()
        try:
            os.chdir(wd)
            for task, case, raw, want, modes, rounds in workloads():
                rows = []
                path = wd / "input"
                path.write_bytes(raw)
                sources = {}
                for key in modes:
                    ext = EXT.get(key, "kujo")
                    sources[key] = run.HERE / "tasks" / (task + "." + ext)
                digest = run.digest(raw)
                for cycle in range(-2, rounds):
                    for pos, lang in enumerate(rotation(modes, cycle)):
                        cmd = (
                            [str(go)]
                            if lang == "go"
                            else [*jobs[lang], str(sources[lang])]
                        )
                        m = run.measure(cmd, ENV, want)
                        if path.read_bytes() != raw:
                            raise ValueError("input modified")
                        rows.append(
                            dict(
                                task=task,
                                case=case,
                                language=lang,
                                round=cycle,
                                position=pos,
                                input_sha256=digest,
                                **m,
                            )
                        )
                stats = summarize(rows, modes, rounds)
                report["trials"].append(
                    dict(
                        task=task,
                        case=case,
                        rounds=rounds,
                        stats=stats,
                        source={
                            k: run.digest(p.read_bytes()) for k, p in sources.items()
                        },
                        input_sha256=digest,
                        expected_sha256=run.digest(run.canonical(want).encode()),
                    )
                )
                samples.extend(rows)
                print(
                    task,
                    case,
                    {k: round(v["wall"], 2) for k, v in stats.items()},
                    flush=True,
                )
        finally:
            os.chdir(cwd)
    if run.command("git", "rev-parse", "HEAD") != revision or run.command(
        "git", "status", "--porcelain"
    ):
        raise ValueError("checkout changed")
    run.write_csv(CENTER / "reductions.csv", samples)
    archive = CENTER / "results.json"
    data = json.loads(archive.read_text())
    data["reductions"] = report
    archive.write_text(json.dumps(data, allow_nan=False))
    for name in ["center.js", "center.html"]:
        shutil.copyfile(
            SITE / name, CENTER / ("index.html" if name.endswith("html") else name)
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("previous", type=Path)
    main(parser.parse_args().previous)
