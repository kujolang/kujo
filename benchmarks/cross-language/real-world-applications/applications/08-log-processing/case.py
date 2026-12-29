import json
from collections import Counter

sizes = [10_000_000, 100_000_000, 1_000_000_000]


def prepare(path, n, c):
    assert n % 500 == 0
    (path / "logs").mkdir()
    (path / "config.json").write_text(json.dumps({"pattern": "timeout|denied"}))
    for start in range(0, n//500, 2000):
        structured = start % 4000 == 0
        name = f"{start:08}." + ("jsonl" if structured else "log")
        with (path / "logs" / name).open("wb") as out:
            for i in range(start, min(n//500, start+2000)):
                row = [f"2026-07-22T13:{i%60:02}:00Z", "INFO" if i%3 else "ERROR",
                       f"192.0.2.{i%23}", str((200, 403, 503)[i%5%3]),
                       ("timeout" if i%5 else "denied") + " déjà vu"]
                text = json.dumps(row, ensure_ascii=False) if structured else " ".join(row)
                data = ("broken" if i % 101 == 0 else text).encode()
                out.write(data.ljust(499) + b"\n")


def validate(path, n, c, result):
    counts = Counter()
    pattern=json.loads((path/"config.json").read_text())["pattern"]
    for i in range(n//500):
        if i % 101 == 0:
            counts["bad"] += 1
        elif not i % 3 and pattern!="missing" and (pattern!="denied" or i%5==0):
            counts["ip:192.0.2." + str(i%23)] += 1
            counts["status:" + ["200", "403", "503", "200", "403"][i%5]] += 1
            counts[f"minute:13:{i%60:02}"] += 1
            counts["timeout" if i%5 else "denied"] += 1
    top = sorted((key for key in counts if key.startswith("ip:")), key=lambda k: (-counts[k], k))[:5]
    assert result == {"counts": counts, "top": top, "lines": n//500}
    assert (path / "report.txt").read_text().splitlines() == [f"{k} {counts[k]}" for k in top]
