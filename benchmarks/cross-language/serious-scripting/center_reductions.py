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


def workloads(launch=False):
    for size in SIZES:
        yield "pairs", str(size), *fixture("pairs", size), ["before", *LANG], 14
    for name, raw, want in distributions():
        yield "pairs", name, raw, want, ["before", "kujo", "go"], 12
    for task, (_, _, raw, want) in run.cases():
        if launch:
            yield task, "suite", raw, want, ["before", *LANG], 14
        else:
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


def startup_regressed(rows):
    paired = {
        k: {
            r["round"]: r["wall_ms"]
            for r in rows
            if r["round"] >= 0 and r["language"] == k
        }
        for k in ("kujo", "before")
    }
    if any(set(times) != set(range(14)) for times in paired.values()):
        raise ValueError("incomplete startup comparison")
    return (
        sum(value > 1.10 * paired["before"][i] for i, value in paired["kujo"].items())
        >= 12
    )


def check_startup(previous, candidate):
    """Portable local gate independent of the historical Center archive."""
    modes = ["before", "kujo"]
    jobs = dict(zip(modes, [str(previous.resolve()), str(candidate.resolve())]))
    script = str(run.HERE / "tasks/startup.kujo")
    signal.signal(signal.SIGALRM, run.timeout)
    rows = [
        dict(
            round=i,
            position=position,
            language=lang,
            **run.measure([jobs[lang], "run", script], ENV, 1),
        )
        for i in range(-2, 14)
        for position, lang in enumerate(rotation(modes, i))
    ]
    print(json.dumps(summarize(rows, modes, 14)))
    if startup_regressed(rows):
        raise SystemExit("startup regression in at least 12 of 14 rounds")


def compare_campaigns(prior, report):
    """Reject drift before replacing any previously published files."""
    if prior["go_binaries"] != report["go_binaries"]:
        raise ValueError("prebuilt Go executable changed")
    fields = ("task", "case", "rounds", "source", "input_sha256", "expected_sha256")

    def manifest(data):
        return [[t[k] for k in fields] for t in data["trials"]]

    if manifest(prior) != manifest(report):
        raise ValueError("workload or scheduling drift")


def main(previous, launch=False):
    previous = previous.resolve()
    if (
        run.command("git", "status", "--porcelain")
        or run.command("git", "branch", "--show-current") != "main"
    ):
        raise ValueError("use clean main")
    _, base = verify_runtime(RUNTIME)
    data = json.loads((CENTER / "results.json").read_text())
    if data["manifest"] != base:
        raise ValueError("wrong archive")
    prior = data.get("launch", data["reductions"]) if launch else base
    revision = run.command("git", "rev-parse", "HEAD")
    jobs = commands(run.build_main()[1])
    jobs["before"] = [str(previous), "run"]
    hashes = {k: run.digest(Path(cmd[0]).read_bytes()) for k, cmd in jobs.items()}
    if {
        **{k: v for k, v in hashes.items() if k in LANG},
        "kujo": hashes["before"],
    } != {k: prior["sha256"][k] for k in LANG}:
        raise ValueError("unmatched binary or toolchain")
    if hashes["kujo"] == hashes["before"]:
        raise ValueError("unchanged runtime")
    signal.signal(signal.SIGALRM, run.timeout)
    samples = []
    report = dict(
        revision=revision, previous=prior["revision"], sha256=hashes, trials=[]
    )
    with tempfile.TemporaryDirectory() as tmp:
        wd = Path(tmp).resolve()
        go = wd / "pairs"
        build_go(jobs["go"][0], run.HERE / "tasks/pairs.go", go)
        report["go_binary"] = run.digest(go.read_bytes())
        binaries = {"pairs": go}
        if launch:
            for task, _ in run.cases():
                if task not in binaries:
                    binaries[task] = wd / ("go-" + task)
                    build_go(
                        jobs["go"][0],
                        run.HERE / "tasks" / (task + ".go"),
                        binaries[task],
                    )
            report["go_binaries"] = {
                k: run.digest(v.read_bytes()) for k, v in binaries.items()
            }
        cwd = Path.cwd()
        try:
            os.chdir(wd)
            for task, case, raw, want, modes, rounds in workloads(launch):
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
                            [str(binaries[task])]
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
                if launch and task == "startup" and case == "suite":
                    report["startup_regressed"] = startup_regressed(rows)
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
    key = "launch" if launch else "reductions"
    archive = CENTER / "results.json"
    data = json.loads(archive.read_text())
    if launch and "launch" in data:
        compare_campaigns(prior, report)
        archived = "launch-" + prior["revision"][:12] + ".csv"
        shutil.copyfile(CENTER / "launch.csv", CENTER / archived)
        data.setdefault("launch_history", []).append(dict(prior, samples=archived))
    run.write_csv(CENTER / (key + ".csv"), samples)
    data[key] = report
    archive.write_text(json.dumps(data, allow_nan=False))
    for name in ["center.js", "center.html"]:
        shutil.copyfile(
            SITE / name, CENTER / ("index.html" if name.endswith("html") else name)
        )

    if report.get("startup_regressed"):
        raise SystemExit(
            "startup regression in at least 12 of 14 rounds, samples retained"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("previous", type=Path)
    group = parser.add_mutually_exclusive_group()
    group.add_argument(
        "--check-startup",
        type=Path,
        metavar="CANDIDATE",
        help="compare two full Kujo executables without generating a report",
    )
    group.add_argument(
        "--launch",
        action="store_true",
        help="compare all six runtimes with the latest archived build",
    )
    args = parser.parse_args()
    if args.check_startup:
        check_startup(args.previous, args.check_startup)
    else:
        main(args.previous, args.launch)
