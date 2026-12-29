import json
import re
from collections import Counter
from pathlib import Path

pattern = re.compile(json.loads(Path("config.json").read_text())["pattern"])
counts = Counter()
lines = 0
for path in sorted(Path("logs").iterdir()):
    structured = path.suffix == ".jsonl"
    with path.open() as src:
        for line in src:
            lines += 1
            try:
                stamp, level, ip, status, category, *_ = json.loads(line) if structured else line.split(None, 5)
            except ValueError:
                counts["bad"] += 1
                continue
            if level == "ERROR" and pattern.search(category):
                counts["ip:" + ip] += 1
                counts["status:" + status] += 1
                counts["minute:" + stamp.split("T")[1][:5]] += 1
                counts[category.split()[0]] += 1
top = sorted((key for key in counts if key.startswith("ip:")), key=lambda k: (-counts[k], k))[:5]
Path("report.txt").write_text("".join(f"{k} {counts[k]}\n" for k in top))
print(json.dumps(dict(counts=counts, top=top, lines=lines)))
