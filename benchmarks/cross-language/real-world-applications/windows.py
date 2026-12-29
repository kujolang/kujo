"""Isolate the HTTP dispatch change with alternating fixed windows on identical fixtures."""

import argparse
import os
from pathlib import Path
import tempfile

from campaign import APPS, env_info, load_case, save, sha, shell, tree, trial
from compare import order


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
