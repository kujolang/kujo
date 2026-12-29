"""Run the existing independent oracles, then verify and summarize matched rounds."""
import argparse
import csv
import json
from pathlib import Path
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
SUITE = HERE.parent / "cross-language/real-world-applications"
sys.path.insert(0, str(SUITE))
from campaign import APPS, ROOT, sha, tree, digest, canonical
from compare import compare, order

BASE = "fat-1"
METRICS = ("wall_ms", "cpu_ms", "rss_mib")


def controls(folder, hashes):
    info = json.loads((folder / "comparison.json").read_text())
    if info["hashes"] != hashes or info["rounds"] != 15:
        raise ValueError("profile identity or rounds")
    result = {}
    for group, count in (("applications", 10), ("scripts", 25)):
        with (folder / (group + ".csv")).open() as f:
            rows = list(csv.DictReader(f))
        tasks = sorted({r["task"] for r in rows})
        if len(tasks) != count or len(rows) != 34 * count:
            raise ValueError("missing workload")
        for row in rows:
            row["round"] = int(row["round"])
            for k in METRICS:
                row[k] = float(row[k])
                if not 0 < row[k] < float("inf"):
                    raise ValueError(k)
        for task in tasks:
            samples = [r for r in rows if r["task"] == task]
            if [r["round"] for r in samples] != [i for i in range(-2, 15) for _ in order(i)]:
                raise ValueError("unpaired rows")
            if any(set(r["variant"] for r in samples[i:i+2]) != {"before", "after"}
                   for i in range(0, 34, 2)):
                raise ValueError("duplicate variant")
            src = (digest(canonical(tree(APPS / task))) if group == "applications"
                   else sha(SUITE.parent / "serious-scripting/tasks" / (task + ".kujo")))
            if {r["source"] for r in samples} != {src}:
                raise ValueError("source drift")
            for k in ("input", "expected"):
                if len({r[k] for r in samples}) != 1:
                    raise ValueError(k)
        changes = list(compare(rows, 15))
        result[group] = {k: median(r["paired"] for r in changes if r["metric"] == k)
                         for k in METRICS}
        result[group]["review"] = [r for r in changes if r["review"]]
        result[group]["slower"] = [r["task"] for r in changes
                                  if r["metric"] == "wall_ms" and r["paired"] > 1.10]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profiles", nargs="*")
    parser.add_argument("--pilot", action="store_true")
    parser.add_argument("--run", action="store_true")
    args = parser.parse_args()
    output, reports = HERE / "output", HERE / "reports"
    if args.pilot:
        folder = reports / "pilot-thin-8"
        candidate = json.loads((folder / "thin.json").read_text())["phases"]["prepare"]
        ledger = json.loads((SUITE / "builds.json").read_text())
        baseline, = [h for h, r in ledger.items() if r["revision"].startswith("94767d49")]
        results = controls(folder, dict(before=baseline, after=candidate["sha256"]))
        print(json.dumps(results))
        return
    if not args.profiles:
        parser.error("provide profile names or --pilot")
    if args.run:
        reports.mkdir(exist_ok=True)
    builds = {}
    for name in [BASE, *args.profiles]:
        path = reports / (name + ".json")
        if args.run and not path.exists():
            path.write_bytes((output / name / "build.json").read_bytes())
        b = json.loads(path.read_text())
        if b["profile"] != name:
            raise ValueError("wrong build")
        for k in ("lock", "manifest", "rust", "cargo", "host", "macos", "command"):
            if builds and builds[BASE][k] != b[k]:
                raise ValueError(k)
        if args.run:
            for phase, data in b["phases"].items():
                if phase != "rebuild" and not (output / name / phase).exists():
                    continue
                if sha(output / name / phase) != data["sha256"]:
                    raise ValueError("build changed")
            subprocess.run(["git", "diff", "--exit-code", b["revision"], "--",
                            "src", "Cargo.toml", "Cargo.lock", "vendor", "build.rs"],
                           cwd=ROOT, check=True)
        builds[name] = b
    for name in args.profiles:
        folder = reports / name
        if args.run and not folder.exists():
            subprocess.run([sys.executable, "-B", str(SUITE / "compare.py"),
                            output / BASE / "rebuild", output / name / "rebuild", folder,
                            "--apps", "01,02,03,04,05,06,07,08,09,10"], check=True)
        hashes = dict(before=builds[BASE]["phases"]["rebuild"]["sha256"],
                      after=builds[name]["phases"]["rebuild"]["sha256"])
        print(name, json.dumps(controls(folder, hashes)), flush=True)


if __name__ == "__main__":
    main()
