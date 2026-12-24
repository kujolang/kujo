"""Check and summarize the untimed-layout and first-use launch receipt."""
import argparse
import json
import statistics
import sys
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("receipt", type=Path)
parser.add_argument("--require-gates", action="store_true")
args = parser.parse_args()
data = json.loads(args.receipt.read_text())
failures = []
for label in ("empty", "one", "json", "imports"):
    samples = data["samples"][label]
    tails = {}
    for name, rows in samples.items():
        if len(rows) != 120 or any(len(r) != 4 or min(r[:3]) <= 0 for r in rows):
            sys.exit(f"invalid launch samples for {label}/{name}")
        times = sorted(row[0]/1e6 for row in rows)
        tails[name] = times[113]
        print(label, name, "median ms", round(statistics.median(times), 4),
              "p95 ms", round(times[113], 4), "KiB", statistics.median(r[2] for r in rows))
    artifact = tails["light"]/tails["artifact"]
    source = tails["source"]/tails["source-eager"]
    print("p95 ratios", label, "artifact", artifact, "source", source)
    if label in ("json", "imports"):
        for name, ratio in (("artifact", artifact), ("source", source)):
            if ratio > 1.05:
                failures.append(f"{label}/{name}")
for name, row in data["layout"].items():
    print(name, row)
if args.require_gates and failures:
    sys.exit("first-use p95 exceeded 105% of eager on " + ", ".join(failures))
