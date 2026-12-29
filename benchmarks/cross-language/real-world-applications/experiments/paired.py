"""Interleave both sources and both languages on one isolated fixture per case."""
from pathlib import Path
import argparse
import json
import os
import shutil
import statistics
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from campaign import APPS, env_info, load_case, save, sha, shell, tree, trial

ORDER = ["kujo.original", "python.candidate", "python.original", "kujo.candidate"]
# Each entry identifies a case, size multiplier (tier), concurrency and cache state.
CASES = [
    ("01", 0, 1, "default"), ("01", 0, 4, "default"),
    ("02", 0, 1, "default"), ("03", 0, 1, "default"), ("03", 0, 1, "rescan"),
    ("04", 0, 1, "default"), ("04", 0, 4, "default"),
    ("08", 0, 1, "default"), ("09", 0, 1, "default"), ("09", 1, 1, "default"),
    ("10", 0, 1, "default"), ("10", 0, 4, "default"),
]


def order(i):
    # Rotate a balanced sequence, reversing each block.
    rotated = ORDER[i % 4:] + ORDER[:i % 4]
    return rotated if i // 4 % 2 == 0 else rotated[::-1]


def summarize(doc):
    samples = doc["samples"]
    if [(s["round"], s["variant"]) for s in samples] != [
        (i, v) for i in range(-2, 16) for v in order(i)
    ]:
        raise ValueError("missing or out-of-order observations")
    if len({s["expected_hash"] for s in samples}) != 1:
        raise ValueError("contract mismatch")
    values = {}
    for k in ("wall_ms", "rss_mib", "cpu_ms", "rps", "p95_ms"):
        if k not in samples[0]["metrics"]:
            continue
        series = {v: [s["metrics"][k] for s in samples if s["round"] >= 0
                      and s["variant"] == v] for v in ORDER}
        values[k] = {v: statistics.median(row) for v, row in series.items()}
        for language in ["kujo", "python"]:
            values[k][language + ".paired"] = statistics.median(
                y / x for x, y in zip(series[language + ".original"], series[language + ".candidate"]))
    return values


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--kujo", type=Path)
    parser.add_argument("--available", action="store_true", help="check only archived cases")
    args = parser.parse_args()
    if args.kujo and args.available:
        parser.error("use --available for verification only")
    checked = set()
    if args.kujo:
        binary = args.kujo.resolve()
        args.folder.mkdir(parents=True, exist_ok=True)
        environment = env_info(binary)
        revision = shell("git", "rev-parse", "HEAD")
    os.environ["RWA_SECONDS"] = "0"
    for number, tier, c, profile in CASES:
        original, = APPS.glob(number + "-*")
        candidate, = HERE.glob("*/" + original.name)
        case = load_case(original)
        n = case.sizes[tier]
        name = f"{number}-{n}-{c}-{profile}"
        path = args.folder / (name + ".json")
        if args.available and not path.exists():
            print(name, "unmeasured")
            continue
        hashes = {"original": tree(original), "candidate": tree(candidate)}
        if not path.exists() and args.kujo:
            with tempfile.TemporaryDirectory() as d:
                fixture = Path(d).resolve()
                case.prepare(fixture, n, c)
                if number == "01":
                    (fixture / "profile").write_text(profile)
                doc = dict(revision=revision, sources=hashes, inputs=tree(fixture),
                           environment=environment, config=name, samples=[])
                for i in range(-2, 16):
                    for v in order(i):
                        if shutil.disk_usage(scratch_root := tempfile.gettempdir()).free < 3 * 2**30:
                            raise RuntimeError("Insufficient free space on " + scratch_root)
                        lang, program = v.split(".")
                        root = original if program == "original" else candidate
                        cmd = ([str(binary), "run", str(root / "main.kujo")] if lang == "kujo"
                               else [sys.executable, str(root / "main.py")])
                        with tempfile.TemporaryDirectory() as tmp:
                            scratch = Path(tmp).resolve()
                            shutil.copytree(fixture, scratch, symlinks=True, dirs_exist_ok=True)
                            sample = trial(case, scratch, n, c, cmd, 0, profile)
                            doc["samples"].append(dict(sample, round=i, variant=v))
                            save(path.with_suffix(".pending"), doc)
                summarize(doc)
                path.with_suffix(".pending").replace(path)
        doc = json.loads(path.read_text())
        if doc["config"] != name or doc["sources"] != hashes:
            raise ValueError("source mismatch")
        if args.kujo and (doc["environment"] != environment or sha(binary) not in environment["executables"].values()):
            raise ValueError("runtime drift")
        print(name, json.dumps(summarize(doc)), flush=True)
        checked.add(path)
    if not checked or checked != set(args.folder.glob("*.json")):
        raise ValueError("empty or unexpected case set")


if __name__ == "__main__":
    main()
