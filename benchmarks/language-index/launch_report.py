"""Check and summarize the untimed-layout and first-use launch receipt."""
import json
import statistics
import sys
from pathlib import Path

data = json.loads(Path(sys.argv[1]).read_text())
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
    print("p95 ratios", label, "artifact", tails["light"]/tails["artifact"],
          "source", tails["source"]/tails["source-eager"])
for name, row in data["layout"].items():
    print(name, row)
