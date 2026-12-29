"""Isolate the HTTP dispatch change with alternating fixed windows on identical fixtures."""

import argparse
import os
import json
import math
from pathlib import Path
import tempfile

from campaign import APPS, env_info, load_case, save, sha, shell, tree, trial
from compare import order


def verify_windows(data):
    folder = next(APPS.glob("10-*"))
    if data["sources"] != tree(folder) or data["n"] != 1000 or data["c"] != 4:
        raise ValueError("source or workload drift")
    case = load_case(folder)
    with tempfile.TemporaryDirectory() as d:
        root = Path(d).resolve()
        case.prepare(root, data["n"], data["c"])
        if tree(root) != data["inputs"]:
            raise ValueError("fixture drift")
    controls = json.loads((APPS.parent / "reports/http-controls/comparison.json").read_text())
    if data["builds"] != controls["hashes"]:
        raise ValueError("HTTP builds differ")
    expected = [(r, v) for r in range(3) for v in order(r)]
    if [(s["round"], s["variant"]) for s in data["samples"]] != expected:
        raise ValueError("incomplete matched run")
    for sample in data["samples"]:
        m = sample["metrics"]
        intervals = sample["intervals"]
        if (sample["ok"] is not True or m["elapsed_s"] < data["seconds"]
                or intervals[-1]["elapsed_s"] != m["elapsed_s"]
                or m["requests"] != sum(i["requests"] for i in intervals)
                or not math.isclose(m["rps"], m["requests"] / m["elapsed_s"])):
            raise ValueError("invalid window")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("before", type=Path)
    p.add_argument("after", type=Path)
    p.add_argument("dest", type=Path)
    p.add_argument("--seconds", type=int, default=45)
    args = p.parse_args()
    if args.dest.exists() or not 10 <= args.seconds <= 300:
        p.error("require fresh path and 10–300 s")
    binaries = {k: getattr(args, k).resolve() for k in order(0)}
    folder = next(APPS.glob("10-*"))
    case = load_case(folder)
    os.environ["RWA_SECONDS"] = str(args.seconds)
    data = dict(
        revision=shell("git", "rev-parse", "HEAD"),
        environment=env_info(binaries["after"]),
        seconds=args.seconds,
        n=1000,
        c=4,
        builds={k: sha(v) for k, v in binaries.items()},
        sources=tree(folder),
        samples=[],
    )
    for r in range(3):
        for variant in order(r):
            with tempfile.TemporaryDirectory() as d:
                path = Path(d).resolve()
                case.prepare(path, 1000, 4)
                files = tree(path)
                if files != data.setdefault("inputs", files):
                    raise ValueError("changed inputs")
                cmd = [str(binaries[variant]), "run", str(folder / "main.kujo")]
                result = trial(case, path, 1000, 4, cmd, args.seconds)
                data["samples"].append(dict(result, round=r, variant=variant, ok=True))
                print(r, variant, result["metrics"]["rps"], flush=True)
                save(args.dest, data)
    if data["sources"] != tree(folder):
        raise ValueError("changed sources")


if __name__ == "__main__":
    main()
