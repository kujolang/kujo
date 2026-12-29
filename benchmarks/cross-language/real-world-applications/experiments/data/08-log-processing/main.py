import json
import re
from collections import defaultdict
from pathlib import Path


def scan(path, search, counts):
    decode = json.JSONDecoder().decode
    structured = path.suffix == ".jsonl"
    lines = 0
    with path.open() as src:
        for line in src:
            lines += 1
            if structured:
                try:
                    row = decode(line)
                except ValueError:
                    counts["bad"] += 1
                    continue
                if not isinstance(row, list):
                    counts["bad"] += 1
                    continue
            else:
                row = line.split(None, 5)
            if len(row) < 5:
                counts["bad"] += 1
            elif row[1] == "ERROR" and search(row[4]):
                counts["ip:" + row[2]] += 1
                counts["status:" + row[3]] += 1
                counts["minute:" + row[0][11:16]] += 1
                counts[row[4].partition(" ")[0] if structured else row[4]] += 1
    return lines


search = re.compile(json.loads(Path("config.json").read_text())["pattern"]).search
counts = defaultdict(int)
lines = sum(scan(path, search, counts) for path in sorted(Path("logs").iterdir()))
top = sorted((key for key in counts if key.startswith("ip:")), key=lambda k: (-counts[k], k))[:5]
Path("report.txt").write_text("".join(f"{k} {counts[k]}\n" for k in top))
print(json.dumps(dict(counts=counts, top=top, lines=lines)))
